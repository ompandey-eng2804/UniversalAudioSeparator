use rustfft::{num_complex::Complex, FftPlanner};

/// Applies a simple frequency-domain bandpass filter using FFT.
/// For production, overlapping windows (OLA) should be used, but this is a simplified offline implementation.
pub fn apply_bandpass_filter(
    samples: &mut [f32],
    channels: u32,
    sample_rate: u32,
    low_freq: f32,
    high_freq: f32,
) {
    if samples.is_empty() {
        return;
    }

    // Separate channels for independent FFT processing
    for ch in 0..channels {
        let mut ch_samples: Vec<Complex<f32>> = samples
            .iter()
            .skip(ch as usize)
            .step_by(channels as usize)
            .map(|&s| Complex::new(s, 0.0))
            .collect();

        let len = ch_samples.len();
        let mut planner = FftPlanner::new();
        
        // Forward FFT
        let fft = planner.plan_fft_forward(len);
        fft.process(&mut ch_samples);

        // Apply ideal bandpass (zero out frequencies outside the range)
        let bin_resolution = sample_rate as f32 / len as f32;
        let low_bin = (low_freq / bin_resolution).round() as usize;
        let high_bin = (high_freq / bin_resolution).round() as usize;

        for i in 0..len {
            // Mirror for negative frequencies (Nyquist)
            let freq_bin = if i <= len / 2 { i } else { len - i };
            if freq_bin < low_bin || freq_bin > high_bin {
                ch_samples[i] = Complex::new(0.0, 0.0);
            }
        }

        // Inverse FFT
        let ifft = planner.plan_fft_inverse(len);
        ifft.process(&mut ch_samples);

        // Normalize and copy back to interleaved buffer
        let norm = 1.0 / len as f32;
        for (i, complex_val) in ch_samples.iter().enumerate() {
            samples[i * (channels as usize) + (ch as usize)] = complex_val.re * norm;
        }
    }
}
