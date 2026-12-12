use crate::world::{
    TilePosition,
    entities::id::BuildingId,
    grid::{Grid, OutOfBounds},
    terrain::TerrainGrid,
};

/// Tracks at most one building per terrain tile.
pub struct OccupancyGrid(Grid<Option<BuildingId>>);

impl OccupancyGrid {
    pub fn new(grid: &TerrainGrid) -> Self {
        Self(Grid::new(grid.width(), grid.height(), None))
    }

    /// Returns the occupying building, or `None` for empty or out-of-bounds tiles.
    pub fn get(&self, position: TilePosition) -> Option<BuildingId> {
        *self.0.get(position)?
    }

    /// Occupies a free tile without overwriting an existing building.
    pub fn occupy(&mut self, position: TilePosition, id: BuildingId) -> Result<(), OccupancyError> {
        if self.get(position).is_some() {
            return Err(OccupancyError::AlreadyOccupied);
        }
        self.0.set(position, Some(id))?;
        Ok(())
    }

    /// Frees a tile and returns its previous occupant, if any.
    pub fn release(&mut self, position: TilePosition) -> Option<BuildingId> {
        let id = self.get(position)?;
        self.0.set(position, None).ok()?;
        Some(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccupancyError {
    OutOfBounds,
    AlreadyOccupied,
}

impl From<OutOfBounds> for OccupancyError {
    fn from(_: OutOfBounds) -> Self {
        OccupancyError::OutOfBounds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        entities::id::{BarricadeKey, TowerKey},
        terrain::Tile,
    };
    use slotmap::DenseSlotMap;

    #[test]
    fn occupies_and_releases_tiles() {
        let mut grid = OccupancyGrid::new(&TerrainGrid::new(2, 1, Tile::Grass));
        let position = TilePosition { column: 0, row: 0 };
        let other = TilePosition { column: 1, row: 0 };
        let tower = BuildingId::from(DenseSlotMap::<TowerKey, ()>::with_key().insert(()));
        let barricade = BuildingId::from(DenseSlotMap::<BarricadeKey, ()>::with_key().insert(()));

        assert_eq!(grid.get(position), None);
        grid.occupy(position, tower).unwrap();
        assert_eq!(grid.get(position), Some(tower));
        assert_eq!(grid.get(other), None);
        assert_eq!(grid.release(position), Some(tower));
        assert_eq!(grid.release(position), None);
        grid.occupy(position, barricade).unwrap();
        assert_eq!(grid.get(position), Some(barricade));
    }

    #[test]
    fn rejects_occupied_tiles_without_overwriting() {
        let mut grid = OccupancyGrid::new(&TerrainGrid::new(1, 1, Tile::Grass));
        let position = TilePosition { column: 0, row: 0 };
        let tower = BuildingId::from(DenseSlotMap::<TowerKey, ()>::with_key().insert(()));
        let barricade = BuildingId::from(DenseSlotMap::<BarricadeKey, ()>::with_key().insert(()));

        grid.occupy(position, tower).unwrap();
        assert_eq!(
            grid.occupy(position, barricade),
            Err(OccupancyError::AlreadyOccupied)
        );
        assert_eq!(grid.get(position), Some(tower));
    }

    #[test]
    fn rejects_out_of_bounds_positions() {
        let mut grid = OccupancyGrid::new(&TerrainGrid::new(2, 1, Tile::Grass));
        let position = TilePosition { column: 0, row: 1 };
        let tower = BuildingId::from(DenseSlotMap::<TowerKey, ()>::with_key().insert(()));

        assert_eq!(
            grid.occupy(position, tower),
            Err(OccupancyError::OutOfBounds)
        );
        assert_eq!(grid.get(position), None);
        assert_eq!(grid.release(position), None);
    }
}
