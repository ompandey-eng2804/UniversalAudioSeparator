pub mod filter;
pub mod gate;
pub mod phase;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DspConfig {
    pub enable_phase_cancellation: bool,
    pub noise_gate_threshold: f32, // e.g. 0.0 to 1.0 amplitude
    pub enable_bandpass: bool,
    pub bandpass_low_freq: f32,
    pub bandpass_high_freq: f32,
}

impl Default for DspConfig {
    fn default() -> Self {
        Self {
            enable_phase_cancellation: false,
            noise_gate_threshold: 0.0,
            enable_bandpass: false,
            bandpass_low_freq: 300.0,
            bandpass_high_freq: 3400.0,
        }
    }
}
