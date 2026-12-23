use crate::world::{TilePosition, coordinates::WorldPosition};
use macroquad::math::DVec2;
/// Portion of a segment inside a tile, with normalized entry and exit times.
pub(in crate::world) struct TileTraversal {
    pub(in crate::world) tile: TilePosition,
    t_enter: f64,
    t_exit: f64,
    pub(in crate::world) exit: TraversalExit,
}

impl TileTraversal {
    /// Returns the exit point on the original segment (`direction` = end - start).
    pub(in crate::world) fn exit_position(&self, start: DVec2, direction: DVec2) -> DVec2 {
        start + self.t_exit * direction
    }
}

/// Boundary crossed when leaving a tile, or the end of the segment.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::world) enum TraversalExit {
    X,
    Y,
    Corner,
    Endpoint,
}

/// Traverses the tiles intersected by a continuous segment using 2D DDA.
pub(in crate::world) struct TileTraversalIter {
    current_tile: TilePosition,
    next_t_x_exit: f64,
    next_t_y_exit: f64,
    t_delta_x: f64,
    t_delta_y: f64,
    step_direction_x: isize,
    step_direction_y: isize,
    t_enter: f64,
}

impl TileTraversalIter {
    /// Initializes traversal, or returns `None` if the initial tile is not representable.
    pub(in crate::world) fn new(start: WorldPosition, destination: WorldPosition) -> Option<Self> {
        let direction: DVec2 = destination.as_vec2().as_dvec2() - start.as_vec2().as_dvec2();
        let initial_tile = initial_tile(start, direction)?;
        let first_boundary_t_x =
            first_boundary_t(start.as_vec2().x.into(), initial_tile.column, direction.x);
        let first_boundary_t_y =
            first_boundary_t(start.as_vec2().y.into(), initial_tile.row, direction.y);
        let t_delta_x = 1.0 / (direction.x.abs());
        let t_delta_y = 1.0 / (direction.y.abs());

        let step_direction_x = if direction.x == 0.0 {
            0
        } else {
            direction.x.signum() as isize
        };
        let step_direction_y = if direction.y == 0.0 {
            0
        } else {
            direction.y.signum() as isize
        };

        Some(Self {
            current_tile: initial_tile,
            next_t_x_exit: first_boundary_t_x,
            next_t_y_exit: first_boundary_t_y,
            t_delta_x,
            t_delta_y,
            step_direction_x,
            step_direction_y,
            t_enter: 0.0,
        })
    }
}

impl Iterator for TileTraversalIter {
    type Item = TileTraversal;
    fn next(&mut self) -> Option<Self::Item> {
        if self.t_enter >= 1.0 {
            return None;
        }

        const CORNER_EPSILON: f64 = 1e-12;
        let t_exit = self.next_t_x_exit.min(self.next_t_y_exit).min(1.0);

        let exit = if t_exit >= 1.0 {
            TraversalExit::Endpoint
        } else if (self.next_t_x_exit - self.next_t_y_exit).abs() <= CORNER_EPSILON {
            TraversalExit::Corner
        } else if t_exit == self.next_t_x_exit {
            TraversalExit::X
        } else {
            TraversalExit::Y
        };

        let tile_traversal = TileTraversal {
            tile: self.current_tile,
            t_enter: self.t_enter,
            t_exit,
            exit,
        };

        self.t_enter = t_exit;

        if t_exit >= 1.0 {
            return Some(tile_traversal);
        }

        if matches!(exit, TraversalExit::X | TraversalExit::Corner) {
            self.next_t_x_exit += self.t_delta_x;

            let Some(next_tile_column) = self
                .current_tile
                .column
                .checked_add_signed(self.step_direction_x)
            else {
                self.t_enter = 1.0;
                return Some(tile_traversal);
            };

            self.current_tile.column = next_tile_column;
        }
        if matches!(exit, TraversalExit::Y | TraversalExit::Corner) {
            self.next_t_y_exit += self.t_delta_y;
            let Some(next_tile_row) = self
                .current_tile
                .row
                .checked_add_signed(self.step_direction_y)
            else {
                self.t_enter = 1.0;
                return Some(tile_traversal);
            };

            self.current_tile.row = next_tile_row;
        }

        Some(tile_traversal)
    }
}

impl std::iter::FusedIterator for TileTraversalIter {}

fn initial_tile(start: WorldPosition, direction: DVec2) -> Option<TilePosition> {
    let mut tile_position = start.to_tile_position()?;

    // At a boundary, start in the tile the segment enters rather than leaving.
    if start.as_vec2().x.fract() == 0.0 && direction.x < 0.0 {
        tile_position.column = tile_position.column.checked_sub(1)?;
    }
    if start.as_vec2().y.fract() == 0.0 && direction.y < 0.0 {
        tile_position.row = tile_position.row.checked_sub(1)?;
    }

    Some(tile_position)
}

fn first_boundary_t(start: f64, tile_index: usize, direction: f64) -> f64 {
    if direction == 0.0 {
        return f64::INFINITY;
    }

    let add = if direction > 0.0 { 1 } else { 0 };
    let boundary = (tile_index + add) as f64;

    (boundary - start) / direction
}

/// Computes distance-weighted terrain costs along a segment, rejecting blocked tiles and corner-cutting.
/// Returns `None` if the segment cannot be traversed completely.
pub fn segment_cost(
    start: WorldPosition,
    destination: WorldPosition,
    movement_cost: impl Fn(TilePosition) -> Option<u32>,
) -> Option<f64> {
    let traversals = TileTraversalIter::new(start, destination)?;
    let mut segment_cost = 0.0;
    let start_vec = start.as_vec2().as_dvec2();
    let destination_vec = destination.as_vec2().as_dvec2();
    let direction = destination_vec - start_vec;
    const CORNER_CLEARANCE: f64 = 0.001;

    for traversal in traversals {
        if traversal.exit != TraversalExit::Endpoint {
            let tile_border = traversal.exit_position(start_vec, direction);
            let closest_corner = tile_border.round();
            let distance_to_corner = tile_border.distance(closest_corner);

            // Treat near-corner crossings like exact corners to avoid rounding-dependent shortcuts.
            if (traversal.exit == TraversalExit::Corner || distance_to_corner < CORNER_CLEARANCE)
                && !is_corner_clear(
                    closest_corner.x as usize,
                    closest_corner.y as usize,
                    &movement_cost,
                )
            {
                return None;
            }
        }

        let tile_cost = movement_cost(traversal.tile)? as f64;
        segment_cost += (traversal.t_exit - traversal.t_enter) * tile_cost;

        if traversal.t_exit >= 1.0 {
            let distance = start
                .as_vec2()
                .as_dvec2()
                .distance(destination.as_vec2().as_dvec2());
            return Some(segment_cost * distance);
        }
    }
    None
}

fn is_corner_clear(
    column: usize,
    row: usize,
    movement_cost: impl Fn(TilePosition) -> Option<u32>,
) -> bool {
    let Some(left_column) = column.checked_sub(1) else {
        return false;
    };

    let Some(top_row) = row.checked_sub(1) else {
        return false;
    };

    for x in [left_column, column] {
        for y in [top_row, row] {
            if movement_cost(TilePosition { column: x, row: y }).is_none() {
                return false;
            }
        }
    }
    true
}

/// Computes the cost between adjacent tile centers without DDA.
/// Returns `None` for invalid neighbours, blocked tiles or corner-cutting.
pub(super) fn neighbour_cost(
    start: TilePosition,
    destination: TilePosition,
    movement_cost: impl Fn(TilePosition) -> Option<u32>,
) -> Option<f64> {
    if start.column.abs_diff(destination.column) > 1
        || start.row.abs_diff(destination.row) > 1
        || start == destination
    {
        return None;
    }

    let start_cost = movement_cost(start)? as f64;
    let destination_cost = movement_cost(destination)? as f64;

    let distance = if start.column != destination.column && start.row != destination.row {
        movement_cost(TilePosition {
            column: destination.column,
            row: start.row,
        })?;
        movement_cost(TilePosition {
            column: start.column,
            row: destination.row,
        })?;
        std::f64::consts::SQRT_2
    } else {
        1.0
    };
    // Half of the center-to-center segment lies in each tile.
    Some(((start_cost + destination_cost) / 2.0) * distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_traversal(
        start: (f32, f32),
        destination: (f32, f32),
        expected: &[(usize, usize, f64, f64)],
    ) {
        let start = WorldPosition::new(start.0, start.1).unwrap();
        let destination = WorldPosition::new(destination.0, destination.1).unwrap();
        let mut iter = TileTraversalIter::new(start, destination).unwrap();

        for &(column, row, t_enter, t_exit) in expected {
            let traversal = iter.next().expect("missing tile traversal");
            assert_eq!(traversal.tile, TilePosition { column, row });
            assert_eq!(traversal.t_enter, t_enter);
            assert_eq!(traversal.t_exit, t_exit);
        }

        assert!(iter.next().is_none());
        assert!(iter.next().is_none());
    }

    #[test]
    fn traverses_tiles_in_crossing_order() {
        assert_traversal(
            (0.5, 2.5),
            (2.5, 1.5),
            &[
                (0, 2, 0.0, 0.25),
                (1, 2, 0.25, 0.5),
                (1, 1, 0.5, 0.75),
                (2, 1, 0.75, 1.0),
            ],
        );
    }

    #[test]
    fn handles_axis_aligned_segments_and_boundary_endpoints() {
        assert_traversal(
            (3.0, 1.0),
            (1.0, 1.0),
            &[(2, 1, 0.0, 0.5), (1, 1, 0.5, 1.0)],
        );
        assert_traversal(
            (1.0, 0.0),
            (1.0, 2.0),
            &[(1, 0, 0.0, 0.5), (1, 1, 0.5, 1.0)],
        );
    }

    #[test]
    fn crosses_corners_without_visiting_side_tiles() {
        assert_traversal(
            (3.0, 3.0),
            (1.0, 1.0),
            &[(2, 2, 0.0, 0.5), (1, 1, 0.5, 1.0)],
        );
    }

    #[test]
    fn handles_segments_within_one_tile() {
        for destination in [(1.25, 2.25), (1.75, 2.75)] {
            assert_traversal((1.25, 2.25), destination, &[(1, 2, 0.0, 1.0)]);
        }
    }

    #[test]
    fn stops_at_the_coordinate_range_boundary() {
        assert_traversal((0.5, 0.5), (-0.5, 0.5), &[(0, 0, 0.0, 0.5)]);
        assert_traversal((0.5, 0.5), (0.5, -0.5), &[(0, 0, 0.0, 0.5)]);

        let start = WorldPosition::new(0.0, 0.5).unwrap();
        let destination = WorldPosition::new(-1.0, 0.5).unwrap();
        assert!(TileTraversalIter::new(start, destination).is_none());
    }

    #[test]
    fn segment_cost_checks_traversed_tiles() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let destination = WorldPosition::new(2.5, 0.5).unwrap();

        assert_eq!(segment_cost(start, destination, |_| Some(100)), Some(200.0));
        for column in 0..3 {
            assert_eq!(
                segment_cost(start, destination, |tile| {
                    (tile.column != column).then_some(100)
                }),
                None
            );
        }
    }

    #[test]
    fn segment_cost_weights_terrain_by_traversed_distance() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let destination = WorldPosition::new(2.5, 0.5).unwrap();
        let movement_cost = |tile: TilePosition| Some(if tile.column == 1 { 200 } else { 100 });

        assert_eq!(segment_cost(start, destination, movement_cost), Some(300.0));
        assert_eq!(segment_cost(destination, start, movement_cost), Some(300.0));
    }

    #[test]
    fn segment_cost_uses_euclidean_distance() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let destination = WorldPosition::new(1.5, 1.5).unwrap();
        let cost = segment_cost(start, destination, |_| Some(100)).unwrap();
        assert!((cost - 100.0 * 2.0_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn segment_cost_handles_zero_length_segments() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        assert_eq!(segment_cost(start, start, |_| Some(100)), Some(0.0));
        assert_eq!(segment_cost(start, start, |_| None), None);
    }

    #[test]
    fn segment_cost_prevents_corner_cutting() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let destination = WorldPosition::new(1.5, 1.5).unwrap();

        assert!(segment_cost(start, destination, |_| Some(100)).is_some());
        for blocked in [
            TilePosition { column: 1, row: 0 },
            TilePosition { column: 0, row: 1 },
        ] {
            assert_eq!(
                segment_cost(start, destination, |tile| {
                    (tile != blocked).then_some(100)
                }),
                None
            );
        }
    }

    #[test]
    fn segment_cost_prevents_corner_cutting_with_rounding_error() {
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let destination = WorldPosition::new(2.5, 6.5).unwrap();

        assert!(segment_cost(start, destination, |_| Some(100)).is_some());
        // Accumulated boundary times at (2, 5) differ even with f64.
        for blocked in [
            TilePosition { column: 1, row: 5 },
            TilePosition { column: 2, row: 4 },
        ] {
            assert_eq!(
                segment_cost(start, destination, |tile| (tile != blocked).then_some(100)),
                None,
                "corner cutting through {blocked:?}"
            );
        }
    }

    #[test]
    fn segment_cost_requires_clearance_near_blocked_corners() {
        let start = WorldPosition::new(0.5, 0.50001).unwrap();
        let destination = WorldPosition::new(1.5, 1.5).unwrap();
        let blocked = TilePosition { column: 1, row: 0 };
        let cost = |tile| (tile != blocked).then_some(100);

        for (start, destination) in [(start, destination), (destination, start)] {
            assert!(segment_cost(start, destination, |_| Some(100)).is_some());
            assert!(segment_cost(start, destination, cost).is_none());
        }

        let safe_start = WorldPosition::new(0.5, 0.51).unwrap();
        assert!(segment_cost(safe_start, destination, cost).is_some());
    }

    #[test]
    fn neighbour_cost_matches_segment_cost() {
        let start = TilePosition { column: 0, row: 0 };
        let right = TilePosition { column: 1, row: 0 };
        let below = TilePosition { column: 0, row: 1 };
        let diagonal = TilePosition { column: 1, row: 1 };

        for destination in [right, below, diagonal] {
            for blocked in [None, Some(start), Some(right), Some(below), Some(diagonal)] {
                let cost = |tile: TilePosition| {
                    (Some(tile) != blocked).then_some(if tile.column == 0 { 100 } else { 200 })
                };
                assert_eq!(
                    neighbour_cost(start, destination, cost),
                    segment_cost(start.center(), destination.center(), cost)
                );
            }
        }
    }

    #[test]
    fn neighbour_cost_rejects_non_neighbours() {
        let start = TilePosition { column: 0, row: 0 };
        for destination in [
            start,
            TilePosition { column: 2, row: 0 },
            TilePosition { column: 0, row: 2 },
        ] {
            assert_eq!(neighbour_cost(start, destination, |_| Some(100)), None);
        }
    }

    #[test]
    fn segment_cost_rejects_incomplete_traversals() {
        let outside = WorldPosition::new(-0.5, 0.5).unwrap();
        let inside = WorldPosition::new(0.5, 0.5).unwrap();

        assert_eq!(segment_cost(outside, inside, |_| Some(100)), None);
        assert_eq!(segment_cost(inside, outside, |_| Some(100)), None);
    }
}
