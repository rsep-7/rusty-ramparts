use crate::world::{
    coordinates::TilePosition,
    grid::Grid,
    pathfinding::flow_field::FlowField,
    terrain::{TerrainGrid, Tile},
};
use std::{cmp::Reverse, collections::BinaryHeap};

pub(super) fn dijkstra(terrain_grid: &TerrainGrid, destination: TilePosition) -> Option<FlowField> {
    let mut flow_field = FlowField::new(terrain_grid, destination)?;
    let mut costs = Grid::new(terrain_grid.width(), terrain_grid.height(), u32::MAX);
    let mut queue = BinaryHeap::new();

    costs[destination] = 0;
    queue.push(Reverse((0, destination)));

    while let Some(Reverse((cost, position))) = queue.pop() {
        if cost > costs[position] {
            continue;
        }

        for neighbour in terrain_grid.neighbours(position) {
            let Some(step_cost) = movement_cost(terrain_grid[neighbour]) else {
                continue;
            };

            let new_cost = cost.checked_add(step_cost)?;

            if new_cost < costs[neighbour] {
                costs[neighbour] = new_cost;
                queue.push(Reverse((new_cost, neighbour)));
                flow_field.set_next_step(neighbour, position);
            }
        }
    }
    Some(flow_field)
}

fn movement_cost(tile: Tile) -> Option<u32> {
    tile.properties()
        .speed_multiplier
        .map(|multiplier| (100.0 / multiplier).round() as u32)
}
