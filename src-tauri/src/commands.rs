use std::sync::Mutex;
use tauri::State;
use hound;

use super::audio::decoder::load_audio_file;

pub struct ProcessedAudio {
    pub sample_rate: u32,
    pub channels: u32,
    pub instrumental: Vec<f32>, // stereo interleaved
    pub vocals: Vec<f32>,       // stereo interleaved
}

/// State wrapper for audio processed results
pub struct ProcessedState(pub Mutex<Option<ProcessedAudio>>);

#[tauri::command]
pub fn load_audio(path: String) -> Result<super::audio::AudioMetadata, String> {
    // SECURITY: Validate that the input path actually has an audio extension.
    // This prevents malicious frontend scripts from using the audio decoder to probe system files (LFI).
    let path_buf = std::path::PathBuf::from(&path);
    let valid_exts = ["mp3", "wav", "flac", "m4a", "ogg"];
    let ext = path_buf.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if !valid_exts.contains(&ext.as_str()) {
        return Err("Security Error: Input file must be a valid audio format.".to_string());
    }

    // Just metadata loading for preview
    let (metadata, _samples) = load_audio_file(&path).map_err(|e| e.to_string())?;
    Ok(metadata)
}

#[tauri::command]
pub async fn process_separation(
    path: String,
    state: State<'_, ProcessedState>,
) -> Result<(), String> {
    // SECURITY: Validate input file extension
    let path_buf = std::path::PathBuf::from(&path);
    let valid_exts = ["mp3", "wav", "flac", "m4a", "ogg"];
    let ext = path_buf.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if !valid_exts.contains(&ext.as_str()) {
        return Err("Security Error: Input file must be a valid audio format.".to_string());
    }

    let (metadata, _) = load_audio_file(&path).map_err(|e| e.to_string())?;
    
    // We only support stereo to maintain invariants.
    if metadata.channels != 2 {
        return Err("Source separation requires a stereo (2-channel) audio file.".to_string());
    }

    // Create a unique temporary directory for stem-splitter-core
    let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let temp_dir = std::env::temp_dir().join(format!("uas_{}", timestamp));
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("Failed to create temp dir: {}", e))?;

    // Move heavy work to a background thread to prevent tokio starvation and UI freezing
    let path_clone = path.clone();
    let temp_dir_clone = temp_dir.clone();
    let sample_rate = metadata.sample_rate;
    
    let (instrumental_samples, vocals_samples) = tauri::async_runtime::spawn_blocking(move || -> Result<(Vec<f32>, Vec<f32>), String> {
        // Setup SplitOptions for stem-splitter-core
        let mut opts = stem_splitter_core::SplitOptions::default();
        opts.output_dir = temp_dir_clone.to_string_lossy().to_string();
        
        // Run the AI separation
        stem_splitter_core::split_file(&path_clone, opts).map_err(|e| format!("Separation failed: {}", e))?;

        // Helper to find the generated stems in the output directory
        fn find_stem(dir: &std::path::Path, suffix: &str) -> Option<std::path::PathBuf> {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    if entry.path().is_dir() {
                        if let Some(p) = find_stem(&entry.path(), suffix) {
                            return Some(p);
                        }
                    } else if entry.file_name().to_string_lossy().ends_with(suffix) {
                        return Some(entry.path());
                    }
                }
            }
            None
        }

        let vocals_path = find_stem(&temp_dir_clone, "_vocals.wav").ok_or_else(|| "Failed to find vocals.wav".to_string())?;
        let drums_path = find_stem(&temp_dir_clone, "_drums.wav");
        let bass_path = find_stem(&temp_dir_clone, "_bass.wav");
        let other_path = find_stem(&temp_dir_clone, "_other.wav");

        // Load the vocals
        let (_, mut vocals_samples) = load_audio_file(&vocals_path).map_err(|e| e.to_string())?;
        
        let mut instrumental_samples = Vec::new();
        
        // Load and sum drums, bass, and other to create the instrumental track
        for stem_opt in [drums_path, bass_path, other_path] {
            if let Some(stem_path) = stem_opt {
                if let Ok((_, samples)) = load_audio_file(&stem_path) {
                    if instrumental_samples.is_empty() {
                        instrumental_samples = samples;
                    } else {
                        for (i, sample) in samples.iter().enumerate() {
                            if i < instrumental_samples.len() {
                                instrumental_samples[i] += sample;
                            }
                        }
                    }
                }
            }
        }

        if instrumental_samples.is_empty() {
            return Err("Failed to generate instrumental stem".to_string());
        }
        
        // --- POST-PROCESSING CLEANUP ---
        // Apply a Bandpass filter to the vocals to remove sub-bass (kick drums/bass) and ultra-highs (cymbals)
        // that often bleed into the AI vocal track.
        crate::dsp::filter::apply_bandpass_filter(
            &mut vocals_samples,
            2, // Assuming stereo (checked at the start of the command)
            sample_rate,
            120.0,   // High-pass at 120Hz
            11000.0, // Low-pass at 11kHz
        );

        // Apply a gentle noise gate to silence dead-air where instruments might hum faintly
        crate::dsp::gate::apply_noise_gate(&mut vocals_samples, 0.002);
        
        Ok((instrumental_samples, vocals_samples))
    }).await.map_err(|e| e.to_string())??;

    // Clean up temporary files
    let _ = std::fs::remove_dir_all(&temp_dir);

    // Lock and store
    let mut st = state.0.lock().unwrap();
    *st = Some(ProcessedAudio {
        sample_rate: metadata.sample_rate,
        channels: metadata.channels,
        instrumental: instrumental_samples,
        vocals: vocals_samples,
    });

    Ok(())
}

#[tauri::command]
pub async fn save_audio(
    track_type: String, // "vocals" or "instrumental"
    save_path: String,
    state: State<'_, ProcessedState>,
) -> Result<(), String> {
    let st = state.0.lock().unwrap();
    
    let processed = st.as_ref().ok_or("No processed audio available in memory")?;
    
    let samples = match track_type.as_str() {
        "vocals" => &processed.vocals,
        "instrumental" => &processed.instrumental,
        _ => return Err("Invalid track type. Must be 'vocals' or 'instrumental'.".to_string()),
    };

    // SECURITY (Phase 3): Path validation to prevent arbitrary file overwrites
    let save_path_buf = std::path::PathBuf::from(&save_path);
    if !save_path_buf.is_absolute() {
        return Err("Security Error: Save path must be an absolute path.".to_string());
    }
    if let Some(ext) = save_path_buf.extension() {
        if ext.to_string_lossy().to_lowercase() != "wav" {
            return Err("Security Error: File extension must be .wav to prevent overwriting critical system files.".to_string());
        }
    } else {
        return Err("Security Error: Save path must have a .wav extension.".to_string());
    }

    // Create a 16-bit PCM WAV file instead of 32-bit float.
    // This perfectly preserves CD-quality audio (which is lossless for most inputs like MP3)
    // while cutting the exported file size exactly in half.
    let spec = hound::WavSpec {
        channels: processed.channels as u16,
        sample_rate: processed.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(&save_path, spec).map_err(|e| e.to_string())?;
    
    for &sample in samples {
        // Convert the internal 32-bit float (-1.0 to 1.0) into a 16-bit integer
        let sample_i16 = (sample * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        writer.write_sample(sample_i16).map_err(|e| e.to_string())?;
    }
    
    writer.finalize().map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn preview_audio(
    track_type: String,
    state: State<'_, ProcessedState>,
) -> Result<(), String> {
    let st = state.0.lock().unwrap();
    let processed = st.as_ref().ok_or("No processed audio available")?;
    
    let samples = match track_type.as_str() {
        "vocals" => &processed.vocals,
        "instrumental" => &processed.instrumental,
        _ => return Err("Invalid track type".to_string()),
    };

    super::audio::player::play_buffer(samples.clone(), processed.channels as u16, processed.sample_rate)
}

#[tauri::command]
pub fn stop_preview() -> Result<(), String> {
    super::audio::player::stop_playback();
    Ok(())
}
