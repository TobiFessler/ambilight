//! Runtime control state shared between API and controller

use std::path::PathBuf;

use crate::config::Config;
use crate::led::RGB;

use super::Mode;

/// Runtime control state shared between API and controller
#[derive(Debug, Clone)]
pub struct ControlState {
    /// Whether the ambilight is enabled
    pub enabled: bool,
    /// Current operating mode
    pub mode: Mode,
    /// Brightness scaling factor (0.0 - 2.0, 1.0 = unchanged)
    pub brightness: f32,
    /// Solid color when in Solid mode
    pub solid_color: RGB,
    /// Standing desk mode - disables top LEDs and upper side LEDs to reduce glare
    pub standing_desk_mode: bool,
    /// Whether the serial connection to microcontroller is active
    pub serial_connected: bool,
    /// Whether the user requested to release the serial port (for firmware updates)
    pub serial_release_requested: bool,
    /// Whether the display is connected
    pub display_connected: bool,
    /// Path to config file (for save operations)
    pub config_path: PathBuf,
    /// Current configuration (for API reads/writes)
    pub config: Config,
}

impl ControlState {
    /// Create a new ControlState with the given config
    pub fn new(config_path: PathBuf, config: Config) -> Self {
        Self {
            enabled: true,
            mode: Mode::Ambilight,
            brightness: 1.0,
            solid_color: RGB::new(255, 255, 255),
            standing_desk_mode: false,
            serial_connected: false,
            serial_release_requested: false,
            display_connected: false,
            config_path,
            config,
        }
    }
}
