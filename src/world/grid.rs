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

    /// Returns in-bounds orthogonal neighbours, including diagonals when enabled.
    ///
    /// Returns no positions if `position` itself lies outside the grid.
    pub fn neighbours(
        &self,
        position: TilePosition,
        diagonal: bool,
    ) -> impl Iterator<Item = TilePosition> {
        #[rustfmt::skip]
        const ALL_NEIGHBORS: [(isize, isize); 8] = [
            (-1, -1), (-1, 0), (-1, 1),
            ( 0, -1),          ( 0, 1),
            ( 1, -1), ( 1, 0), ( 1, 1),
        ];

        #[rustfmt::skip]
        const ORTHOGONAL_NEIGHBORS: [(isize, isize); 4] = [
                      (-1, 0),
            ( 0, -1),          ( 0, 1),
                      ( 1, 0),
        ];

        let offsets: &[(isize, isize)] = if !self.contains(position) {
            &[]
        } else if diagonal {
            &ALL_NEIGHBORS
        } else {
            &ORTHOGONAL_NEIGHBORS
        };

        offsets
            .iter()
            .filter_map(move |&(row, column)| {
                Some(TilePosition {
                    row: position.row.checked_add_signed(row)?,
                    column: position.column.checked_add_signed(column)?,
                })
            })
            .filter(move |candidate| self.contains(*candidate))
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
    fn new_grid_is_filled_with_initial_value() {
        let grid = Grid::new(3, 2, 7u8);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        assert_eq!(grid.len(), 6);

        for row in 0..2 {
            for column in 0..3 {
                assert_eq!(grid.get(pos(column, row)), Some(&7));
            }
        }
    }

    #[test]
    fn cells_store_independent_values() {
        let mut grid = Grid::new(3, 2, 0u8);
        for (index, position) in [
            pos(0, 0),
            pos(1, 0),
            pos(2, 0),
            pos(0, 1),
            pos(1, 1),
            pos(2, 1),
        ]
        .into_iter()
        .enumerate()
        {
            grid.set(position, index as u8 + 1).unwrap();
        }

        for (index, position) in [
            pos(0, 0),
            pos(1, 0),
            pos(2, 0),
            pos(0, 1),
            pos(1, 1),
            pos(2, 1),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(grid.get(position), Some(&(index as u8 + 1)));
            assert_eq!(grid[position], index as u8 + 1);
        }

        grid[pos(1, 0)] = 9;
        assert_eq!(grid.get(pos(1, 0)), Some(&9));
        assert_eq!(grid.get(pos(1, 1)), Some(&5));
    }

    #[test]
    fn grid_access_checks_bounds() {
        let mut grid = Grid::new(3, 2, 7u8);
        for position in [pos(3, 0), pos(0, 2), pos(3, 1), pos(2, 2)] {
            assert!(!grid.contains(position));
            assert_eq!(grid.get(position), None);
            assert_eq!(grid.get_mut(position), None);
            assert_eq!(grid.set(position, 9), Err(OutOfBounds));
        }

        for row in 0..2 {
            for column in 0..3 {
                let position = pos(column, row);
                assert!(grid.contains(position));
                assert_eq!(grid.get(position), Some(&7));
            }
        }
    }

    #[test]
    fn index_and_position_round_trip() {
        let grid = Grid::new(3, 2, 0u8);
        for row in 0..2 {
            for column in 0..3 {
                let position = pos(column, row);
                let index = grid.index_of(position).unwrap();
                assert_eq!(grid.position_of(index), Some(position));
            }
        }
        for index in 0..grid.len() {
            assert_eq!(grid.index_of(grid.position_of(index).unwrap()), Some(index));
        }
        assert_eq!(grid.position_of(grid.len()), None);
        assert_eq!(Grid::new(0, 2, 0u8).position_of(0), None);
    }

    fn assert_neighbours(
        grid: &Grid<u8>,
        position: TilePosition,
        diagonal: bool,
        expected: &[TilePosition],
    ) {
        let mut actual: Vec<_> = grid.neighbours(position, diagonal).collect();
        let mut expected = expected.to_vec();
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "{position:?}, diagonal={diagonal}");
    }

    #[test]
    fn neighbours_are_adjacent() {
        let grid = Grid::new(3, 3, 0u8);
        for (position, expected) in [
            (pos(1, 1), &[pos(1, 0), pos(2, 1), pos(1, 2), pos(0, 1)][..]),
            (pos(0, 0), &[pos(1, 0), pos(0, 1)][..]),
            (pos(2, 2), &[pos(2, 1), pos(1, 2)][..]),
            (pos(1, 0), &[pos(2, 0), pos(1, 1), pos(0, 0)][..]),
        ] {
            assert_neighbours(&grid, position, false, expected);
        }
    }

    #[test]
    fn neighbours_include_diagonals_when_enabled() {
        let grid = Grid::new(3, 3, 0u8);
        for (position, expected) in [
            (
                pos(1, 1),
                &[
                    pos(0, 0),
                    pos(1, 0),
                    pos(2, 0),
                    pos(0, 1),
                    pos(2, 1),
                    pos(0, 2),
                    pos(1, 2),
                    pos(2, 2),
                ][..],
            ),
            (pos(0, 0), &[pos(1, 0), pos(0, 1), pos(1, 1)][..]),
            (pos(2, 2), &[pos(1, 1), pos(2, 1), pos(1, 2)][..]),
            (
                pos(1, 0),
                &[pos(0, 0), pos(2, 0), pos(0, 1), pos(1, 1), pos(2, 1)][..],
            ),
        ] {
            assert_neighbours(&grid, position, true, expected);
        }
    }

    #[test]
    fn position_outside_grid_returns_no_neighbours() {
        let grid = Grid::new(3, 3, 0u8);
        for diagonal in [false, true] {
            assert!(grid.neighbours(pos(3, 1), diagonal).next().is_none());
        }
    }
}
