//! Configuration loading and validation
//!
//! Loads configuration from TOML files and validates all settings.

mod api;
mod capture;
mod controller;
mod serial;
mod validation;

use serde::Deserialize;
use std::path::Path;

use crate::display_monitor::DisplayMonitorConfig;
use crate::error::ConfigError;

// Re-export all config types
pub use api::ApiConfig;
pub use capture::CaptureConfig;
pub use controller::ControllerConfig;
pub use serial::SerialConfig;

// Re-export LED types for backwards compatibility
pub use crate::led::{Direction, StartCorner, StripConfig as LedsConfig};

/// Top-level configuration structure
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(alias = "leds")]
    pub leds: LedsConfig,
    pub capture: CaptureConfig,
    pub serial: SerialConfig,
    pub controller: ControllerConfig,
    #[serde(default)]
    pub display: DisplayMonitorConfig,
    #[serde(default)]
    pub api: ApiConfig,
}

impl Config {
    /// Load configuration from a TOML file
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let contents = std::fs::read_to_string(path)
            .map_err(|_| ConfigError::FileNotFound(path.to_path_buf()))?;

        let config: Config =
            toml::from_str(&contents).map_err(|e| ConfigError::ParseError(e.to_string()))?;

        config.validate()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leds_total() {
        let leds = LedsConfig {
            top: 48,
            right: 19,
            bottom: 48,
            left: 19,
            start_corner: StartCorner::default(),
            direction: Direction::default(),
        };
        assert_eq!(leds.total(), 134);
    }
}
