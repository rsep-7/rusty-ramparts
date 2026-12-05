use crate::world::{
    coordinates::TilePosition, grid::Grid, pathfinding::dijkstra::dijkstra, terrain::TerrainGrid,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::world) enum FlowCell {
    Unreachable,
    Next(TilePosition),
    Destination,
}

pub(in crate::world) struct FlowField {
    grid: Grid<FlowCell>,
}

impl FlowField {
    pub(super) fn new(terrain_grid: &TerrainGrid, destination: TilePosition) -> Option<Self> {
        let destination_tile = terrain_grid.get(destination)?;
        if !destination_tile.is_walkable() {
            return None;
        }

        let mut grid = Grid::new(
            terrain_grid.width(),
            terrain_grid.height(),
            FlowCell::Unreachable,
        );

        grid[destination] = FlowCell::Destination;
        Some(Self { grid })
    }

    pub(super) fn set_next_step(&mut self, position: TilePosition, next_position: TilePosition) {
        self.grid[position] = FlowCell::Next(next_position);
    }

    pub(in crate::world) fn compute(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
    ) -> Option<Self> {
        dijkstra(terrain_grid, destination)
    }

    pub(in crate::world) fn get(&self, position: TilePosition) -> Option<FlowCell> {
        self.grid.get(position).copied()
    }

    pub(in crate::world) fn is_reachable(&self, position: TilePosition) -> bool {
        matches!(
            self.get(position),
            Some(FlowCell::Next(_)) | Some(FlowCell::Destination)
        )
    }
}
