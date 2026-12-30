use glam::Vec2;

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

    /// Returns the containing tile coordinates, without checking map bounds.
    pub fn to_tile_position(self) -> Option<TilePosition> {
        let x = self.0.x;
        let y = self.0.y;

        if x < 0.0 || y < 0.0 || x >= usize::MAX as f32 || y >= usize::MAX as f32 {
            return None;
        }

        Some(TilePosition::from_vec2(Vec2 { x, y }))
    }
}

/// Tile position on the grid, counted from the top-left corner, starting with 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    pub fn center_vec2(&self) -> Vec2 {
        self.center().0
    }

    /// Returns the top-left corner in world coordinates.
    pub fn top_left(&self) -> WorldPosition {
        WorldPosition(Vec2 {
            x: self.column as f32,
            y: self.row as f32,
        })
    }

    pub fn from_vec2(position: Vec2) -> Self {
        TilePosition {
            column: position.x as usize,
            row: position.y as usize,
        }
    }
}
