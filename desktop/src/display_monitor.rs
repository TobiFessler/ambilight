//! Display monitoring for automatic pause/resume
//!
//! Tracks a specific display and pauses capture when it's disconnected.

use core_foundation::base::{CFTypeRef, TCFType};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::display::CGDisplay;
use serde::{Deserialize, Serialize};

// CoreDisplay private API for display info
#[link(name = "CoreDisplay", kind = "framework")]
extern "C" {
    fn CoreDisplay_DisplayCreateInfoDictionary(display_id: u32) -> CFDictionaryRef;
}

// Core Foundation dictionary value lookup
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFDictionaryGetValue(dict: CFDictionaryRef, key: CFTypeRef) -> CFTypeRef;
}

/// Get the localized display name from CoreDisplay
pub fn get_display_name(display_id: u32) -> Option<String> {
    // Check if it's the built-in display
    let display = CGDisplay::new(display_id);
    if display.is_builtin() {
        return Some("Built-in Display".to_string());
    }

    unsafe {
        let info_dict = CoreDisplay_DisplayCreateInfoDictionary(display_id);
        if info_dict.is_null() {
            return None;
        }

        // Look for "DisplayProductName" key
        let product_name_key = CFString::from_static_string("DisplayProductName");
        let names_dict_ptr = CFDictionaryGetValue(
            info_dict,
            product_name_key.as_concrete_TypeRef() as CFTypeRef,
        );

        if names_dict_ptr.is_null() {
            core_foundation::base::CFRelease(info_dict as *const _);
            return None;
        }

        // The value is a dictionary with localized names (e.g., "en_US" -> "LG HDR WQHD")
        let names_dict: CFDictionary<CFString, CFString> =
            CFDictionary::wrap_under_get_rule(names_dict_ptr as CFDictionaryRef);

        // Get keys and values
        let (keys, values) = names_dict.get_keys_and_values();

        // Try to find English name first, then fall back to first available
        let mut result: Option<String> = None;
        let mut fallback: Option<String> = None;

        for (key_ptr, value_ptr) in keys.iter().zip(values.iter()) {
            let key = CFString::wrap_under_get_rule(*key_ptr as CFStringRef);
            let value = CFString::wrap_under_get_rule(*value_ptr as CFStringRef);
            let key_str = key.to_string();
            let value_str = value.to_string();

            // Prefer en_US
            if key_str == "en_US" {
                result = Some(value_str);
                break;
            }
            // Fall back to any English locale
            if key_str.starts_with("en") && result.is_none() {
                result = Some(value_str.clone());
            }
            // Keep first value as ultimate fallback
            if fallback.is_none() {
                fallback = Some(value_str);
            }
        }

        core_foundation::base::CFRelease(info_dict as *const _);

        result.or(fallback)
    }
}

/// Display identification configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayMonitorConfig {
    /// Enable display monitoring (default: false)
    #[serde(default)]
    pub enabled: bool,

    /// Vendor number (e.g., 7789 for LG)
    pub vendor_number: Option<u32>,

    /// Model number (e.g., 30550 for LG HDR WQHD)
    pub model_number: Option<u32>,

    /// Serial number (optional, not all displays provide unique serials)
    pub serial_number: Option<u32>,

    /// Check interval in seconds (default: 5.0)
    #[serde(default = "default_check_interval")]
    pub check_interval: f64,
}

fn default_check_interval() -> f64 {
    5.0
}

impl Default for DisplayMonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            vendor_number: None,
            model_number: None,
            serial_number: None,
            check_interval: default_check_interval(),
        }
    }
}

/// Display monitor state
pub struct DisplayMonitor {
    config: DisplayMonitorConfig,
    last_check: std::time::Instant,
    /// Cached display ID (None = not found or monitoring disabled)
    cached_display_id: Option<u32>,
}

impl DisplayMonitor {
    /// Create a new display monitor
    pub fn new(config: DisplayMonitorConfig) -> Self {
        let cached_display_id = if config.enabled {
            Self::find_display_id_static(&config)
        } else {
            None // Monitoring disabled - will use fallback (0)
        };

        if config.enabled {
            if let (Some(v), Some(m), Some(s)) = (
                config.vendor_number,
                config.model_number,
                config.serial_number,
            ) {
                match cached_display_id {
                    Some(id) => tracing::info!(
                        "Display monitor enabled (vendor={}, model={}, serial={}) - found display_id={}",
                        v, m, s, id
                    ),
                    None => tracing::warn!(
                        "Display monitor enabled (vendor={}, model={}, serial={}) - display not found",
                        v, m, s
                    ),
                }
            } else {
                match cached_display_id {
                    Some(id) => tracing::info!("Display monitor enabled - found display_id={}", id),
                    None => tracing::warn!("Display monitor enabled - display not found"),
                }
            }
        } else {
            tracing::info!("Display monitor disabled - using main display (0)");
        }

        Self {
            config,
            last_check: std::time::Instant::now(),
            cached_display_id,
        }
    }

    /// Get the display ID to capture (with caching and periodic refresh)
    ///
    /// Returns:
    /// - `Some(display_id)` if a matching display is found
    /// - `None` if monitoring is disabled or no matching display found
    ///
    /// Use `get_display_id_or_default()` for a value that always works with ScreenCaptureKit.
    pub fn get_display_id(&mut self) -> Option<u32> {
        // If monitoring is disabled, return None (caller should use fallback)
        if !self.config.enabled {
            return None;
        }

        // Check if it's time to recheck
        let elapsed = self.last_check.elapsed().as_secs_f64();
        if elapsed < self.config.check_interval {
            return self.cached_display_id;
        }

        // Time to recheck
        self.last_check = std::time::Instant::now();
        let new_display_id = Self::find_display_id_static(&self.config);

        // Log state change
        if new_display_id != self.cached_display_id {
            match (self.cached_display_id, new_display_id) {
                (None, Some(id)) => {
                    tracing::info!("Monitored display connected - display_id={}", id);
                }
                (Some(_), None) => {
                    tracing::warn!("Monitored display disconnected");
                }
                (Some(old), Some(new)) if old != new => {
                    tracing::info!("Display ID changed: {} -> {}", old, new);
                }
                _ => {}
            }
            self.cached_display_id = new_display_id;
        }

        self.cached_display_id
    }

    /// Get the display ID, falling back to main display (0) if not found
    pub fn get_display_id_or_default(&mut self) -> u32 {
        self.get_display_id().unwrap_or(0)
    }

    /// Check if the monitored display is currently connected
    pub fn check_connected(&mut self) -> bool {
        if !self.config.enabled {
            return true; // Always "connected" if monitoring disabled
        }
        self.get_display_id().is_some()
    }

    /// Static helper to find display ID by vendor/model/serial
    fn find_display_id_static(config: &DisplayMonitorConfig) -> Option<u32> {
        match CGDisplay::active_displays() {
            Ok(displays) => {
                for &display_id in &displays {
                    let disp = CGDisplay::new(display_id);

                    // Match by vendor/model/serial
                    let matches = [
                        (config.vendor_number, disp.vendor_number()),
                        (config.model_number, disp.model_number()),
                        (config.serial_number, disp.serial_number()),
                    ]
                    .iter()
                    .all(|(expected, actual)| expected.map_or(true, |e| e == *actual));

                    if matches {
                        tracing::trace!(
                            display_id,
                            vendor = disp.vendor_number(),
                            model = disp.model_number(),
                            serial = disp.serial_number(),
                            "Found matching display"
                        );
                        return Some(display_id);
                    }
                }

                // No matching display found
                None
            }
            Err(e) => {
                tracing::warn!("Failed to get active displays: {:?}", e);
                // On error, return None (transient error - will retry on next check)
                None
            }
        }
    }
}

/// Information about an active display
#[derive(Debug, Clone, Serialize)]
pub struct DisplayInfo {
    pub id: u32,
    pub name: String,
    pub vendor_number: u32,
    pub model_number: u32,
    pub serial_number: u32,
    pub width: u32,
    pub height: u32,
    pub is_main: bool,
}

/// List all active displays
pub fn list_active_displays() -> Vec<DisplayInfo> {
    let mut result = Vec::new();

    match CGDisplay::active_displays() {
        Ok(displays) => {
            let main_id = CGDisplay::main().id;

            for &display_id in &displays {
                let disp = CGDisplay::new(display_id);

                // Get display name from IOKit, fall back to generic name
                let name = get_display_name(display_id)
                    .unwrap_or_else(|| format!("Display {}", display_id));

                result.push(DisplayInfo {
                    id: display_id,
                    name,
                    vendor_number: disp.vendor_number(),
                    model_number: disp.model_number(),
                    serial_number: disp.serial_number(),
                    width: disp.pixels_wide() as u32,
                    height: disp.pixels_high() as u32,
                    is_main: display_id == main_id,
                });
            }
        }
        Err(e) => {
            tracing::warn!("Failed to list active displays: {:?}", e);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disabled_monitor_always_connected() {
        let config = DisplayMonitorConfig::default(); // enabled = false
        let mut monitor = DisplayMonitor::new(config);
        assert!(monitor.check_connected());
        assert_eq!(monitor.get_display_id_or_default(), 0);
    }

    #[test]
    fn test_enabled_monitor_checks_display() {
        let config = DisplayMonitorConfig {
            enabled: true,
            vendor_number: Some(9999), // Non-existent display
            model_number: Some(9999),
            serial_number: None,
            check_interval: 0.1,
        };
        let mut monitor = DisplayMonitor::new(config);
        // Should be false since no display matches
        assert!(!monitor.check_connected());
        assert!(monitor.get_display_id().is_none());
    }
}
