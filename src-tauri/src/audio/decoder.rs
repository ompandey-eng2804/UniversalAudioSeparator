use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use std::fs::File;
use std::path::Path;

use super::AudioMetadata;

const MAX_FILE_SIZE_BYTES: u64 = 50 * 1024 * 1024; // 50 MB

/// Loads an audio file, returning the metadata and the raw interleaved f32 samples.
pub fn load_audio_file<P: AsRef<Path>>(
    path: P,
) -> Result<(AudioMetadata, Vec<f32>), Box<dyn std::error::Error>> {
    let src = File::open(path)?;
    
    // SECURITY (Phase 3): Enforce maximum file size to prevent OOM/DoS attacks
    if src.metadata()?.len() > MAX_FILE_SIZE_BYTES {
        return Err("Security Error: File exceeds the maximum allowed size of 50MB. This limit prevents memory exhaustion attacks.".into());
    }
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    let hint = Hint::new();

    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &fmt_opts, &meta_opts)
        .map_err(|e| format!("unsupported format: {:?}", e))?;

    let mut format = probed.format;
    
    // Find the first audio track
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("no supported audio tracks")?;

    let dec_opts: DecoderOptions = Default::default();
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &dec_opts)
        .map_err(|e| format!("unsupported codec: {:?}", e))?;

    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44100);
    let channels = track.codec_params.channels.map(|c| c.count()).unwrap_or(2);
    
    // Calculate total duration roughly if number of frames is known
    let duration_secs = if let Some(n_frames) = track.codec_params.n_frames {
        n_frames as f64 / sample_rate as f64
    } else {
        0.0
    };

    let metadata = AudioMetadata {
        duration_secs,
        sample_rate,
        channels: channels as u32,
    };

    let mut sample_buffer = None;
    let mut interleaved_samples = Vec::new();

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(Error::IoError(err)) => {
                if err.kind() == std::io::ErrorKind::UnexpectedEof
                    && err.to_string() == "end of stream"
                {
                    break;
                }
                return Err(Box::new(err));
            }
            Err(Error::DecodeError(err)) => {
                // Recoverable decoding error, skip
                eprintln!("decode error: {}", err);
                continue;
            }
            Err(err) => {
                // A unrecoverable error occurred, halt decoding.
                eprintln!("unrecoverable error: {}", err);
                break;
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                if sample_buffer.is_none() {
                    let spec = *decoded.spec();
                    let duration = decoded.capacity() as u64;
                    sample_buffer = Some(SampleBuffer::<f32>::new(duration, spec));
                }

                if let Some(buf) = &mut sample_buffer {
                    buf.copy_interleaved_ref(decoded);
                    interleaved_samples.extend_from_slice(buf.samples());
                }
            }
            Err(Error::DecodeError(_)) => (),
            Err(_) => break,
        }
    }

    Ok((metadata, interleaved_samples))
}
