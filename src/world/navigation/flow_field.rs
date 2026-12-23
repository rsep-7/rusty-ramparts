use ordered_float::NotNan;

use super::traversal::{neighbour_cost, segment_cost};

use crate::world::{
    coordinates::{TilePosition, WorldPosition},
    grid::Grid,
    terrain::TerrainGrid,
};
use std::{cmp::Reverse, collections::BinaryHeap, iter::successors};

/// Cumulative cost of following the field from the current position to a tile center.
#[derive(Debug, Clone, Copy)]
struct PathSample {
    tile: TilePosition,
    cost: f64,
}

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

    /// Computes cheapest routes with eight-directional Dijkstra and distance-weighted terrain costs.
    /// `movement_cost` returns the cost per world unit, or `None` for blocked tiles.
    /// Returns `None` if the destination is invalid or blocked.
    pub(in crate::world) fn compute(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
        movement_cost: impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<Self> {
        let mut flow_field = Self::new(terrain_grid, destination, &movement_cost)?;
        let mut costs = Grid::new(terrain_grid.width(), terrain_grid.height(), f64::INFINITY);
        let mut queue = BinaryHeap::new();

        costs[destination] = 0.0;
        queue.push(Reverse((NotNan::new(0.0).unwrap(), destination)));

        while let Some(Reverse((cost, position))) = queue.pop() {
            let cost = cost.into_inner();
            // Skip stale heap entries.
            if cost > costs[position] {
                continue;
            }

            for neighbour in terrain_grid.neighbours(position, true) {
                // Evaluate the forward edge while traversing backwards from the destination.
                let Some(step_cost) = neighbour_cost(neighbour, position, &movement_cost) else {
                    continue;
                };

                let new_cost = cost + step_cost;

                if new_cost < costs[neighbour] {
                    costs[neighbour] = new_cost;
                    queue.push(Reverse((
                        NotNan::new(new_cost).expect("Path cost must not be NaN"),
                        neighbour,
                    )));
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

    /// Follows the field from the start tile (inclusive) to the destination.
    fn path_from(&self, start: TilePosition) -> impl Iterator<Item = TilePosition> {
        let first = match self.get(start) {
            Some(FlowCell::Unreachable) | None => None,
            Some(FlowCell::Next(..)) | Some(FlowCell::Destination) => Some(start),
        };

        successors(first, move |tile_position| {
            match self.get(*tile_position)? {
                FlowCell::Next(position) => Some(position),
                FlowCell::Destination | FlowCell::Unreachable => None,
            }
        })
    }

    /// Accumulates path costs from the actual position via successive tile centers.
    fn path_samples(
        &self,
        current: WorldPosition,
        movement_cost: impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<impl Iterator<Item = PathSample>> {
        let mut path = self.path_from(current.to_tile_position()?);
        let tile = path.next()?;
        let cost = segment_cost(current, tile.center(), &movement_cost)?;

        let initial = PathSample { tile, cost };

        Some(
            std::iter::once(initial).chain(path.scan(initial, move |sample, next_tile| {
                sample.cost += neighbour_cost(sample.tile, next_tile, &movement_cost)?;
                sample.tile = next_tile;
                Some(*sample)
            })),
        )
    }

    /// Returns the cell at the given position, or `None` outside the grid.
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

    /// Finds the visible waypoint with the greatest cost savings within the lookahead.
    /// Falls back to the current tile center, or returns `None` if no valid path starts there.
    pub(in crate::world) fn find_visible_waypoint(
        &self,
        current: WorldPosition,
        max_lookahead: usize,
        movement_cost: impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<TilePosition> {
        let mut samples = self.path_samples(current, &movement_cost)?;
        let mut best_savings = f64::NEG_INFINITY;
        let mut best_shortcut_tile = samples.next()?.tile;

        // Reject more expensive shortcuts and prefer farther waypoints on near-equal savings.
        for sample in samples.take(max_lookahead) {
            if let Some(shortcut_cost) = segment_cost(current, sample.tile.center(), &movement_cost)
                && shortcut_cost <= sample.cost * (1.0 + 1e-12)
            {
                let savings = sample.cost - shortcut_cost;

                if savings >= best_savings - sample.cost * 1e-12 {
                    best_shortcut_tile = sample.tile;
                    best_savings = savings;
                }
            }
        }
        Some(best_shortcut_tile)
    }
}

#[cfg(test)]
mod tests {
    use super::{FlowCell, FlowField};
    use crate::world::{
        coordinates::TilePosition,
        terrain::{TerrainGrid, Tile},
    };

    fn pos(column: usize, row: usize) -> TilePosition {
        TilePosition { column, row }
    }

    fn assert_path(flow: &FlowField, path: &[TilePosition]) {
        for step in path.windows(2) {
            assert_eq!(flow.get(step[0]), Some(FlowCell::Next(step[1])));
        }
    }

    #[test]
    fn rejects_invalid_destinations() {
        let mut grid = TerrainGrid::new(2, 1, Tile::Rock);
        grid[pos(1, 0)] = Tile::Water;

        for target in [pos(0, 0), pos(1, 0), pos(2, 0)] {
            assert!(FlowField::compute_from_terrain(&grid, target).is_none());
        }
    }

    #[test]
    fn directs_tiles_towards_destination() {
        let grid = TerrainGrid::new(3, 1, Tile::Grass);
        let flow = FlowField::compute_from_terrain(&grid, pos(2, 0)).unwrap();

        assert_path(&flow, &[pos(0, 0), pos(1, 0), pos(2, 0)]);
        assert_eq!(flow.get(pos(2, 0)), Some(FlowCell::Destination));

        assert!(flow.is_reachable(pos(0, 0)));
        assert!(flow.is_reachable(pos(2, 0)));
        assert_eq!(flow.get(pos(3, 0)), None);
        assert!(!flow.is_reachable(pos(3, 0)));
    }

    #[test]
    fn routes_around_obstacles() {
        let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
        grid[pos(1, 0)] = Tile::Rock;
        let flow = FlowField::compute_from_terrain(&grid, pos(2, 0)).unwrap();

        let path = [pos(0, 0), pos(0, 1), pos(1, 1), pos(2, 1), pos(2, 0)];
        assert_path(&flow, &path);
        assert_eq!(flow.get(pos(1, 0)), Some(FlowCell::Unreachable));
        assert!(!flow.is_reachable(pos(1, 0)));
    }

    #[test]
    fn marks_disconnected_tiles_unreachable() {
        let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
        grid[pos(1, 0)] = Tile::Rock;
        grid[pos(1, 1)] = Tile::Water;
        let flow = FlowField::compute_from_terrain(&grid, pos(2, 0)).unwrap();

        for position in [pos(0, 0), pos(0, 1), pos(1, 0), pos(1, 1)] {
            assert_eq!(flow.get(position), Some(FlowCell::Unreachable));
            assert!(!flow.is_reachable(position));
        }
        assert!(flow.is_reachable(pos(2, 1)));
    }

    #[test]
    fn prefers_longer_but_cheaper_path() {
        let mut grid = TerrainGrid::new(5, 2, Tile::Grass);
        for column in 1..4 {
            grid[pos(column, 0)] = Tile::Swamp;
        }
        let flow = FlowField::compute_from_terrain(&grid, pos(4, 0)).unwrap();

        // The direct swamp route costs 700. The grass detour costs
        // 200 + 200 * sqrt(2), using two diagonal and two orthogonal steps.
        let path = [pos(0, 0), pos(1, 1), pos(2, 1), pos(3, 1), pos(4, 0)];
        assert_path(&flow, &path);
        assert!(flow.is_reachable(pos(2, 0)));
    }

    #[test]
    fn visible_waypoint_accepts_cheaper_diagonal_shortcut() {
        let grid = TerrainGrid::new(3, 2, Tile::Grass);
        let start = pos(0, 0);
        let target = pos(2, 1);
        let flow = FlowField::compute_from_terrain(&grid, target).unwrap();
        let movement_cost = |position| grid.get(position)?.movement_cost();

        assert_eq!(
            flow.find_visible_waypoint(start.center(), 8, movement_cost),
            Some(target)
        );
    }

    #[test]
    fn visible_waypoint_rejects_more_expensive_swamp_shortcut() {
        let mut grid = TerrainGrid::new(5, 2, Tile::Grass);
        for column in 1..4 {
            grid[pos(column, 0)] = Tile::Swamp;
        }
        let start = pos(0, 0);
        let target = pos(4, 0);
        let flow = FlowField::compute_from_terrain(&grid, target).unwrap();
        let movement_cost = |position| grid.get(position)?.movement_cost();

        // The diagonal to (1, 1) stays on grass. The direct segments to later
        // waypoints cross swamp and cost more than the corresponding grass detour.
        assert_eq!(
            flow.find_visible_waypoint(start.center(), 8, movement_cost),
            Some(pos(1, 1))
        );
    }

    #[test]
    fn visible_waypoint_prefers_greater_savings_over_furthest_shortcut() {
        let mut grid = TerrainGrid::new(5, 4, Tile::Grass);
        for (column, row) in [
            (1, 0),
            (3, 0),
            (0, 1),
            (1, 1),
            (3, 1),
            (0, 2),
            (1, 2),
            (2, 2),
            (3, 2),
        ] {
            grid[pos(column, row)] = Tile::Swamp;
        }
        let start = pos(0, 0);
        let target = pos(4, 3);
        let flow = FlowField::compute_from_terrain(&grid, target).unwrap();
        let movement_cost = |position| grid.get(position)?.movement_cost();

        // The shortcut to (3, 2) is also valid, but (2, 1) saves more path cost.
        assert_eq!(
            flow.find_visible_waypoint(start.center(), 8, movement_cost),
            Some(pos(2, 1))
        );
    }

    #[test]
    fn prefers_diagonal_steps_on_uniform_terrain() {
        let grid = TerrainGrid::new(3, 3, Tile::Grass);
        let flow = FlowField::compute_from_terrain(&grid, pos(2, 2)).unwrap();

        assert_eq!(flow.get(pos(0, 0)), Some(FlowCell::Next(pos(1, 1))));
        assert_eq!(flow.get(pos(1, 1)), Some(FlowCell::Next(pos(2, 2))));
    }

    #[test]
    fn diagonal_path_cannot_cut_blocked_corners() {
        let mut grid = TerrainGrid::new(2, 2, Tile::Grass);
        let start = pos(0, 0);
        let target = pos(1, 1);
        grid[pos(1, 0)] = Tile::Rock;

        let flow = FlowField::compute_from_terrain(&grid, target).unwrap();
        assert_eq!(flow.get(start), Some(FlowCell::Next(pos(0, 1))));

        grid[pos(0, 1)] = Tile::Rock;
        let flow = FlowField::compute_from_terrain(&grid, target).unwrap();
        assert_eq!(flow.get(start), Some(FlowCell::Unreachable));
    }
}
