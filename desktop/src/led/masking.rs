//! LED masking functions for special modes

use super::edge_colors::EdgeColors;
use super::rgb::RGB;

/// Apply standing desk mask to edge colors
///
/// Blacks out the top edge and the upper N LEDs on the left and right sides
/// to reduce glare from TV reflection when using a standing desk.
///
/// LED orientation: index 0 is at the TOP for both left and right sides
/// (following screen coordinates), so we black out the START of the array.
pub fn apply_standing_desk_mask(edges: &mut EdgeColors, side_leds_count: usize) {
    // Top edge completely black
    for led in edges.top.iter_mut() {
        *led = RGB::new(0, 0, 0);
    }

    // Upper N LEDs of the left side (start of array = top)
    let left_len = edges.left.len();
    for led in edges.left[..side_leds_count.min(left_len)].iter_mut() {
        *led = RGB::new(0, 0, 0);
    }

    // Upper N LEDs of the right side (start of array = top)
    let right_len = edges.right.len();
    for led in edges.right[..side_leds_count.min(right_len)].iter_mut() {
        *led = RGB::new(0, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standing_desk_mask_blacks_out_top() {
        let mut edges = EdgeColors {
            top: vec![RGB::new(255, 255, 255); 10],
            right: vec![RGB::new(255, 255, 255); 5],
            bottom: vec![RGB::new(255, 255, 255); 10],
            left: vec![RGB::new(255, 255, 255); 5],
        };

        apply_standing_desk_mask(&mut edges, 2);

        // Top should be all black
        for led in &edges.top {
            assert!(led.is_black());
        }

        // Bottom should be unchanged
        for led in &edges.bottom {
            assert_eq!(led.r, 255);
        }
    }

    #[test]
    fn test_standing_desk_mask_blacks_out_upper_sides() {
        let mut edges = EdgeColors {
            top: vec![RGB::new(255, 255, 255); 10],
            right: vec![RGB::new(255, 255, 255); 5],
            bottom: vec![RGB::new(255, 255, 255); 10],
            left: vec![RGB::new(255, 255, 255); 5],
        };

        apply_standing_desk_mask(&mut edges, 2);

        // Left side: upper 2 LEDs (indices 0-1) black, lower 3 (indices 2-4) unchanged
        assert!(edges.left[0].is_black());
        assert!(edges.left[1].is_black());
        assert_eq!(edges.left[2].r, 255);
        assert_eq!(edges.left[3].r, 255);
        assert_eq!(edges.left[4].r, 255);

        // Right side: same pattern
        assert!(edges.right[0].is_black());
        assert!(edges.right[1].is_black());
        assert_eq!(edges.right[2].r, 255);
        assert_eq!(edges.right[3].r, 255);
        assert_eq!(edges.right[4].r, 255);
    }

    #[test]
    fn test_standing_desk_mask_handles_small_sides() {
        let mut edges = EdgeColors {
            top: vec![RGB::new(255, 255, 255); 5],
            right: vec![RGB::new(255, 255, 255); 3],
            bottom: vec![RGB::new(255, 255, 255); 5],
            left: vec![RGB::new(255, 255, 255); 3],
        };

        // Request more LEDs than side length - should black out all side LEDs
        apply_standing_desk_mask(&mut edges, 10);

        for led in &edges.left {
            assert!(led.is_black());
        }
        for led in &edges.right {
            assert!(led.is_black());
        }
    }
}
