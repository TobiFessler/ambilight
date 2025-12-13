//! Brightness transformation for LED colors

use super::rgb::RGB;

/// Apply brightness scaling to LED colors
///
/// Brightness scale:
/// - 0.0: All LEDs off (black)
/// - 0.0-1.0: Linear dimming
/// - 1.0: Unchanged (default)
/// - 1.0-2.0: Boost mode - interpolates toward max brightness
/// - 2.0: Maximum boost - brightest pixel normalized to 255
pub fn apply_brightness(leds: &mut [RGB], brightness: f32) {
    // Skip if brightness is at default (1.0)
    if (brightness - 1.0).abs() < f32::EPSILON {
        return;
    }

    if brightness <= 1.0 {
        // Simple linear dimming
        for led in leds.iter_mut() {
            led.r = (led.r as f32 * brightness) as u8;
            led.g = (led.g as f32 * brightness) as u8;
            led.b = (led.b as f32 * brightness) as u8;
        }
    } else {
        // Boost mode: interpolate between current and max-normalized
        let max_val = leds
            .iter()
            .flat_map(|led| [led.r, led.g, led.b])
            .max()
            .unwrap_or(0);

        if max_val == 0 {
            return; // All black, nothing to boost
        }

        let max_scale = 255.0 / max_val as f32;
        let boost_factor = brightness - 1.0; // 0.0 to 1.0
        let scale = 1.0 + (max_scale - 1.0) * boost_factor;

        for led in leds.iter_mut() {
            led.r = (led.r as f32 * scale).min(255.0) as u8;
            led.g = (led.g as f32 * scale).min(255.0) as u8;
            led.b = (led.b as f32 * scale).min(255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brightness_unchanged_at_one() {
        let mut leds = vec![RGB::new(100, 150, 200)];
        let original = leds.clone();
        apply_brightness(&mut leds, 1.0);
        assert_eq!(leds, original);
    }

    #[test]
    fn test_brightness_dimming() {
        let mut leds = vec![RGB::new(100, 200, 50)];
        apply_brightness(&mut leds, 0.5);
        assert_eq!(leds[0].r, 50);
        assert_eq!(leds[0].g, 100);
        assert_eq!(leds[0].b, 25);
    }

    #[test]
    fn test_brightness_zero_is_black() {
        let mut leds = vec![RGB::new(255, 255, 255)];
        apply_brightness(&mut leds, 0.0);
        assert!(leds[0].is_black());
    }

    #[test]
    fn test_brightness_boost() {
        let mut leds = vec![RGB::new(100, 100, 100)];
        apply_brightness(&mut leds, 2.0);
        // At max boost, 100 should scale to 255
        assert_eq!(leds[0].r, 255);
        assert_eq!(leds[0].g, 255);
        assert_eq!(leds[0].b, 255);
    }

    #[test]
    fn test_brightness_boost_preserves_ratio() {
        let mut leds = vec![RGB::new(50, 100, 200)];
        apply_brightness(&mut leds, 2.0);
        // 200 -> 255, others scale proportionally
        assert_eq!(leds[0].b, 255);
        // 100 * (255/200) = 127.5 -> 127
        assert_eq!(leds[0].g, 127);
        // 50 * (255/200) = 63.75 -> 63
        assert_eq!(leds[0].r, 63);
    }
}
