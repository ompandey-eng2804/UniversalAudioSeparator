use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::sync::mpsc::{channel, Sender};

enum AudioCommand {
    Play(Vec<f32>, u16, u32), // samples, channels, sample_rate
    Stop,
}

static AUDIO_SENDER: OnceLock<Mutex<Sender<AudioCommand>>> = OnceLock::new();

fn get_audio_sender() -> Sender<AudioCommand> {
    let sender = AUDIO_SENDER.get_or_init(|| {
        let (tx, rx) = channel::<AudioCommand>();
        
        // Spawn a dedicated thread to hold the cpal::Stream since it is !Send on Windows
        thread::spawn(move || {
            let mut _active_stream: Option<cpal::Stream> = None;
            
            for cmd in rx {
                match cmd {
                    AudioCommand::Play(samples, channels, sample_rate) => {
                        // Drop the old stream (stops playback)
                        _active_stream = None;
                        
                        let host = cpal::default_host();
                        if let Some(device) = host.default_output_device() {
                            if let Ok(config) = device.default_output_config() {
                                let mut stream_config: cpal::StreamConfig = config.into();
                                stream_config.sample_rate = cpal::SampleRate(sample_rate);
                                stream_config.channels = channels;
                                
                                let cursor = Arc::new(AtomicUsize::new(0));
                                let samples = Arc::new(samples);
                                
                                if let Ok(stream) = device.build_output_stream(
                                    &stream_config,
                                    move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                                        let mut current = cursor.load(Ordering::Relaxed);
                                        for sample in data.iter_mut() {
                                            if current < samples.len() {
                                                *sample = samples[current];
                                                current += 1;
                                            } else {
                                                *sample = 0.0;
                                            }
                                        }
                                        cursor.store(current, Ordering::Relaxed);
                                    },
                                    |err| eprintln!("audio stream error: {}", err),
                                    None
                                ) {
                                    if stream.play().is_ok() {
                                        _active_stream = Some(stream); // Keep stream alive in this thread
                                    }
                                }
                            }
                        }
                    },
                    AudioCommand::Stop => {
                        _active_stream = None; // Dropping the stream stops playback
                    }
                }
            }
        });
        
        Mutex::new(tx)
    });
    
    sender.lock().unwrap().clone()
}

pub fn play_buffer(samples: Vec<f32>, channels: u16, sample_rate: u32) -> Result<(), String> {
    let tx = get_audio_sender();
    tx.send(AudioCommand::Play(samples, channels, sample_rate)).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn stop_playback() {
    let tx = get_audio_sender();
    let _ = tx.send(AudioCommand::Stop);
}
