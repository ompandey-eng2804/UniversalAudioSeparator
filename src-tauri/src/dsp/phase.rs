/// Performs Mid/Side phase cancellation on stereo f32 interleaved samples.
/// Assumes samples are in the format [L, R, L, R, ...]
/// For each frame, it calculates the side signal (L - R) / 2 and assigns it to both channels,
/// effectively removing audio panned perfectly to the center (often vocals).
pub fn apply_phase_cancellation(samples: &mut [f32], channels: u32) {
    if channels != 2 {
        // Phase cancellation (L-R) only works on stereo audio.
        return;
    }

    for chunk in samples.chunks_exact_mut(2) {
        let left = chunk[0];
        let right = chunk[1];
        
        // Mid-side subtraction
        let side = (left - right) * 0.5;
        
        chunk[0] = side;
        chunk[1] = side;
    }
}
