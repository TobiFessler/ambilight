//! Physical LED strip configuration
//!
//! Defines how LEDs are arranged around the screen.

use serde::{Deserialize, Serialize};

/// Starting corner for LED strip
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StartCorner {
    TopLeft,
    TopRight,
    #[default]
    BottomRight,
    BottomLeft,
}

impl StartCorner {
    /// Returns the snake_case string representation
    #[inline]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::TopLeft => "top_left",
            Self::TopRight => "top_right",
            Self::BottomRight => "bottom_right",
            Self::BottomLeft => "bottom_left",
        }
    }
}

/// Direction of LED strip traversal
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Clockwise,
    CounterClockwise,
}

impl Direction {
    /// Returns the snake_case string representation
    #[inline]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Clockwise => "clockwise",
            Self::CounterClockwise => "counter_clockwise",
        }
    }
}

/// Screen edge identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

impl Edge {
    /// Returns true if this is a horizontal edge (top or bottom)
    #[inline]
    pub const fn is_horizontal(&self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// LED strip layout configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StripConfig {
    /// Number of LEDs on top edge
    pub top: u16,
    /// Number of LEDs on right edge
    pub right: u16,
    /// Number of LEDs on bottom edge
    pub bottom: u16,
    /// Number of LEDs on left edge
    pub left: u16,
    /// Starting corner of LED strip
    #[serde(default)]
    pub start_corner: StartCorner,
    /// Direction of LED traversal
    #[serde(default)]
    pub direction: Direction,
}

impl StripConfig {
    /// Calculate total number of LEDs
    #[inline]
    pub const fn total(&self) -> usize {
        (self.top + self.right + self.bottom + self.left) as usize
    }

    /// Get LED count for a specific edge
    #[inline]
    pub const fn edge_count(&self, edge: Edge) -> u16 {
        match edge {
            Edge::Top => self.top,
            Edge::Right => self.right,
            Edge::Bottom => self.bottom,
            Edge::Left => self.left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_total() {
        let strip = StripConfig {
            top: 48,
            right: 19,
            bottom: 48,
            left: 19,
            start_corner: StartCorner::default(),
            direction: Direction::default(),
        };
        assert_eq!(strip.total(), 134);
    }

    #[test]
    fn test_edge_count() {
        let strip = StripConfig {
            top: 48,
            right: 19,
            bottom: 48,
            left: 19,
            start_corner: StartCorner::default(),
            direction: Direction::default(),
        };
        assert_eq!(strip.edge_count(Edge::Top), 48);
        assert_eq!(strip.edge_count(Edge::Right), 19);
        assert_eq!(strip.edge_count(Edge::Bottom), 48);
        assert_eq!(strip.edge_count(Edge::Left), 19);
    }

    #[test]
    fn test_edge_is_horizontal() {
        assert!(Edge::Top.is_horizontal());
        assert!(Edge::Bottom.is_horizontal());
        assert!(!Edge::Left.is_horizontal());
        assert!(!Edge::Right.is_horizontal());
    }
}
