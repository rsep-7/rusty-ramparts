use crate::world::{coordinates::TilePosition, grid::Grid, terrain::MovementCosts};
use glam::Vec2;
use ordered_float::OrderedFloat;
use std::{cmp::Reverse, collections::BinaryHeap, iter::once};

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
    fn new(destination: TilePosition, movement_costs: &MovementCosts) -> Option<Self> {
        movement_costs.get(destination).copied().flatten()?;

        let mut grid = Grid::new(
            movement_costs.width(),
            movement_costs.height(),
            FlowCell::Unreachable,
        );

        grid[destination] = FlowCell::Destination;
        Some(Self { grid })
    }

    /// Returns the normalized direction to the next tile, or `None` if there is no next step.
    fn tile_direction(&self, tile: TilePosition) -> Option<Vec2> {
        let Some(FlowCell::Next(next_tile)) = self.get(tile) else {
            return None;
        };
        (next_tile.center_vec2() - tile.center_vec2()).try_normalize()
    }

    /// Returns the direction to follow at a point, blended from the four nearest tile centers.
    ///
    /// Closer tiles count more, so the direction changes smoothly between tiles.
    /// Tiles without a next step are ignored. The result has length one,
    /// or is zero if no direction remains.
    pub fn direction_at(&self, position: Vec2) -> Vec2 {
        let tile = TilePosition::from_vec2(position);
        let nearby_tiles = once(tile).chain(self.grid.neighbours(tile));
        let mut direction = Vec2::ZERO;

        for tile in nearby_tiles {
            let Some(tile_direction) = self.tile_direction(tile) else {
                continue;
            };

            // Tiles count less the farther their center is away, and not at all from one tile on.
            let distance = (position - tile.center_vec2()).abs();
            let closeness = (1.0 - distance).max(Vec2::ZERO);
            direction += tile_direction * (closeness.x * closeness.y);
        }

        direction.normalize_or_zero()
    }

    /// Computes cheapest routes with eight-directional Dijkstra and distance-weighted terrain costs.
    /// `movement_costs` holds the cost per world unit of each tile, or `None` for blocked tiles.
    /// Returns `None` if the destination is invalid or blocked.
    pub(in crate::world) fn compute(
        destination: TilePosition,
        movement_costs: &MovementCosts,
    ) -> Option<Self> {
        /// Small extra cost for tiles touching an obstacle. It breaks ties between
        /// equally cheap routes in favour of the one with more space.
        const OBSTACLE_SURCHARGE: f64 = 1.0;

        let mut flow_field = Self::new(destination, movement_costs)?;
        let mut costs = Grid::new(
            movement_costs.width(),
            movement_costs.height(),
            f64::INFINITY,
        );
        let mut queue = BinaryHeap::new();

        costs[destination] = 0.0;
        queue.push(Reverse((OrderedFloat(0.0), destination)));

        while let Some(Reverse((OrderedFloat(cost), position))) = queue.pop() {
            // Skip stale heap entries.
            if cost > costs[position] {
                continue;
            }

            let obstacle_surcharge = if movement_costs
                .neighbours(position)
                .any(|neighbour| movement_costs[neighbour].is_none())
            {
                OBSTACLE_SURCHARGE
            } else {
                0.0
            };

            for candidate in movement_costs
                .neighbours(position)
                .chain(movement_costs.knight_moves(position))
            {
                // Evaluate the forward edge while traversing backwards from the destination.
                let Some(step_cost) = neighbour_cost(candidate, position, movement_costs) else {
                    continue;
                };

                let new_cost = cost + step_cost + obstacle_surcharge;

                if new_cost < costs[candidate] {
                    costs[candidate] = new_cost;
                    queue.push(Reverse((OrderedFloat(new_cost), candidate)));
                    flow_field.grid[candidate] = FlowCell::Next(position);
                }
            }
        }
        Some(flow_field)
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
}

/// Computes the cost between adjacent tile centers.
/// Returns `None` for invalid neighbours, blocked tiles or corner-cutting.
fn neighbour_cost(
    start: TilePosition,
    destination: TilePosition,
    movement_costs: &MovementCosts,
) -> Option<f64> {
    const SEGMENTS: usize = 4;

    for column in start.column.min(destination.column)..=start.column.max(destination.column) {
        for row in start.row.min(destination.row)..=start.row.max(destination.row) {
            let tile = TilePosition { column, row };
            movement_costs[tile]?;
        }
    }

    let start = start.center_vec2();
    let destination = destination.center_vec2();
    let mut cost_sum = 0.0;

    // Each segment is charged the cost of the tile at its midpoint.
    for index in 0..SEGMENTS {
        let share = (index as f32 + 0.5) / SEGMENTS as f32;
        let point = start.lerp(destination, share);
        let point_tile = TilePosition::from_vec2(point);
        cost_sum += movement_costs[point_tile]? as f64;
    }

    let distance = ((destination - start).as_dvec2()).length();
    Some(cost_sum / SEGMENTS as f64 * distance)
}

#[cfg(test)]
mod tests {
    use super::{FlowCell, FlowField};
    use crate::world::{
        coordinates::TilePosition,
        grid::Grid,
        terrain::{MovementCosts, TerrainGrid, Tile},
    };
    use glam::Vec2;

    fn pos(column: usize, row: usize) -> TilePosition {
        TilePosition { column, row }
    }

    fn assert_path(flow: &FlowField, path: &[TilePosition]) {
        for step in path.windows(2) {
            assert_eq!(flow.get(step[0]), Some(FlowCell::Next(step[1])));
        }
    }

    #[test]
    fn prefers_longer_but_cheaper_path() {
        let mut grid = TerrainGrid::new(5, 2, Tile::Grass);
        for column in 1..4 {
            grid[pos(column, 0)] = Tile::Swamp;
        }
        let flow = FlowField::compute(pos(4, 0), &grid.movement_costs()).unwrap();

        // The direct swamp route costs 700. The grass detour costs
        // 200 + 200 * sqrt(2), using two diagonal and two orthogonal steps.
        let path = [pos(0, 0), pos(1, 1), pos(2, 1), pos(3, 1), pos(4, 0)];
        assert_path(&flow, &path);
        assert!(flow.is_reachable(pos(2, 0)));
    }

    #[test]
    fn knight_moves_require_a_free_rectangle() {
        let start = pos(0, 0);
        let target = pos(2, 1);
        let next_step = |costs: &MovementCosts| {
            let flow = FlowField::compute(target, costs).unwrap();
            flow.get(start).unwrap()
        };
        let costs = MovementCosts::new(3, 2, Some(100));
        assert_eq!(next_step(&costs), FlowCell::Next(target));

        // The line misses (2, 0) and (0, 1), but the enemy would still touch their corners.
        for blocked in [pos(1, 0), pos(2, 0), pos(0, 1), pos(1, 1)] {
            let mut costs = costs.clone();
            costs[blocked] = None;
            assert_ne!(next_step(&costs), FlowCell::Next(target), "{blocked:?}");
        }
    }

    /// Creates a 3x3 field in which only the given tiles have a next step.
    fn flow_with_steps(steps: &[(TilePosition, TilePosition)]) -> FlowField {
        let mut grid = Grid::new(3, 3, FlowCell::Unreachable);
        for (tile, next) in steps {
            grid[*tile] = FlowCell::Next(*next);
        }
        FlowField { grid }
    }

    fn assert_direction(flow: &FlowField, position: (f32, f32), expected: Vec2) {
        let direction = flow.direction_at(position.into());
        assert!(
            direction.abs_diff_eq(expected.normalize_or_zero(), 1e-5),
            "{direction} at {position:?}"
        );
    }

    #[test]
    fn direction_at_blends_the_nearest_tiles() {
        // The left tile leads right, the right tile leads down.
        let flow = flow_with_steps(&[(pos(0, 0), pos(1, 0)), (pos(1, 0), pos(1, 1))]);

        assert_direction(&flow, (0.5, 0.5), Vec2::X);
        assert_direction(&flow, (0.75, 0.5), Vec2::new(0.75, 0.25));
        assert_direction(&flow, (1.0, 0.5), Vec2::new(0.5, 0.5));
        assert_direction(&flow, (1.25, 0.5), Vec2::new(0.25, 0.75));
        assert_direction(&flow, (1.5, 0.5), Vec2::Y);
    }
}
