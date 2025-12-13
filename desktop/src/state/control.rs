//! Runtime control state shared between API and controller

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
    /// Whether the serial connection to microcontroller is active
    pub serial_connected: bool,
    /// Whether the display is connected
    pub display_connected: bool,
}

impl Default for ControlState {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: Mode::Ambilight,
            brightness: 1.0,
            solid_color: RGB::new(255, 255, 255),
            // Start as false - controller will update once it checks actual status
            serial_connected: false,
            display_connected: false,
        }
    }
}
