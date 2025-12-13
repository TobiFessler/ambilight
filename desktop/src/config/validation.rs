//! Configuration validation logic

use crate::error::ConfigError;

use super::{CaptureConfig, Config, ControllerConfig, SerialConfig};

/// Valid baud rates for serial communication
const VALID_BAUD_RATES: &[u32] = &[9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600];

impl Config {
    /// Validate all configuration values
    pub fn validate(&self) -> Result<(), ConfigError> {
        validate_leds(&self.leds)?;
        validate_capture(&self.capture)?;
        validate_controller(&self.controller)?;
        validate_serial(&self.serial)?;
        Ok(())
    }
}

fn validate_leds(leds: &crate::led::StripConfig) -> Result<(), ConfigError> {
    if leds.top == 0 || leds.right == 0 || leds.bottom == 0 || leds.left == 0 {
        return Err(ConfigError::ValidationError(
            "All LED counts must be greater than 0".into(),
        ));
    }
    Ok(())
}

fn validate_capture(capture: &CaptureConfig) -> Result<(), ConfigError> {
    for (name, area) in [
        ("top_area", capture.top_area),
        ("right_area", capture.right_area),
        ("bottom_area", capture.bottom_area),
        ("left_area", capture.left_area),
    ] {
        if area == 0 || area > 100 {
            return Err(ConfigError::ValidationError(format!(
                "{} must be between 1 and 100, got {}",
                name, area
            )));
        }
    }

    if capture.scale_factor == 0 {
        return Err(ConfigError::ValidationError(
            "scale_factor must be at least 1".into(),
        ));
    }

    Ok(())
}

fn validate_controller(controller: &ControllerConfig) -> Result<(), ConfigError> {
    if controller.fps_cap <= 0.0 {
        return Err(ConfigError::ValidationError(
            "fps_cap must be greater than 0".into(),
        ));
    }

    // CRITICAL: Must be < ESP8266 FADE_TIMEOUT (5s)
    if controller.max_idle_time_secs >= 5.0 {
        return Err(ConfigError::ValidationError(format!(
            "max_idle_time_secs ({:.1}s) must be < 5.0s (ESP8266 FADE_TIMEOUT). \
             LEDs will fade to black after 5s without updates. Recommended: 3-4s",
            controller.max_idle_time_secs
        )));
    }

    if controller.max_idle_time_secs <= 0.0 {
        return Err(ConfigError::ValidationError(
            "max_idle_time_secs must be greater than 0".into(),
        ));
    }

    Ok(())
}

fn validate_serial(serial: &SerialConfig) -> Result<(), ConfigError> {
    if !VALID_BAUD_RATES.contains(&serial.baud_rate) {
        tracing::warn!(
            "Unusual baud rate: {}. Common values: {:?}",
            serial.baud_rate,
            VALID_BAUD_RATES
        );
    }

    if serial.max_chunk_size == 0 || serial.max_chunk_size > 512 {
        return Err(ConfigError::ValidationError(
            "max_chunk_size must be between 1 and 512".into(),
        ));
    }

    if serial.port_patterns.is_empty() && serial.explicit_port.is_none() {
        return Err(ConfigError::ValidationError(
            "Either port_patterns or explicit_port must be specified".into(),
        ));
    }

    Ok(())
}
