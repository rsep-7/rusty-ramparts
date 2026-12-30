use crate::world::{coordinates::TilePosition, grid::Grid, terrain::TerrainGrid};
use std::{cmp::Reverse, collections::BinaryHeap};

/// Navigation state of a single cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::world) enum FlowCell {
    Unreachable,
    Next(TilePosition),
    Destination,
}

/// Stores the next step towards a shared destination for each reachable tile.
#[derive(Debug, Clone)]
pub(in crate::world) struct FlowField {
    grid: Grid<FlowCell>,
}

impl FlowField {
    /// Initializes a field with only the destination marked reachable.
    fn new(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
        movement_cost: &impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<Self> {
        terrain_grid.get(destination)?;
        movement_cost(destination)?;

        let mut grid = Grid::new(
            terrain_grid.width(),
            terrain_grid.height(),
            FlowCell::Unreachable,
        );

        grid[destination] = FlowCell::Destination;
        Some(Self { grid })
    }

    /// Computes cheapest routes using the supplied traversal costs (`None` blocks a tile).
    pub(in crate::world) fn compute(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
        movement_cost: impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<Self> {
        let mut flow_field = Self::new(terrain_grid, destination, &movement_cost)?;
        let mut costs = Grid::new(terrain_grid.width(), terrain_grid.height(), u32::MAX);
        let mut queue = BinaryHeap::new();

        costs[destination] = 0;
        queue.push(Reverse((0, destination)));

        while let Some(Reverse((cost, position))) = queue.pop() {
            // No stale entries with the current tile-based cost model.
            // Keep this guard for future distance-dependent movement costs.
            if cost > costs[position] {
                continue;
            }

            // Waypoint movement only supports straight steps.
            for neighbour in terrain_grid.neighbours(position).filter(|neighbour| {
                neighbour.row == position.row || neighbour.column == position.column
            }) {
                // Reverse traversal charges the tile being left in the forward direction.
                let Some(step_cost) = movement_cost(neighbour) else {
                    continue;
                };

                let new_cost = cost.checked_add(step_cost)?;

                if new_cost < costs[neighbour] {
                    costs[neighbour] = new_cost;
                    queue.push(Reverse((new_cost, neighbour)));
                    flow_field.grid[neighbour] = FlowCell::Next(position);
                }
            }
        }
        Some(flow_field)
    }

    /// Computes routes using terrain costs alone.
    pub fn compute_from_terrain(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
    ) -> Option<Self> {
        Self::compute(terrain_grid, destination, |position| {
            let tile = terrain_grid.get(position)?;
            tile.movement_cost()
        })
    }

    pub(in crate::world) fn get(&self, position: TilePosition) -> Option<FlowCell> {
        self.grid.get(position).copied()
    }

    /// Returns whether a tile can reach the destination, including the destination itself.
    pub(in crate::world) fn is_reachable(&self, position: TilePosition) -> bool {
        matches!(
            self.get(position),
            Some(FlowCell::Next(_)) | Some(FlowCell::Destination)
        )
    }
}
