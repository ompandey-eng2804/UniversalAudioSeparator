/// Applies a simple noise gate to the interleaved samples.
/// `threshold` is an absolute amplitude threshold (0.0 to 1.0).
/// Samples with absolute amplitude below the threshold are zeroed out.
pub fn apply_noise_gate(samples: &mut [f32], threshold: f32) {
    if threshold <= 0.0 {
        return; // Gate is effectively off
    }

    for sample in samples.iter_mut() {
        if sample.abs() < threshold {
            *sample = 0.0;
        }
    }
}
