use super::terrain::Tile;
use super::*;
use macroquad::math::Vec2;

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

#[test]
fn enemy_stops_at_destination_without_overshooting() {
    let target = TilePosition { column: 2, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(3, 1, Tile::Grass), target).unwrap();
    let key = world
        .spawn_enemy(
            TilePosition { column: 1, row: 0 },
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        )
        .unwrap();

    world.update(0.0);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(1.5, 0.5)
    );

    world.update(0.125);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(1.75, 0.5)
    );

    world.update(3.0);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        target.center().as_vec2()
    );

    world.update(1.0);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        target.center().as_vec2()
    );
}

#[test]
fn enemy_reaches_waypoint_center_before_turning() {
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Rock;
    let mut world = World::with_flag(grid, TilePosition { column: 2, row: 0 }).unwrap();
    let key = world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        )
        .unwrap();

    // Already inside the next tile, but not yet at its center.
    world.update(0.375);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(0.5, 1.25)
    );

    world.update(0.125);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(0.5, 1.5)
    );

    // The enemy can now turn and follow the route around the rock.
    for expected in [
        Vec2::new(1.5, 1.5),
        Vec2::new(2.5, 1.5),
        Vec2::new(2.5, 0.5),
    ] {
        world.update(0.5);
        assert_eq!(
            world.entities().get(key).unwrap().position().as_vec2(),
            expected
        );
    }
}

#[test]
fn enemy_uses_remaining_time_across_waypoints() {
    let mut grid = TerrainGrid::new(4, 2, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Rock;
    let target = TilePosition { column: 3, row: 1 };
    let mut world = World::with_flag(grid.clone(), target).unwrap();
    let mut split_world = World::with_flag(grid, target).unwrap();

    let spawn = |world: &mut World| {
        world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap()
    };
    let key = spawn(&mut world);
    let split_key = spawn(&mut split_world);

    world.update(1.25);
    for _ in 0..5 {
        split_world.update(0.25);
    }

    let expected = Vec2::new(2.0, 1.5);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        expected
    );
    assert_eq!(
        split_world
            .entities()
            .get(split_key)
            .unwrap()
            .position()
            .as_vec2(),
        expected
    );
}

#[test]
fn enemy_changes_speed_at_tile_boundaries_in_all_directions() {
    let swamp = TilePosition { column: 1, row: 1 };
    let mut grid = TerrainGrid::new(3, 3, Tile::Rock);
    grid[swamp] = Tile::Swamp;

    for (start, target) in [
        (
            TilePosition { column: 0, row: 1 },
            TilePosition { column: 2, row: 1 },
        ),
        (
            TilePosition { column: 2, row: 1 },
            TilePosition { column: 0, row: 1 },
        ),
        (
            TilePosition { column: 1, row: 0 },
            TilePosition { column: 1, row: 2 },
        ),
        (
            TilePosition { column: 1, row: 2 },
            TilePosition { column: 1, row: 0 },
        ),
    ] {
        let mut corridor = grid.clone();
        corridor[start] = Tile::Grass;
        corridor[target] = Tile::Grass;

        let mut world = World::with_flag(corridor, target).unwrap();
        let key = world
            .spawn_enemy(start, Health::new(100), MovementSpeed::new(2.0).unwrap())
            .unwrap();

        let start_position = start.center().as_vec2();
        let direction = (target.center().as_vec2() - start_position) / 2.0;

        for (duration, distance) in [
            (0.25, 0.5),   // Reach the swamp boundary.
            (0.5, 1.0),    // Reach the swamp center at half speed.
            (0.5, 1.5),    // Leave the swamp.
            (0.125, 1.75), // Back to full speed.
            (0.125, 2.0),  // Reach the target.
            (1.0, 2.0),    // Stop at the target.
        ] {
            world.update(duration);
            assert_eq!(
                world.entities().get(key).unwrap().position().as_vec2(),
                start_position + direction * distance,
                "Movement from {start:?} to {target:?} after reaching distance {distance}",
            );
        }
    }
}

#[test]
fn enemy_uses_remaining_time_across_terrain_changes() {
    let mut grid = TerrainGrid::new(3, 1, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Swamp;
    let target = TilePosition { column: 2, row: 0 };

    let mut world = World::with_flag(grid.clone(), target).unwrap();
    let mut split_world = World::with_flag(grid, target).unwrap();
    let spawn = |world: &mut World| {
        world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap()
    };
    let key = spawn(&mut world);
    let split_key = spawn(&mut split_world);

    world.update(1.375);
    for _ in 0..11 {
        split_world.update(0.125);
    }

    let expected = Vec2::new(2.25, 0.5);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        expected
    );
    assert_eq!(
        split_world
            .entities()
            .get(split_key)
            .unwrap()
            .position()
            .as_vec2(),
        expected
    );
}

#[test]
fn barricade_lifecycle_updates_paths_and_enemy_waypoints() {
    use super::{entities::barricade::Barricade, pathfinding::FlowCell};

    let portal = TilePosition { column: 0, row: 0 };
    let blocked = TilePosition { column: 1, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let map = Map::new(TerrainGrid::new(3, 2, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);
    let enemy = world
        .spawn_enemy(portal, Health::new(100), MovementSpeed::new(2.0).unwrap())
        .unwrap();

    // Start moving towards the tile that will become blocked.
    world.update(0.125);
    assert_eq!(
        world.entities().get(enemy).unwrap().position().as_vec2(),
        Vec2::new(0.75, 0.5)
    );
    let key = world.place_barricade(blocked).unwrap();
    assert_eq!(world.entities().get(key).unwrap().position(), blocked);
    assert_eq!(world.occupancy.get(blocked), Some(key.into()));
    assert!(!world.flow_field.is_reachable(blocked));
    assert_eq!(
        world.flow_field.get(portal),
        Some(FlowCell::Next(TilePosition { column: 0, row: 1 }))
    );

    // Return to the current tile center, then take the detour.
    world.update(0.25);
    assert_eq!(
        world.entities().get(enemy).unwrap().position().as_vec2(),
        Vec2::new(0.5, 0.75)
    );

    assert_eq!(world.remove_barricade(key).unwrap().position(), blocked);
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert!(world.remove_barricade(key).is_none());
    assert_eq!(world.occupancy.get(blocked), None);
    assert_eq!(world.flow_field.get(portal), Some(FlowCell::Next(blocked)));

    // Removing the obstacle must not interrupt a still-valid waypoint.
    world.update(0.125);
    assert_eq!(
        world.entities().get(enemy).unwrap().position().as_vec2(),
        Vec2::new(0.5, 1.0)
    );
    world.update(3.0);
    assert_eq!(
        world.entities().get(enemy).unwrap().position().as_vec2(),
        flag.center().as_vec2()
    );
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
