use crate::world::{TilePosition, grid::Grid, terrain::MovementCosts};
use glam::Vec2;
use rapier2d::geometry::{Polyline, PolylineFlags, SharedShape};

/// Index of a tile corner in the list of all corners.
type CornerIndex = u32;
/// Start and end corner of a wall.
type Edge = [CornerIndex; 2];

/// The walls between walkable and blocked tiles, including the map border.
pub struct StaticObstacles {
    /// All walls as one shape.
    polyline: SharedShape,
}

impl StaticObstacles {
    /// Builds the walls around all tiles without movement costs.
    pub fn new(movement_costs: &MovementCosts) -> Self {
        Self {
            polyline: SharedShape::new(obstacle_polyline(movement_costs)),
        }
    }

    /// Returns the shared geometry used by the static obstacle collider.
    pub fn shared_shape(&self) -> &SharedShape {
        &self.polyline
    }

    /// Returns the closest point on any wall.
    pub fn nearest_wall_point(&self, position: Vec2) -> Vec2 {
        self.polyline.project_local_point(position, false).point
    }
}

/// Creates a wall on every edge of a walkable tile that borders a blocked tile or the map border.
fn obstacle_polyline(movement_costs: &MovementCosts) -> Polyline {
    let corner_grid = Grid::new(movement_costs.width() + 1, movement_costs.height() + 1, ());
    let corners: Vec<Vec2> = corner_grid
        .positions()
        .map(|position| position.top_left().as_vec2())
        .collect();

    let corner_index = |column, row| {
        corner_grid
            .index_of(TilePosition { column, row })
            .expect("Tile should have four corners") as CornerIndex
    };
    let is_blocked = |column, row| {
        movement_costs
            .get(TilePosition { column, row })
            .copied()
            .flatten()
            .is_none()
    };

    let mut edges: Vec<Edge> = Vec::new();
    for TilePosition { column, row } in movement_costs.positions() {
        if is_blocked(column, row) {
            continue;
        }

        let top_left = corner_index(column, row);
        let top_right = corner_index(column + 1, row);
        let bottom_left = corner_index(column, row + 1);
        let bottom_right = corner_index(column + 1, row + 1);

        // The direction of each wall tells Rapier which side is walkable,
        // so that enemies are always pushed back to that side.
        let sides = [
            (
                row == 0 || is_blocked(column, row - 1),
                [top_right, top_left],
            ),
            (
                column == 0 || is_blocked(column - 1, row),
                [top_left, bottom_left],
            ),
            (is_blocked(column, row + 1), [bottom_left, bottom_right]),
            (is_blocked(column + 1, row), [bottom_right, top_right]),
        ];
        for (blocked, wall) in sides {
            if blocked {
                edges.push(wall);
            }
        }
    }
    Polyline::with_flags(corners, Some(edges), PolylineFlags::ORIENTED)
}
