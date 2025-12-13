//! LED color assembly from edge colors to physical strip order

use super::edge_colors::EdgeColors;
use super::rgb::RGB;
use super::strip::{Direction, Edge, StartCorner, StripConfig};

/// Assemble edge colors into physical LED strip order
///
/// The LED order is determined by `start_corner` and `direction` in the config.
pub fn assemble_leds(edges: EdgeColors, config: &StripConfig) -> Vec<RGB> {
    let mut result = Vec::with_capacity(edges.total());

    for (edge, reversed) in edge_traversal_order(config.start_corner, config.direction) {
        let colors = edges.get(edge);

        if reversed {
            result.extend(colors.iter().rev().copied());
        } else {
            result.extend(colors.iter().copied());
        }
    }

    result
}

/// Returns the edge traversal order for a given start corner and direction.
///
/// Each tuple is (Edge, reversed) where `reversed` indicates if the edge
/// should be traversed against its natural screen-coordinate direction.
fn edge_traversal_order(start: StartCorner, dir: Direction) -> [(Edge, bool); 4] {
    // Clockwise traversal from each corner
    // bool = true means traverse against screen coordinates (reversed)
    let cw = match start {
        StartCorner::TopLeft => [
            (Edge::Top, false),
            (Edge::Right, false),
            (Edge::Bottom, true),
            (Edge::Left, true),
        ],
        StartCorner::TopRight => [
            (Edge::Right, false),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Top, false),
        ],
        StartCorner::BottomRight => [
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Top, false),
            (Edge::Right, false),
        ],
        StartCorner::BottomLeft => [
            (Edge::Left, true),
            (Edge::Top, false),
            (Edge::Right, false),
            (Edge::Bottom, true),
        ],
    };

    match dir {
        Direction::Clockwise => cw,
        Direction::CounterClockwise => {
            // Reverse order and flip each edge's direction
            let [a, b, c, d] = cw;
            [(d.0, !d.1), (c.0, !c.1), (b.0, !b.1), (a.0, !a.1)]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config(start_corner: StartCorner, direction: Direction) -> StripConfig {
        StripConfig {
            top: 2,
            right: 2,
            bottom: 2,
            left: 2,
            start_corner,
            direction,
        }
    }

    #[test]
    fn test_assemble_leds_default_order() {
        // Default: bottom_right, clockwise
        let edges = EdgeColors {
            top: vec![RGB::new(1, 0, 0), RGB::new(2, 0, 0)],
            right: vec![RGB::new(3, 0, 0), RGB::new(4, 0, 0)],
            bottom: vec![RGB::new(5, 0, 0), RGB::new(6, 0, 0)],
            left: vec![RGB::new(7, 0, 0), RGB::new(8, 0, 0)],
        };

        let config = test_config(StartCorner::BottomRight, Direction::Clockwise);
        let result = assemble_leds(edges, &config);

        // Bottom reversed: 6, 5
        assert_eq!(result[0].r, 6);
        assert_eq!(result[1].r, 5);

        // Left reversed: 8, 7
        assert_eq!(result[2].r, 8);
        assert_eq!(result[3].r, 7);

        // Top as-is: 1, 2
        assert_eq!(result[4].r, 1);
        assert_eq!(result[5].r, 2);

        // Right as-is: 3, 4
        assert_eq!(result[6].r, 3);
        assert_eq!(result[7].r, 4);
    }

    #[test]
    fn test_assemble_leds_top_left_clockwise() {
        let edges = EdgeColors {
            top: vec![RGB::new(1, 0, 0), RGB::new(2, 0, 0)],
            right: vec![RGB::new(3, 0, 0), RGB::new(4, 0, 0)],
            bottom: vec![RGB::new(5, 0, 0), RGB::new(6, 0, 0)],
            left: vec![RGB::new(7, 0, 0), RGB::new(8, 0, 0)],
        };

        let config = test_config(StartCorner::TopLeft, Direction::Clockwise);
        let result = assemble_leds(edges, &config);

        // Starting from top_left, clockwise: top -> right -> bottom_rev -> left_rev
        assert_eq!(result[0].r, 1); // top[0]
        assert_eq!(result[1].r, 2); // top[1]
        assert_eq!(result[2].r, 3); // right[0]
        assert_eq!(result[3].r, 4); // right[1]
        assert_eq!(result[4].r, 6); // bottom[1] (reversed)
        assert_eq!(result[5].r, 5); // bottom[0] (reversed)
        assert_eq!(result[6].r, 8); // left[1] (reversed)
        assert_eq!(result[7].r, 7); // left[0] (reversed)
    }

    #[test]
    fn test_assemble_leds_counter_clockwise() {
        let edges = EdgeColors {
            top: vec![RGB::new(1, 0, 0), RGB::new(2, 0, 0)],
            right: vec![RGB::new(3, 0, 0), RGB::new(4, 0, 0)],
            bottom: vec![RGB::new(5, 0, 0), RGB::new(6, 0, 0)],
            left: vec![RGB::new(7, 0, 0), RGB::new(8, 0, 0)],
        };

        let config = test_config(StartCorner::BottomRight, Direction::CounterClockwise);
        let result = assemble_leds(edges, &config);

        // Counter-clockwise from bottom_right: right_rev -> top_rev -> left -> bottom
        assert_eq!(result[0].r, 4); // right[1]
        assert_eq!(result[1].r, 3); // right[0]
        assert_eq!(result[2].r, 2); // top[1]
        assert_eq!(result[3].r, 1); // top[0]
        assert_eq!(result[4].r, 7); // left[0]
        assert_eq!(result[5].r, 8); // left[1]
        assert_eq!(result[6].r, 5); // bottom[0]
        assert_eq!(result[7].r, 6); // bottom[1]
    }
}
