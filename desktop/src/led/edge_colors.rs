//! Edge colors captured from screen

use super::rgb::RGB;
use super::strip::Edge;

/// Edge colors captured from screen
#[derive(Debug)]
pub struct EdgeColors {
    pub top: Vec<RGB>,
    pub right: Vec<RGB>,
    pub bottom: Vec<RGB>,
    pub left: Vec<RGB>,
}

impl EdgeColors {
    /// Calculate total number of LEDs
    #[inline]
    pub fn total(&self) -> usize {
        self.top.len() + self.right.len() + self.bottom.len() + self.left.len()
    }

    /// Get colors for a specific edge
    #[inline]
    pub fn get(&self, edge: Edge) -> &[RGB] {
        match edge {
            Edge::Top => &self.top,
            Edge::Right => &self.right,
            Edge::Bottom => &self.bottom,
            Edge::Left => &self.left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edge_colors_total() {
        let edges = EdgeColors {
            top: vec![RGB::black(); 48],
            right: vec![RGB::black(); 19],
            bottom: vec![RGB::black(); 48],
            left: vec![RGB::black(); 19],
        };
        assert_eq!(edges.total(), 134);
    }

    #[test]
    fn test_edge_colors_get() {
        let edges = EdgeColors {
            top: vec![RGB::new(1, 0, 0)],
            right: vec![RGB::new(2, 0, 0)],
            bottom: vec![RGB::new(3, 0, 0)],
            left: vec![RGB::new(4, 0, 0)],
        };
        assert_eq!(edges.get(Edge::Top)[0].r, 1);
        assert_eq!(edges.get(Edge::Right)[0].r, 2);
        assert_eq!(edges.get(Edge::Bottom)[0].r, 3);
        assert_eq!(edges.get(Edge::Left)[0].r, 4);
    }
}
