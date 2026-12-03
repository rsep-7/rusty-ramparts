#![allow(dead_code)]

/// Tile position on the grid, counted from the top-left corner, starting with 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridPosition {
    pub column: usize,
    pub row: usize,
}

/// Error returned when a position lies outside the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfBounds;

#[derive(Debug, Clone)]
pub struct Grid2D<T> {
    width: usize,
    height: usize,
    /// Tiles are stored row-by-row.
    tiles: Vec<T>,
}

impl<T> Grid2D<T> {
    /// Creates a grid of the given size, filled with the given value.
    pub fn new(width: usize, height: usize, initial_value: T) -> Self
    where
        T: Clone,
    {
        let tiles =
            vec![initial_value; width.checked_mul(height).expect("grid dimensions overflow")];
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
        self.index_of(pos).is_some()
    }

    /// Returns the value at the position, or `None` if it lies outside the grid.
    pub fn get(&self, pos: GridPosition) -> Option<&T> {
        self.index_of(pos).map(|index| &self.tiles[index])
    }

    /// Replaces the tile at the position.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfBounds`] if the position lies outside the grid.
    pub fn set(&mut self, pos: GridPosition, tile: T) -> Result<(), OutOfBounds> {
        let index = self.index_of(pos).ok_or(OutOfBounds)?;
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
    pub(super) fn index_of(&self, pos: GridPosition) -> Option<usize> {
        if pos.row >= self.height || pos.column >= self.width {
            return None;
        }
        let index = self.width * pos.row + pos.column;
        Some(index)
    }

    pub(super) fn position_of(&self, index: usize) -> Option<GridPosition> {
        if index >= self.tiles.len() {
            return None;
        }

        let row = index / self.width;
        let column = index % self.width;

        Some(GridPosition { column, row })
    }

    pub(super) fn tile_count(&self) -> usize {
        self.tiles.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_grid_is_filled_with_initial_value() {
        let grid = Grid2D::new(3, 2, 0u8);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        assert_eq!(grid.get(GridPosition { column: 0, row: 0 }), Some(&0));
        assert_eq!(grid.get(GridPosition { column: 2, row: 0 }), Some(&0));
        assert_eq!(grid.get(GridPosition { column: 0, row: 1 }), Some(&0));
        assert_eq!(grid.get(GridPosition { column: 2, row: 1 }), Some(&0));
    }

    #[test]
    fn index_counts_row_by_row() {
        let grid = Grid2D::new(3, 2, 0u8);
        assert_eq!(grid.index_of(GridPosition { column: 0, row: 0 }), Some(0));
        assert_eq!(grid.index_of(GridPosition { column: 1, row: 0 }), Some(1));
        assert_eq!(grid.index_of(GridPosition { column: 2, row: 0 }), Some(2));
        assert_eq!(grid.index_of(GridPosition { column: 0, row: 1 }), Some(3));
        assert_eq!(grid.index_of(GridPosition { column: 1, row: 1 }), Some(4));
        assert_eq!(grid.index_of(GridPosition { column: 2, row: 1 }), Some(5));
    }

    #[test]
    fn get_outside_grid_returns_none() {
        let grid = Grid2D::new(3, 2, 0u8);
        assert_eq!(grid.get(GridPosition { column: 3, row: 0 }), None);
        assert_eq!(grid.get(GridPosition { column: 0, row: 2 }), None);
    }

    #[test]
    fn set_then_get_returns_new_tile() {
        let mut grid = Grid2D::new(3, 2, 0u8);
        assert_eq!(grid.set(GridPosition { column: 2, row: 1 }, 1), Ok(()));
        assert_eq!(grid.get(GridPosition { column: 2, row: 1 }), Some(&1));
    }

    #[test]
    fn set_outside_grid_returns_error() {
        let mut grid = Grid2D::new(3, 2, 0u8);
        assert_eq!(
            grid.set(GridPosition { column: 2, row: 2 }, 1),
            Err(OutOfBounds)
        );
        assert_eq!(
            grid.set(GridPosition { column: 3, row: 1 }, 1),
            Err(OutOfBounds)
        );
    }

    #[test]
    fn contains_checks_bounds() {
        let grid = Grid2D::new(3, 2, 0u8);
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
        let grid = Grid2D::new(3, 3, 0u8);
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
        let grid = Grid2D::new(3, 3, 0u8);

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
        let grid = Grid2D::new(3, 3, 0u8);
        let mut neighbours = grid.neighbours(GridPosition { column: 3, row: 1 });
        assert!(neighbours.next().is_none());
    }
}
