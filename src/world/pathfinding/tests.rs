use super::{FlowCell, FlowField};
use crate::world::{
    coordinates::TilePosition,
    terrain::{TerrainGrid, Tile},
};

fn pos(column: usize, row: usize) -> TilePosition {
    TilePosition { column, row }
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

    assert_eq!(flow.get(pos(0, 0)), Some(FlowCell::Next(pos(1, 0))));
    assert_eq!(flow.get(pos(1, 0)), Some(FlowCell::Next(pos(2, 0))));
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
    for step in path.windows(2) {
        assert_eq!(flow.get(step[0]), Some(FlowCell::Next(step[1])));
    }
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

    // Four direct steps cost 700; six grass steps cost 600.
    let path = [
        pos(0, 0),
        pos(0, 1),
        pos(1, 1),
        pos(2, 1),
        pos(3, 1),
        pos(4, 1),
        pos(4, 0),
    ];
    for step in path.windows(2) {
        assert_eq!(flow.get(step[0]), Some(FlowCell::Next(step[1])));
    }
    assert!(flow.is_reachable(pos(2, 0)));
}
