#![allow(dead_code)]

use std::ops::{Index, IndexMut};

use super::coordinates::TilePosition;

/// Error returned when a position lies outside the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfBounds;

/// A rectangular, row-major grid of cells.
#[derive(Debug, Clone)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    /// Cells are stored row-by-row.
    cells: Vec<T>,
}

impl<T> Index<TilePosition> for Grid<T> {
    type Output = T;

    fn index(&self, position: TilePosition) -> &Self::Output {
        self.get(position).expect("grid position out of bounds")
    }
}

impl<T> IndexMut<TilePosition> for Grid<T> {
    fn index_mut(&mut self, position: TilePosition) -> &mut Self::Output {
        self.get_mut(position).expect("grid position out of bounds")
    }
}

impl<T> Grid<T> {
    /// Creates a grid of the given size, filled with the given value.
    pub fn new(width: usize, height: usize, initial_value: T) -> Self
    where
        T: Clone,
    {
        let cells =
            vec![initial_value; width.checked_mul(height).expect("grid dimensions overflow")];
        Self {
            width,
            height,
            cells,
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
    pub fn contains(&self, pos: TilePosition) -> bool {
        self.index_of(pos).is_some()
    }

    /// Returns the value at the position, or `None` if it lies outside the grid.
    pub fn get(&self, pos: TilePosition) -> Option<&T> {
        self.index_of(pos).map(|index| &self.cells[index])
    }

    /// Returns mutable access to an in-bounds cell.
    pub fn get_mut(&mut self, pos: TilePosition) -> Option<&mut T> {
        self.index_of(pos).map(|index| &mut self.cells[index])
    }

    /// Replaces the value at the position.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfBounds`] if the position lies outside the grid.
    pub fn set(&mut self, position: TilePosition, value: T) -> Result<(), OutOfBounds> {
        *self.get_mut(position).ok_or(OutOfBounds)? = value;
        Ok(())
    }

    /// Returns the positions directly above, right, below and left of `pos`,
    /// skipping any that lie outside the grid.
    ///
    /// Returns no positions if `pos` itself lies outside the grid.
    pub fn neighbours(&self, pos: TilePosition) -> impl Iterator<Item = TilePosition> {
        let candidates = if self.contains(pos) {
            [
                // Top cell
                pos.row.checked_sub(1).map(|row| TilePosition {
                    column: pos.column,
                    row,
                }),
                // Right cell
                pos.column.checked_add(1).map(|column| TilePosition {
                    column,
                    row: pos.row,
                }),
                // Bottom cell
                pos.row.checked_add(1).map(|row| TilePosition {
                    column: pos.column,
                    row,
                }),
                // Left cell
                pos.column.checked_sub(1).map(|column| TilePosition {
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

    /// Converts a position to its index in `cells`, or `None` if it lies outside the grid.
    pub(super) fn index_of(&self, pos: TilePosition) -> Option<usize> {
        if pos.row >= self.height || pos.column >= self.width {
            return None;
        }
        let index = self.width * pos.row + pos.column;
        Some(index)
    }

    /// Converts a valid linear index to its tile coordinates.
    pub(super) fn position_of(&self, index: usize) -> Option<TilePosition> {
        if index >= self.cells.len() {
            return None;
        }

        let row = index / self.width;
        let column = index % self.width;

        Some(TilePosition { column, row })
    }

    /// Returns the total number of cells.
    pub(super) fn len(&self) -> usize {
        self.cells.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(column: usize, row: usize) -> TilePosition {
        TilePosition { column, row }
    }

    #[test]
    fn position_outside_grid_returns_no_neighbours() {
        let grid = Grid::new(3, 3, 0u8);
        assert!(grid.neighbours(pos(3, 1)).next().is_none());
    }
}
