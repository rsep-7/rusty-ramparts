// TODO: remove once the grid is used in the game loop.
#![allow(dead_code)]

//! The tile grid that makes up the game map.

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

/// Tile position on the grid, counted from the top-left corner, starting with 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridPosition {
    pub column: usize,
    pub row: usize,
}

/// Error returned when a position lies outside the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfBounds;

/// A rectangular map of tiles.
#[derive(Debug, Clone)]
pub struct Grid {
    width: usize,
    height: usize,
    /// Tiles are stored row-by-row.
    tiles: Vec<Tile>,
}

impl Grid {
    /// Creates a grid of the given size, with grass tiles only.
    pub fn new(width: usize, height: usize) -> Self {
        let tiles = vec![Tile::Grass; width * height];
        Self {
            width,
            height,
            tiles,
        }
    }

    /// Returns the number of columns.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the number of rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns `true` if the position lies inside the grid.
    pub fn contains(&self, pos: GridPosition) -> bool {
        self.index(pos).is_some()
    }

    /// Returns the tile type at the position, or `None` if it lies outside the grid.
    pub fn get(&self, pos: GridPosition) -> Option<Tile> {
        self.index(pos).map(|index| self.tiles[index])
    }

    /// Replaces the tile at the position.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfBounds`] if the position lies outside the grid.
    pub fn set(&mut self, pos: GridPosition, tile: Tile) -> Result<(), OutOfBounds> {
        let index = self.index(pos).ok_or(OutOfBounds)?;
        self.tiles[index] = tile;
        Ok(())
    }

    /// Returns the positions directly above, right, below and left of `pos`,
    /// skipping any that lie outside the grid.
    ///
    /// Returns no positions if `pos` itself lies outside the grid.
    pub fn neighbours(&self, pos: GridPosition) -> impl Iterator<Item = GridPosition> {
        let candidates = if self.contains(pos) {
            [
                // Top tile
                pos.row.checked_sub(1).map(|row| GridPosition {
                    column: pos.column,
                    row,
                }),
                // Right tile
                pos.column.checked_add(1).map(|column| GridPosition {
                    column,
                    row: pos.row,
                }),
                // Bottom tile
                pos.row.checked_add(1).map(|row| GridPosition {
                    column: pos.column,
                    row,
                }),
                // Left tile
                pos.column.checked_sub(1).map(|column| GridPosition {
                    column,
                    row: pos.row,
                }),
            ]
        } else {
            [None; 4]
        };
        candidates
            .into_iter()
            .flatten()
            .filter(|&candidate| self.contains(candidate))
    }

    /// Converts a position to its index in `tiles`, or `None` if it lies outside the grid.
    fn index(&self, pos: GridPosition) -> Option<usize> {
        if pos.row >= self.height || pos.column >= self.width {
            return None;
        }
        let index = self.width * pos.row + pos.column;
        Some(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_grid_is_all_grass() {
        let grid = Grid::new(3, 2);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        assert_eq!(
            grid.get(GridPosition { column: 0, row: 0 }),
            Some(Tile::Grass)
        );
        assert_eq!(
            grid.get(GridPosition { column: 2, row: 0 }),
            Some(Tile::Grass)
        );
        assert_eq!(
            grid.get(GridPosition { column: 0, row: 1 }),
            Some(Tile::Grass)
        );
        assert_eq!(
            grid.get(GridPosition { column: 2, row: 1 }),
            Some(Tile::Grass)
        );
    }

    #[test]
    fn index_counts_row_by_row() {
        let grid = Grid::new(3, 2);
        assert_eq!(grid.index(GridPosition { column: 0, row: 0 }), Some(0));
        assert_eq!(grid.index(GridPosition { column: 1, row: 0 }), Some(1));
        assert_eq!(grid.index(GridPosition { column: 2, row: 0 }), Some(2));
        assert_eq!(grid.index(GridPosition { column: 0, row: 1 }), Some(3));
        assert_eq!(grid.index(GridPosition { column: 1, row: 1 }), Some(4));
        assert_eq!(grid.index(GridPosition { column: 2, row: 1 }), Some(5));
    }

    #[test]
    fn get_outside_grid_returns_none() {
        let grid = Grid::new(3, 2);
        assert_eq!(grid.get(GridPosition { column: 3, row: 0 }), None);
        assert_eq!(grid.get(GridPosition { column: 0, row: 2 }), None);
    }

    #[test]
    fn set_then_get_returns_new_tile() {
        let mut grid = Grid::new(3, 2);
        assert_eq!(
            grid.set(GridPosition { column: 2, row: 1 }, Tile::Rock),
            Ok(())
        );
        assert_eq!(
            grid.get(GridPosition { column: 2, row: 1 }),
            Some(Tile::Rock)
        );
    }

    #[test]
    fn set_outside_grid_returns_error() {
        let mut grid = Grid::new(3, 2);
        assert_eq!(
            grid.set(GridPosition { column: 2, row: 2 }, Tile::Rock),
            Err(OutOfBounds)
        );
        assert_eq!(
            grid.set(GridPosition { column: 3, row: 1 }, Tile::Rock),
            Err(OutOfBounds)
        );
    }

    #[test]
    fn contains_checks_bounds() {
        let grid = Grid::new(3, 2);
        assert!(!grid.contains(GridPosition { column: 3, row: 0 }));
        assert!(!grid.contains(GridPosition { column: 3, row: 1 }));
        assert!(!grid.contains(GridPosition { column: 0, row: 2 }));
        assert!(!grid.contains(GridPosition { column: 2, row: 2 }));
        assert!(grid.contains(GridPosition { column: 0, row: 0 }));
        assert!(grid.contains(GridPosition { column: 0, row: 1 }));
        assert!(grid.contains(GridPosition { column: 2, row: 0 }));
        assert!(grid.contains(GridPosition { column: 2, row: 1 }));
    }

    #[test]
    fn neighbour_count_depends_on_position() {
        let grid = Grid::new(3, 3);
        assert_eq!(
            grid.neighbours(GridPosition { column: 1, row: 1 }).count(),
            4
        );
        assert_eq!(
            grid.neighbours(GridPosition { column: 0, row: 0 }).count(),
            2
        );
        assert_eq!(
            grid.neighbours(GridPosition { column: 1, row: 0 }).count(),
            3
        );
        assert_eq!(
            grid.neighbours(GridPosition { column: 2, row: 2 }).count(),
            2
        );
    }

    #[test]
    fn neighbours_are_adjacent() {
        let grid = Grid::new(3, 3);

        let expected_corner = [
            GridPosition { column: 2, row: 1 },
            GridPosition { column: 1, row: 2 },
        ];
        let actual_corner = grid.neighbours(GridPosition { column: 2, row: 2 });
        assert!(actual_corner.eq(expected_corner));

        let expected_center = [
            GridPosition { column: 1, row: 0 },
            GridPosition { column: 2, row: 1 },
            GridPosition { column: 1, row: 2 },
            GridPosition { column: 0, row: 1 },
        ];
        let actual_center = grid.neighbours(GridPosition { column: 1, row: 1 });
        assert!(actual_center.eq(expected_center));
    }

    #[test]
    fn position_outside_grid_returns_no_neighbours() {
        let grid = Grid::new(3, 3);
        let mut neighbours = grid.neighbours(GridPosition { column: 3, row: 1 });
        assert!(neighbours.next().is_none());
    }
}
