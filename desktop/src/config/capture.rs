//! Screen capture configuration

use serde::{Deserialize, Serialize};

/// Screen capture configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CaptureConfig {
    /// Percentage of top edge to capture (1-100)
    pub top_area: u8,
    /// Percentage of right edge to capture (1-100)
    pub right_area: u8,
    /// Percentage of bottom edge to capture (1-100)
    pub bottom_area: u8,
    /// Percentage of left edge to capture (1-100)
    pub left_area: u8,

    /// Downscaling factor for performance (1-255, higher = faster but less accurate)
    pub scale_factor: u8,
}
