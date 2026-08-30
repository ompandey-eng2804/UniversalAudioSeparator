pub mod decoder;
pub mod player;

use serde::{Deserialize, Serialize};

/// Shared structs/types for audio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioMetadata {
    pub duration_secs: f64,
    pub sample_rate: u32,
    pub channels: u32,
}
