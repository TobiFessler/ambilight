//! Main controller configuration

use serde::{Deserialize, Serialize};

/// Main controller configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ControllerConfig {
    /// Target frames per second
    pub fps_cap: f64,

    /// Maximum idle time before resending last frame to keep LEDs alive
    ///
    /// When no new frames arrive (e.g., static screen content), resend the
    /// last frame after this interval to prevent ESP8266 fade-to-black.
    ///
    /// **IMPORTANT:** Must be less than ESP8266's FADE_TIMEOUT (5 seconds)!
    /// Recommended: 3-4 seconds for safety margin.
    #[serde(alias = "fade_timeout_secs")] // Support old config files
    pub max_idle_time_secs: f64,

    /// Only send black frame after this many consecutive black frames
    pub zero_frame_threshold: u32,

    /// Maximum retries for transient capture errors
    pub max_capture_retries: u32,

    /// Initial backoff in milliseconds for retry (exponential)
    pub retry_backoff_ms: u64,
}
