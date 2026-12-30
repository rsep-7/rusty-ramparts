use super::terrain::Tile;
use super::*;
use glam::Vec2;

const MOVEMENT_TICK: f32 = 1.0 / 60.0;

fn tile_pos(column: usize, row: usize) -> TilePosition {
    TilePosition { column, row }
}

fn spawn_test_enemy(world: &mut World, position: TilePosition, speed: f32) -> EnemyKey {
    world
        .spawn_enemy(
            position,
            Health::new(100),
            MovementSpeed::new(speed).unwrap(),
        )
        .unwrap()
}

fn enemy_pos(world: &World, key: EnemyKey) -> Vec2 {
    world.entities().get(key).unwrap().position().as_vec2()
}

/// Creates a world from a drawn map with portal `P`, flag `F`, grass `.`, rocks `^` and swamp `%`.
fn world_from_map(map: &str) -> World {
    const LEGEND: &str = r#"
[legend]
. = grass
^ = rock
% = swamp
P = grass {"object": "portal"}
F = grass {"object": "flag"}
"#;
    World::new(Map::parse(&format!("{LEGEND}[map]\n{map}")).unwrap())
}

fn enemy_tile(world: &World, key: EnemyKey) -> TilePosition {
    let position = world.entities().get(key).unwrap().position();
    position.to_tile_position().unwrap()
}

#[test]
fn enemy_reaches_the_flag_without_touching_rocks_or_the_border() {
    let mut world = world_from_map(
        "P..^...\n\
         ...^...\n\
         .......\n\
         ...^...\n\
         ...^..F",
    );
    let (portal, flag) = (world.portal(), world.flag());
    let enemy = spawn_test_enemy(&mut world, portal, 2.0);
    let map_size = Vec2::new(7.0, 5.0);
    let rocks = [(3, 0), (3, 1), (3, 3), (3, 4)].map(|(x, y)| Vec2::new(x as f32, y as f32));

    for _ in 0..600 {
        world.update(MOVEMENT_TICK);
        let position = enemy_pos(&world, enemy);
        let border_distance = position.min(map_size - position).min_element();
        assert!(border_distance >= 0.249, "Touches the border: {position}");
        for rock in rocks {
            let closest = position.clamp(rock, rock + Vec2::ONE);
            assert!(position.distance(closest) >= 0.249, "Touches: {position}");
        }
    }
    assert_eq!(enemy_tile(&world, enemy), flag);
}

#[test]
fn faster_enemy_overtakes_slower_enemy_without_overlapping() {
    let flag = tile_pos(35, 5);
    let mut world = World::with_flag(TerrainGrid::new(40, 11, Tile::Grass), flag).unwrap();
    let fast = spawn_test_enemy(&mut world, tile_pos(4, 5), 2.0);
    let slow = spawn_test_enemy(&mut world, tile_pos(6, 5), 1.0);

    for _ in 0..360 {
        world.update(MOVEMENT_TICK);
        // Two enemies with a radius of 0.25 may only be pressed together slightly.
        let distance = enemy_pos(&world, fast).distance(enemy_pos(&world, slow));
        assert!(distance >= 0.47, "Enemies overlap: {distance}");
    }
    assert!(enemy_pos(&world, fast).x > enemy_pos(&world, slow).x + 0.5);
}

#[test]
fn enemy_slows_down_gradually_in_swamp() {
    // Enemies need 0.25 seconds to reach their maximum speed of 2.
    const MAX_CHANGE_PER_TICK: f32 = 2.0 / 0.25 * MOVEMENT_TICK;

    let mut world = world_from_map("P..%%%%F");
    let portal = world.portal();
    let enemy = spawn_test_enemy(&mut world, portal, 2.0);
    let mut speed = 0.0;

    for _ in 0..150 {
        world.update(MOVEMENT_TICK);
        let new_speed = world.entities().get(enemy).unwrap().velocity().length();
        assert!((new_speed - speed).abs() <= MAX_CHANGE_PER_TICK + 1e-4);
        speed = new_speed;
    }
    // The enemy is in the swamp now, where it is only half as fast.
    assert!((speed - 1.0).abs() < 1e-3, "{speed}");
}

#[test]
fn enemies_avoid_crowded_tiles() {
    use super::navigation::FlowCell;

    let mut world = world_from_map(
        ".....\n\
         P...F\n\
         .....",
    );
    let (before, crowded) = (tile_pos(1, 1), tile_pos(2, 1));
    let next_step = |world: &World| world.navigation.flow_cell(before);
    assert_eq!(next_step(&world), Some(FlowCell::Next(crowded)));

    for _ in 0..10 {
        spawn_test_enemy(&mut world, crowded, 1.0);
    }
    // Enemies are counted once per second.
    world.update(1.0);
    assert_ne!(next_step(&world), Some(FlowCell::Next(crowded)));
}

#[test]
fn removing_a_barricade_reopens_the_direct_way() {
    use super::navigation::FlowCell;

    let mut world = world_from_map(
        "P.F\n\
         ...",
    );
    let barricade = tile_pos(1, 0);
    let key = world.place_barricade(barricade).unwrap();
    assert!(!world.navigation.is_reachable(barricade));

    world.remove_barricade(key).unwrap();
    assert_eq!(world.occupancy.get(barricade), None);
    let next_step = world.navigation.flow_cell(world.portal());
    assert_eq!(next_step, Some(FlowCell::Next(barricade)));
}

#[test]
fn barricade_cannot_be_placed_on_the_edge_of_an_enemy() {
    use super::placement::PlacementError;

    let mut world = world_from_map(
        "P..F\n\
         ....",
    );
    let portal = world.portal();
    let key = spawn_test_enemy(&mut world, portal, 2.0);

    // The center is still on the first tile, but the radius of 0.25 reaches into the second.
    let enemy = world.entities_mut().get_mut(key).unwrap();
    enemy.set_kinematics(physics::KinematicState {
        position: WorldPosition::new(0.9, 0.5).unwrap(),
        velocity: Vec2::ZERO,
    });
    let result = world.place_barricade(tile_pos(1, 0));
    assert_eq!(result, Err(PlacementError::EnemyOverlap));
}

#[test]
fn enemies_cannot_spawn_where_they_could_not_walk_to_the_flag() {
    let mut world = world_from_map(".^P.F");
    for (position, error) in [
        (tile_pos(5, 0), SpawnError::OutOfBounds),
        (tile_pos(1, 0), SpawnError::UnwalkableTile),
        (tile_pos(0, 0), SpawnError::NoPathToDestination),
    ] {
        let speed = MovementSpeed::new(2.0).unwrap();
        let result = world.spawn_enemy(position, Health::new(100), speed);
        assert_eq!(result, Err(error));
    }
}

#[test]
fn update_removes_only_dead_enemies_and_invalidates_their_keys() {
    let mut world = World::with_flag(TerrainGrid::new(4, 1, Tile::Grass), tile_pos(3, 0)).unwrap();
    let dead_key = spawn_test_enemy(&mut world, tile_pos(0, 0), 2.0);
    let live_key = spawn_test_enemy(&mut world, tile_pos(1, 0), 2.0);

    for (key, damage) in [(dead_key, 100), (live_key, 99)] {
        let enemy = world.entities_mut().get_mut(key).unwrap();
        enemy.take_damage(damage);
    }
    world.update(MOVEMENT_TICK);

    assert_eq!(world.entities().iter::<Enemy>().count(), 1);
    assert!(world.entities().get(dead_key).is_none());
    assert!(world.entities().get(live_key).unwrap().is_alive());
    assert!(enemy_pos(&world, live_key).x > 1.5);
}

#[test]
fn dead_enemies_do_not_block_others() {
    let mut world = World::with_flag(TerrainGrid::new(4, 1, Tile::Grass), tile_pos(3, 0)).unwrap();
    let dead_key = spawn_test_enemy(&mut world, tile_pos(0, 0), 2.0);
    let live_key = spawn_test_enemy(&mut world, tile_pos(1, 0), 2.0);

    let enemy = world.entities_mut().get_mut(dead_key).unwrap();
    enemy.take_damage(100);
    world.update(MOVEMENT_TICK);

    assert!(world.physics.neighbours(3.0, live_key).is_empty());
}

#[test]
fn keeps_portal_and_flag_from_map() {
    let portal = tile_pos(0, 0);
    let flag = tile_pos(2, 1);
    let map = Map::new(TerrainGrid::new(3, 2, Tile::Grass), portal, flag).unwrap();
    let world = World::new(map);

    assert_eq!(world.portal(), portal);
    assert_eq!(world.flag(), flag);
}

#[test]
fn removing_a_tower_frees_only_its_tile() {
    let mut world = world_from_map(
        "P.F\n\
         ^^.",
    );
    let (first_tile, second_tile) = (tile_pos(0, 1), tile_pos(1, 1));
    let first = world.place_tower(first_tile, TowerType::Archer).unwrap();
    let second = world.place_tower(second_tile, TowerType::Flame).unwrap();
    assert_eq!(world.occupancy.get(first_tile), Some(first.into()));

    world.remove_tower(first).unwrap();
    assert_eq!(world.occupancy.get(first_tile), None);
    assert!(world.entities().get(first).is_none());

    let remaining = world.entities().get(second).unwrap();
    assert_eq!(remaining.position(), second_tile);
    assert!(remaining.tower_type() == TowerType::Flame);
}

#[test]
fn towers_can_only_be_placed_on_free_rocks() {
    use super::placement::PlacementError;

    let mut world = world_from_map("P.F^");
    let rock = tile_pos(3, 0);
    world.place_tower(rock, TowerType::Wizard).unwrap();

    for (position, error) in [
        (tile_pos(4, 0), PlacementError::OutOfBounds),
        (world.portal(), PlacementError::ReservedTile),
        (world.flag(), PlacementError::ReservedTile),
        (tile_pos(1, 0), PlacementError::InvalidTerrain),
        (rock, PlacementError::AlreadyOccupied),
    ] {
        assert_eq!(world.place_tower(position, TowerType::Frost), Err(error));
    }
}

#[test]
fn barricade_cannot_block_the_only_way_to_the_flag() {
    use super::placement::PlacementError;

    let mut world = world_from_map("P.F");
    let result = world.place_barricade(tile_pos(1, 0));
    assert_eq!(result, Err(PlacementError::PathBlocked));
    assert_eq!(world.occupancy.get(tile_pos(1, 0)), None);
}

#[test]
fn barricade_cannot_trap_an_enemy() {
    use super::placement::PlacementError;

    let mut world = world_from_map(
        "P.F\n\
         ^.^\n\
         ^.^",
    );
    spawn_test_enemy(&mut world, tile_pos(1, 2), 2.0);

    // The portal stays connected, but the enemy could no longer leave the dead end.
    let result = world.place_barricade(tile_pos(1, 1));
    assert_eq!(result, Err(PlacementError::PathBlocked));
}

#[test]
fn placing_tower_deducts_its_cost() {
    let position = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 1, row: 0 };
    let mut grid = TerrainGrid::new(2, 1, Tile::Grass);
    grid[position] = Tile::Rock;
    let mut world = World::with_flag(grid, flag).unwrap();
    let before = world.gold_stash().amount();

    world.place_tower(position, TowerType::Archer).unwrap();

    assert_eq!(
        world.gold_stash().amount(),
        before - economy::tower_cost(TowerType::Archer)
    );
}

#[test]
fn unaffordable_tower_is_rejected_without_changes() {
    use super::placement::PlacementError;

    let position = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 1, row: 0 };
    let mut grid = TerrainGrid::new(2, 1, Tile::Grass);
    grid[position] = Tile::Rock;
    let mut world = World::with_flag(grid, flag).unwrap();
    world.gold_stash = economy::GoldStash::new(0);

    assert_eq!(
        world.place_tower(position, TowerType::Archer),
        Err(PlacementError::InsufficientFunds)
    );
    assert!(world.entities().iter::<Tower>().next().is_none());
}

#[test]
fn each_barricade_costs_more_than_the_last() {
    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let first = TilePosition { column: 0, row: 1 };
    let second = TilePosition { column: 1, row: 1 };
    let map = Map::new(TerrainGrid::new(3, 2, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);

    let start = world.gold_stash().amount();
    world.place_barricade(first).unwrap();
    let after_first = world.gold_stash().amount();
    world.place_barricade(second).unwrap();
    let after_second = world.gold_stash().amount();

    assert_eq!(start - after_first, economy::barricade_cost(0));
    assert_eq!(after_first - after_second, economy::barricade_cost(1));
}

#[test]
fn blocked_barricade_keeps_gold() {
    use super::placement::PlacementError;

    let portal = TilePosition { column: 0, row: 0 };
    let blocked = TilePosition { column: 1, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let map = Map::new(TerrainGrid::new(3, 1, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);
    let before = world.gold_stash().amount();

    assert_eq!(
        world.place_barricade(blocked),
        Err(PlacementError::PathBlocked)
    );
    assert_eq!(world.gold_stash().amount(), before);
}

#[test]
fn check_placement_rejects_path_blocking_barricades() {
    use super::placement::{BuildingKind, PlacementError};

    let portal = TilePosition { column: 0, row: 0 };
    let blocked = TilePosition { column: 1, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let map = Map::new(TerrainGrid::new(3, 1, Tile::Grass), portal, flag).unwrap();
    let world = World::new(map);

    assert_eq!(
        world.validate_tile_and_affordability(blocked, BuildingKind::Barricade),
        Ok(())
    );
    assert_eq!(
        world.check_placement(blocked, BuildingKind::Barricade),
        Err(PlacementError::PathBlocked)
    );
}

#[test]
fn remove_building_removes_towers_and_barricades() {
    use super::placement::BuildingKind;

    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let barricade = TilePosition { column: 1, row: 0 };
    let tower = TilePosition { column: 0, row: 2 };
    let mut grid = TerrainGrid::new(3, 3, Tile::Grass);
    grid[tower] = Tile::Rock;
    let mut world = World::new(Map::new(grid, portal, flag).unwrap());
    world.place_barricade(barricade).unwrap();
    world.place_tower(tower, TowerType::Archer).unwrap();
    let gold = world.gold_stash().amount();

    assert_eq!(
        world.remove_building(tower),
        Some(BuildingKind::Tower(TowerType::Archer))
    );
    assert_eq!(
        world.remove_building(barricade),
        Some(BuildingKind::Barricade)
    );
    assert_eq!(world.occupancy.get(tower), None);
    assert_eq!(world.occupancy.get(barricade), None);
    assert_eq!(world.remove_building(tower), None);
    assert_eq!(
        world.remove_building(TilePosition { column: 9, row: 9 }),
        None
    );
    assert_eq!(world.gold_stash().amount(), gold);
}
