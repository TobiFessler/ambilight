//! Screen region calculations for edge extraction

/// Bounding box for a screen region
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub x_start: u32,
    pub y_start: u32,
    pub x_end: u32,
    pub y_end: u32,
}

impl Region {
    /// Create a new region
    pub const fn new(x_start: u32, y_start: u32, x_end: u32, y_end: u32) -> Self {
        Self {
            x_start,
            y_start,
            x_end,
            y_end,
        }
    }

    /// Width of the region
    #[inline]
    pub const fn width(&self) -> u32 {
        self.x_end - self.x_start
    }

    /// Height of the region
    #[inline]
    pub const fn height(&self) -> u32 {
        self.y_end - self.y_start
    }

    /// Calculate a segment region within this region (one segment per LED)
    pub fn segment(&self, index: u32, total: u32, horizontal: bool) -> Region {
        if horizontal {
            // Horizontal edge: divide width into segments
            let segment_width = self.width() as f32 / total as f32;
            Region {
                x_start: self.x_start + (index as f32 * segment_width) as u32,
                y_start: self.y_start,
                x_end: self.x_start + ((index + 1) as f32 * segment_width) as u32,
                y_end: self.y_end,
            }
        } else {
            // Vertical edge: divide height into segments
            let segment_height = self.height() as f32 / total as f32;
            Region {
                x_start: self.x_start,
                y_start: self.y_start + (index as f32 * segment_height) as u32,
                x_end: self.x_end,
                y_end: self.y_start + ((index + 1) as f32 * segment_height) as u32,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_region_dimensions() {
        let region = Region::new(10, 20, 110, 220);
        assert_eq!(region.width(), 100);
        assert_eq!(region.height(), 200);
    }

    #[test]
    fn test_horizontal_segment() {
        let region = Region::new(0, 0, 100, 10);
        let segment = region.segment(0, 4, true);
        assert_eq!(segment.x_start, 0);
        assert_eq!(segment.x_end, 25);
        assert_eq!(segment.y_start, 0);
        assert_eq!(segment.y_end, 10);
    }

    #[test]
    fn test_vertical_segment() {
        let region = Region::new(0, 0, 10, 100);
        let segment = region.segment(1, 4, false);
        assert_eq!(segment.x_start, 0);
        assert_eq!(segment.x_end, 10);
        assert_eq!(segment.y_start, 25);
        assert_eq!(segment.y_end, 50);
    }
}
