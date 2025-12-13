//! RGB color representation

/// 24-bit RGB color value
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RGB {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RGB {
    /// Create a new RGB color
    #[inline]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Create a black (0, 0, 0) color
    #[inline]
    pub const fn black() -> Self {
        Self { r: 0, g: 0, b: 0 }
    }

    /// Check if the color is black
    #[inline]
    pub const fn is_black(&self) -> bool {
        self.r == 0 && self.g == 0 && self.b == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_new() {
        let rgb = RGB::new(255, 128, 0);
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 128);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_rgb_black() {
        let black = RGB::black();
        assert_eq!(black.r, 0);
        assert_eq!(black.g, 0);
        assert_eq!(black.b, 0);
        assert!(black.is_black());
    }

    #[test]
    fn test_is_black() {
        assert!(RGB::black().is_black());
        assert!(!RGB::new(1, 0, 0).is_black());
        assert!(!RGB::new(0, 1, 0).is_black());
        assert!(!RGB::new(0, 0, 1).is_black());
    }
}
