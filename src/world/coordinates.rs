use macroquad::math::Vec2;

/// Finite world coordinates in tile units (one tile is one unit wide).
#[derive(Clone, Copy, PartialEq)]
pub struct WorldPosition(Vec2);

impl WorldPosition {
    /// Returns `None` if either coordinate is non-finite.
    pub fn new(x: f32, y: f32) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Self(Vec2 { x, y }))
    }

    pub fn as_vec2(&self) -> Vec2 {
        self.0
    }

    /// Returns the displaced position, or `None` if the result is non-finite.
    pub fn offset_by(self, displacement: Vec2) -> Option<Self> {
        let new = self.as_vec2() + displacement;
        Self::new(new.x, new.y)
    }

    /// Returns the containing tile coordinates, without checking map bounds.
    pub fn to_tile_position(self) -> Option<TilePosition> {
        let x = self.0.x;
        let y = self.0.y;

        if x < 0.0 || y < 0.0 || x >= usize::MAX as f32 || y >= usize::MAX as f32 {
            return None;
        }

        Some(TilePosition {
            column: x as usize,
            row: y as usize,
        })
    }
}

/// Tile position on the grid, counted from the top-left corner, starting with 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TilePosition {
    pub column: usize,
    pub row: usize,
}

impl TilePosition {
    /// Returns the tile center in world coordinates.
    pub fn center(&self) -> WorldPosition {
        WorldPosition(Vec2 {
            x: self.column as f32 + 0.5,
            y: self.row as f32 + 0.5,
        })
    }

    /// Returns the tile center as a vector in world coordinates.
    pub fn as_vec2(&self) -> Vec2 {
        self.center().0
    }

    /// Returns the top-left corner in world coordinates.
    pub fn top_left(&self) -> WorldPosition {
        WorldPosition(Vec2 {
            x: self.column as f32,
            y: self.row as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_position_rejects_non_finite_coordinates() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(WorldPosition::new(value, 0.0).is_none());
            assert!(WorldPosition::new(0.0, value).is_none());
        }
    }

    #[test]
    fn world_position_maps_to_containing_tile() {
        for (x, y, column, row) in [(0.0, 0.0, 0, 0), (1.999, 2.5, 1, 2), (2.0, 3.0, 2, 3)] {
            assert_eq!(
                WorldPosition::new(x, y).unwrap().to_tile_position(),
                Some(TilePosition { column, row }),
            );
        }
    }

    #[test]
    fn rejects_world_positions_outside_grid_coordinate_range() {
        for (x, y) in [(-0.1, 0.0), (0.0, -0.1), (f32::MAX, 0.0), (0.0, f32::MAX)] {
            assert_eq!(WorldPosition::new(x, y).unwrap().to_tile_position(), None);
        }
    }

    #[test]
    fn grid_center_round_trips_to_same_tile() {
        let tile = TilePosition { column: 3, row: 7 };
        assert_eq!(tile.center().as_vec2(), Vec2::new(3.5, 7.5));
        assert_eq!(tile.center().to_tile_position(), Some(tile));
    }
}
