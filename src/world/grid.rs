// TODO: remove once the grid is used in the game loop.
#![allow(dead_code)]

//! The tile grid that makes up the game map.

use super::grid2d::Grid2D;

// Preserve the existing terrain-grid coordinate and error types.
#[allow(unused_imports)]
pub use super::grid2d::{GridPosition, OutOfBounds};

/// The terrain type of a single grid tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Grass,
    Rock,
    Swamp,
    Water,
}

/// Gameplay properties of a tile type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileProperties {
    /// Whether barricades can be built on this tile type.
    pub barricade_buildable: bool,
    /// Whether towers can be built directly on this tile type, without a barricade beneath.
    pub tower_buildable: bool,
    /// Speed multiplier for enemies walking on this tile type, or `None` if it cannot be walked on.
    pub movement_coefficient: Option<f32>,
}

impl Tile {
    /// Returns the gameplay properties of this tile type.
    pub fn properties(self) -> TileProperties {
        match self {
            Tile::Grass => TileProperties {
                barricade_buildable: true,
                tower_buildable: false,
                movement_coefficient: Some(1.0),
            },
            Tile::Rock => TileProperties {
                barricade_buildable: false,
                tower_buildable: true,
                movement_coefficient: None,
            },
            Tile::Swamp => TileProperties {
                barricade_buildable: false,
                tower_buildable: false,
                movement_coefficient: Some(0.5),
            },
            Tile::Water => TileProperties {
                barricade_buildable: false,
                tower_buildable: false,
                movement_coefficient: None,
            },
        }
    }

    /// Returns `true` if enemies can walk on this tile type.
    pub fn is_walkable(self) -> bool {
        self.properties().movement_coefficient.is_some()
    }

    /// Returns `true` if barricades can be built on this tile type.
    pub fn can_build_barricade(self) -> bool {
        self.properties().barricade_buildable
    }

    /// Returns `true` if towers can be built directly on this tile type, without a barricade.
    pub fn can_build_tower(self) -> bool {
        self.properties().tower_buildable
    }
}

/// A rectangular map of tiles.
pub type Grid = Grid2D<Tile>;
