//! The tile grid that makes up the game map.

use super::grid::Grid;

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
    pub speed_multiplier: Option<f32>,
}

impl Tile {
    /// Returns the gameplay properties of this tile type.
    pub fn properties(self) -> TileProperties {
        match self {
            Tile::Grass => TileProperties {
                barricade_buildable: true,
                tower_buildable: false,
                speed_multiplier: Some(1.0),
            },
            Tile::Rock => TileProperties {
                barricade_buildable: false,
                tower_buildable: true,
                speed_multiplier: None,
            },
            Tile::Swamp => TileProperties {
                barricade_buildable: false,
                tower_buildable: false,
                speed_multiplier: Some(0.5),
            },
            Tile::Water => TileProperties {
                barricade_buildable: false,
                tower_buildable: false,
                speed_multiplier: None,
            },
        }
    }

    /// Returns `true` if enemies can walk on this tile type.
    pub fn is_walkable(self) -> bool {
        self.properties().speed_multiplier.is_some()
    }

    /// Returns `true` if barricades can be built on this tile type.
    pub fn can_build_barricade(self) -> bool {
        self.properties().barricade_buildable
    }

    /// Returns `true` if towers can be built directly on this tile type, without a barricade.
    pub fn can_build_tower(self) -> bool {
        self.properties().tower_buildable
    }

    /// Converts terrain speed into an integer traversal cost; blocked tiles have no cost.
    pub fn movement_cost(self) -> Option<u32> {
        self.properties()
            .speed_multiplier
            .map(|multiplier| (100.0 / multiplier).round() as u32)
    }
}

/// A rectangular map of tiles.
pub type TerrainGrid = Grid<Tile>;

/// Cost per world unit of each tile, or `None` for blocked tiles.
pub type MovementCosts = Grid<Option<u32>>;

impl TerrainGrid {
    /// Returns the terrain costs of all tiles, without buildings.
    pub fn movement_costs(&self) -> MovementCosts {
        let mut cost_grid: MovementCosts = Grid::new(self.width(), self.height(), None);
        for position in self.positions() {
            let tile = self[position];
            cost_grid[position] = tile.movement_cost();
        }
        cost_grid
    }
}
