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
    // Just metadata loading for preview
    let (metadata, _samples) = load_audio_file(&path).map_err(|e| e.to_string())?;
    Ok(metadata)
}

#[tauri::command]
pub async fn process_separation(
    path: String,
    state: State<'_, ProcessedState>,
) -> Result<(), String> {
    let (metadata, samples) = load_audio_file(&path).map_err(|e| e.to_string())?;
    
    // We only support stereo for Phase Cancellation
    if metadata.channels != 2 {
        return Err("Phase cancellation requires a stereo (2-channel) audio file.".to_string());
    }

    let mut instrumental = Vec::with_capacity(samples.len());
    let mut vocals = Vec::with_capacity(samples.len());

    // 1. Highpass filter for vocals (120Hz cutoff to remove bass/kick without cracking)
    let fs = metadata.sample_rate as f32;
    let dt = 1.0 / fs;
    let rc_hp = 1.0 / (2.0 * std::f32::consts::PI * 120.0);
    let alpha_hp = rc_hp / (rc_hp + dt);
    let mut prev_x_l = 0.0;
    let mut prev_y_l = 0.0;

    // Process interleaved stereo samples: [L, R, L, R, ...]
    for chunk in samples.chunks_exact(2) {
        let left = chunk[0];
        let right = chunk[1];

        // Instrumental (Side channel - pure traditional phase cancellation)
        let side = (left - right) / 2.0;
        
        // Vocals (Mid channel - zero distortion mono downmix)
        let mono = (left + right) / 2.0;

        // Apply clean Highpass filter (Removes bass bleed without cracking)
        let hp_center = alpha_hp * (prev_y_l + mono - prev_x_l);
        prev_x_l = mono;
        prev_y_l = hp_center;

        // Write back as dual-mono (Clean Vocal)
        vocals.push(hp_center);
        vocals.push(hp_center);
        
        // Instrumental maintains width, perfectly canceling the center
        instrumental.push(side);
        instrumental.push(-side);
    }

    // Lock and store
    let mut st = state.0.lock().unwrap();
    *st = Some(ProcessedAudio {
        sample_rate: metadata.sample_rate,
        channels: metadata.channels,
        instrumental,
        vocals,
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

    // Create WAV file using Hound
    let spec = hound::WavSpec {
        channels: processed.channels as u16,
        sample_rate: processed.sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(&save_path, spec).map_err(|e| e.to_string())?;
    
    for &sample in samples {
        writer.write_sample(sample).map_err(|e| e.to_string())?;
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
