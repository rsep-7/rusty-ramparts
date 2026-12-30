use crate::world::{
    TilePosition,
    entities::BuildingId,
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
