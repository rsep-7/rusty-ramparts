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

impl<'a, T> IntoIterator for &'a mut Grid<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.cells.iter_mut()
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

    /// Iterates over all tile positions in row-major order.
    pub fn positions(&self) -> impl ExactSizeIterator<Item = TilePosition> {
        (0..self.cells.len()).map(|index| self.position_of(index).unwrap())
    }

    /// Returns the up to eight in-bounds neighbours, including diagonals.
    ///
    /// Returns no positions if `position` itself lies outside the grid.
    pub fn neighbours(&self, position: TilePosition) -> impl Iterator<Item = TilePosition> {
        #[rustfmt::skip]
        const NEIGHBORS: [(isize, isize); 8] = [
            (-1, -1), (-1, 0), (-1, 1),
            ( 0, -1),          ( 0, 1),
            ( 1, -1), ( 1, 0), ( 1, 1),
        ];

        self.positions_at_offsets(position, &NEIGHBORS)
    }

    /// Returns the in-bounds positions a chess knight could reach:
    /// two tiles in one direction and one to the side.
    ///
    /// Returns no positions if `position` itself lies outside the grid.
    pub fn knight_moves(&self, position: TilePosition) -> impl Iterator<Item = TilePosition> {
        #[rustfmt::skip]
        const KNIGHT_MOVES: [(isize, isize); 8] = [
                      (-2, -1),           (-2,  1),
            (-1, -2),                               (-1,  2),

            ( 1, -2),                               ( 1,  2),
                      ( 2, -1),           ( 2,  1),
        ];

        self.positions_at_offsets(position, &KNIGHT_MOVES)
    }

    /// Applies each (row, column) offset to the position and keeps the results inside the grid.
    ///
    /// Returns no positions if `position` itself lies outside the grid.
    fn positions_at_offsets(
        &self,
        position: TilePosition,
        mut offsets: &[(isize, isize)],
    ) -> impl Iterator<Item = TilePosition> {
        if !self.contains(position) {
            offsets = &[];
        }

        offsets
            .iter()
            .filter_map(move |&(row, column)| {
                Some(TilePosition {
                    row: position.row.checked_add_signed(row)?,
                    column: position.column.checked_add_signed(column)?,
                })
            })
            .filter(|candidate| self.contains(*candidate))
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(column: usize, row: usize) -> TilePosition {
        TilePosition { column, row }
    }

    #[test]
    fn knight_moves_go_two_tiles_and_one_to_the_side() {
        let grid = Grid::new(5, 5, 0u8);
        let mut moves: Vec<_> = grid.knight_moves(pos(2, 2)).collect();
        moves.sort_unstable();
        #[rustfmt::skip]
        let expected = [
            pos(0, 1), pos(0, 3),
            pos(1, 0), pos(1, 4),
            pos(3, 0), pos(3, 4),
            pos(4, 1), pos(4, 3),
        ];

        assert_eq!(moves, expected);

        // In a corner only two moves stay inside the grid.
        assert_eq!(grid.knight_moves(pos(0, 0)).count(), 2);
    }

    #[test]
    fn position_outside_grid_returns_no_neighbours() {
        let grid = Grid::new(3, 3, 0u8);
        assert!(grid.neighbours(pos(3, 1)).next().is_none());
        assert!(grid.knight_moves(pos(3, 1)).next().is_none());
    }
}
