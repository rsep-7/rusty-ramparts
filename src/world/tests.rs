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

fn advance_ticks(world: &mut World, ticks: usize) {
    for _ in 0..ticks {
        world.update(MOVEMENT_TICK);
    }
}

#[test]
fn enemy_reaches_and_stops_at_destination_on_short_and_long_paths() {
    // The long route requires multiple steering waypoints.
    for (width, start_column, target_column, ticks) in [(3, 1, 2, 180), (20, 0, 19, 900)] {
        let start = tile_pos(start_column, 0);
        let target = tile_pos(target_column, 0);
        let mut world = World::with_flag(TerrainGrid::new(width, 1, Tile::Grass), target).unwrap();
        let key = spawn_test_enemy(&mut world, start, 2.0);
        let goal = target.center().as_vec2();
        let mut previous = start.center().as_vec2();

        world.update(0.0);
        assert_eq!(enemy_pos(&world, key), previous);

        for _ in 0..ticks {
            world.update(MOVEMENT_TICK);
            let position = enemy_pos(&world, key);
            assert!(
                position.x >= previous.x - 1e-5,
                "Enemy moved backwards on width {width}"
            );
            assert!(
                position.x <= goal.x + 1e-5,
                "Enemy overshot on width {width}"
            );
            assert!((position.y - 0.5).abs() <= 1e-5);
            assert!(
                position.distance(previous) <= 2.0 * MOVEMENT_TICK + 1e-5,
                "Enemy exceeded its maximum speed on width {width}"
            );
            previous = position;
        }
        assert!(
            previous.abs_diff_eq(goal, 1e-5),
            "Enemy failed to arrive on width {width}"
        );
        assert!(world.entities().get(key).unwrap().velocity().length() <= 1e-5);
    }
}

#[test]
fn enemy_reaches_destination_around_blocked_tile() {
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[tile_pos(1, 0)] = Tile::Rock;
    let target = tile_pos(2, 0);
    let mut world = World::with_flag(grid, target).unwrap();
    let key = spawn_test_enemy(&mut world, tile_pos(0, 0), 2.0);

    let mut reached_detour = false;
    for _ in 0..360 {
        world.update(MOVEMENT_TICK);
        let position = world.entities().get(key).unwrap().position();
        let tile = position.to_tile_position().expect("Enemy left the grid");
        assert!(
            world
                .terrain_grid()
                .get(tile)
                .is_some_and(|tile| tile.is_walkable()),
            "Enemy entered blocked terrain at {tile:?}"
        );
        reached_detour |= tile.row == 1;
    }
    assert!(reached_detour, "Enemy did not take the detour");
    assert!(enemy_pos(&world, key).abs_diff_eq(target.center().as_vec2(), 1e-5));
}

#[test]
fn spawn_enemy_assigns_unique_keys_and_places_enemies_at_tile_centers() {
    let start = TilePosition { column: 0, row: 1 };
    let mut world = World::with_flag(
        TerrainGrid::new(3, 2, Tile::Grass),
        TilePosition { column: 2, row: 1 },
    )
    .unwrap();

    let speed = MovementSpeed::new(2.0).unwrap();
    let key = world.spawn_enemy(start, Health::new(100), speed).unwrap();
    let other_start = TilePosition { column: 1, row: 1 };
    let other_key = world
        .spawn_enemy(other_start, Health::new(100), speed)
        .unwrap();

    assert_ne!(key, other_key);
    assert_eq!(world.entities().iter::<Enemy>().count(), 2);
    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(0.5, 1.5)
    );
    assert_eq!(
        world
            .entities()
            .get(other_key)
            .unwrap()
            .position()
            .as_vec2(),
        Vec2::new(1.5, 1.5)
    );
    assert!(world.entities().iter::<Enemy>().any(|(id, _)| id == key));
    assert!(
        world
            .entities()
            .iter::<Enemy>()
            .any(|(id, _)| id == other_key)
    );
}

#[test]
fn invalid_spawn_positions_leave_existing_enemies_unchanged() {
    let mut grid = TerrainGrid::new(4, 1, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Water;
    let mut world = World::with_flag(grid, TilePosition { column: 3, row: 0 }).unwrap();
    let speed = MovementSpeed::new(2.0).unwrap();
    let key = world
        .spawn_enemy(TilePosition { column: 2, row: 0 }, Health::new(100), speed)
        .unwrap();

    let count = world.entities().iter::<Enemy>().count();
    let original_position = world.entities().get(key).unwrap().position().as_vec2();
    for (position, expected_error) in [
        (TilePosition { column: 4, row: 0 }, SpawnError::OutOfBounds),
        (TilePosition { column: 0, row: 1 }, SpawnError::OutOfBounds),
        (
            TilePosition { column: 1, row: 0 },
            SpawnError::UnwalkableTile,
        ),
        (
            TilePosition { column: 0, row: 0 },
            SpawnError::NoPathToDestination,
        ),
    ] {
        assert_eq!(
            world.spawn_enemy(position, Health::new(100), speed),
            Err(expected_error)
        );
        assert_eq!(world.entities().iter::<Enemy>().count(), count);
        assert_eq!(
            world.entities().get(key).unwrap().position().as_vec2(),
            original_position
        );
    }
}

#[test]
fn enemy_spawned_on_destination_stays_there() {
    let target = TilePosition { column: 1, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(2, 1, Tile::Grass), target).unwrap();
    let key = world
        .spawn_enemy(target, Health::new(100), MovementSpeed::new(2.0).unwrap())
        .unwrap();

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
fn update_removes_only_dead_enemies_and_invalidates_their_keys() {
    let mut world = World::with_flag(TerrainGrid::new(4, 1, Tile::Grass), tile_pos(3, 0)).unwrap();
    let speed = MovementSpeed::new(2.0).unwrap();
    let dead_key = world
        .spawn_enemy(tile_pos(0, 0), Health::new(10), speed)
        .unwrap();
    let live_key = world
        .spawn_enemy(tile_pos(1, 0), Health::new(100), speed)
        .unwrap();

    world
        .entities_mut()
        .get_mut(dead_key)
        .unwrap()
        .take_damage(20);
    world
        .entities_mut()
        .get_mut(live_key)
        .unwrap()
        .take_damage(20);
    world.update(MOVEMENT_TICK);

    assert_eq!(world.entities().iter::<Enemy>().count(), 1);
    assert!(world.entities().get(dead_key).is_none());
    assert!(world.entities_mut().get_mut(dead_key).is_none());
    assert!(world.entities().get(live_key).unwrap().is_alive());
    let live_position = enemy_pos(&world, live_key);
    assert!(live_position.abs_diff_eq(Vec2::new(1.5 + 2.0 * MOVEMENT_TICK, 0.5), 1e-5));

    let new_key = world
        .spawn_enemy(tile_pos(0, 0), Health::new(100), speed)
        .unwrap();

    assert_ne!(dead_key, new_key);
    assert_ne!(live_key, new_key);
    assert!(world.entities().get(dead_key).is_none());
    assert!(world.entities_mut().get_mut(dead_key).is_none());
    assert_eq!(world.entities().iter::<Enemy>().count(), 2);
    assert_eq!(enemy_pos(&world, live_key), live_position);
    assert_eq!(enemy_pos(&world, new_key), Vec2::new(0.5, 0.5));
}

#[test]
fn enemy_with_zero_speed_does_not_move() {
    let mut world = World::with_flag(
        TerrainGrid::new(2, 1, Tile::Grass),
        TilePosition { column: 1, row: 0 },
    )
    .unwrap();
    let key = world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(100),
            MovementSpeed::new(0.0).unwrap(),
        )
        .unwrap();

    world.update(1.0);

    assert_eq!(
        world.entities().get(key).unwrap().position().as_vec2(),
        Vec2::new(0.5, 0.5)
    );
}

#[test]
fn enemy_respects_current_terrain_speed_in_all_directions() {
    let swamp = tile_pos(1, 1);
    let mut grid = TerrainGrid::new(3, 3, Tile::Rock);
    grid[swamp] = Tile::Swamp;

    for (start, target) in [
        (tile_pos(0, 1), tile_pos(2, 1)),
        (tile_pos(2, 1), tile_pos(0, 1)),
        (tile_pos(1, 0), tile_pos(1, 2)),
        (tile_pos(1, 2), tile_pos(1, 0)),
    ] {
        let mut corridor = grid.clone();
        corridor[start] = Tile::Grass;
        corridor[target] = Tile::Grass;
        let mut world = World::with_flag(corridor, target).unwrap();
        let key = spawn_test_enemy(&mut world, start, 2.0);
        let goal = target.center().as_vec2();
        let mut saw_swamp = false;
        let mut saw_grass_after_swamp = false;
        let mut saw_full_swamp_speed = false;
        let mut saw_faster_on_grass = false;

        for _ in 0..240 {
            let previous = world.entities().get(key).unwrap().position();
            let tile = previous.to_tile_position().unwrap();
            let max_speed = match *world.terrain_grid().get(tile).unwrap() {
                Tile::Grass => {
                    saw_grass_after_swamp |= saw_swamp && previous.as_vec2().distance(goal) > 0.1;
                    2.0
                }
                Tile::Swamp => {
                    saw_swamp = true;
                    1.0
                }
                other => panic!("Enemy entered blocked terrain: {other:?}"),
            };
            let remaining = goal - previous.as_vec2();
            world.update(MOVEMENT_TICK);
            let enemy = world.entities().get(key).unwrap();
            let actual = enemy.position().as_vec2() - previous.as_vec2();
            assert!(
                actual.length() <= remaining.length().min(max_speed * MOVEMENT_TICK) + 1e-5,
                "Enemy exceeded its movement limit on {tile:?} from {start:?} to {target:?}"
            );
            assert!(
                actual.abs_diff_eq(remaining.normalize_or_zero() * actual.length(), 1e-5),
                "Enemy moved in the wrong direction from {start:?} to {target:?}"
            );
            saw_full_swamp_speed |=
                max_speed == 1.0 && (enemy.velocity().length() - 1.0).abs() <= 1e-5;
            saw_faster_on_grass |= max_speed == 2.0 && enemy.velocity().length() > 1.0;
        }
        assert!(saw_swamp && saw_grass_after_swamp);
        assert!(saw_full_swamp_speed && saw_faster_on_grass);
        assert!(enemy_pos(&world, key).abs_diff_eq(goal, 1e-5));
    }
}

#[test]
fn enemy_travel_time_reflects_terrain_speed() {
    let grass = TerrainGrid::new(7, 1, Tile::Grass);
    let mut swamp = grass.clone();
    swamp[tile_pos(3, 0)] = Tile::Swamp;
    let start = tile_pos(0, 0);
    let target = tile_pos(6, 0);

    for (start, target) in [(start, target), (target, start)] {
        let arrival_tick = |grid| {
            let mut world = World::with_flag(grid, target).unwrap();
            let key = spawn_test_enemy(&mut world, start, 2.0);

            (1..=360)
                .find(|_| {
                    world.update(MOVEMENT_TICK);
                    enemy_pos(&world, key).abs_diff_eq(target.center().as_vec2(), 1e-5)
                })
                .expect("Enemy did not reach destination")
        };

        // Compare identical routes so that both enemies avoid the same boundaries.
        let grass_ticks = arrival_tick(grass.clone());
        let swamp_ticks = arrival_tick(swamp.clone());
        assert!(
            swamp_ticks > grass_ticks,
            "Swamp did not slow the enemy from {start:?} to {target:?}"
        );
    }
}

#[test]
fn keeps_portal_and_flag_from_map() {
    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 1 };
    let map = Map::new(TerrainGrid::new(3, 2, Tile::Grass), portal, flag).unwrap();
    let world = World::new(map);

    assert_eq!(world.portal(), portal);
    assert_eq!(world.flag(), flag);
}

#[test]
fn tower_lifecycle_preserves_other_keys_and_invalidates_removed_keys() {
    let flag = TilePosition { column: 2, row: 1 };
    let first_pos = TilePosition { column: 0, row: 0 };
    let second_pos = TilePosition { column: 1, row: 0 };
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[first_pos] = Tile::Rock;
    grid[second_pos] = Tile::Rock;
    let mut world = World::with_flag(grid, flag).unwrap();

    let first = world.place_tower(first_pos, TowerType::Archer).unwrap();
    let second = world.place_tower(second_pos, TowerType::Flame).unwrap();
    assert_ne!(first, second);
    let enemy = world
        .spawn_enemy(
            TilePosition { column: 0, row: 1 },
            Health::new(100),
            MovementSpeed::new(1.0).unwrap(),
        )
        .unwrap();

    let tower = world.entities().get(first).unwrap();
    assert_eq!(tower.position(), first_pos);
    assert!(tower.tower_type() == TowerType::Archer);
    assert_eq!(world.entities().iter::<Tower>().count(), 2);
    assert_eq!(world.occupancy.get(first_pos), Some(first.into()));
    assert_eq!(world.occupancy.get(second_pos), Some(second.into()));

    assert_eq!(
        world.place_tower(first_pos, TowerType::Wizard),
        Err(super::placement::PlacementError::AlreadyOccupied)
    );
    assert_eq!(world.entities().iter::<Tower>().count(), 2);
    assert_eq!(world.occupancy.get(first_pos), Some(first.into()));

    let removed = world.remove_tower(first).unwrap();
    assert_eq!(removed.position(), first_pos);
    assert!(world.entities().get(first).is_none());
    assert!(world.entities_mut().get_mut(first).is_none());
    assert!(world.remove_tower(first).is_none());
    assert_eq!(world.occupancy.get(first_pos), None);

    let replacement = world.place_tower(first_pos, TowerType::Frost).unwrap();
    assert_ne!(first, replacement);
    assert!(world.entities().get(first).is_none());
    let remaining = world.entities().get(second).unwrap();
    assert_eq!(remaining.position(), second_pos);
    assert!(remaining.tower_type() == TowerType::Flame);
    assert!(world.entities().get(replacement).unwrap().tower_type() == TowerType::Frost);
    assert_eq!(world.occupancy.get(first_pos), Some(replacement.into()));
    assert_eq!(world.occupancy.get(second_pos), Some(second.into()));
    assert!(world.entities().get(enemy).is_some());
    assert_eq!(world.entities().iter::<Tower>().count(), 2);
    assert_eq!(world.entities().iter::<Enemy>().count(), 1);
}

#[test]
fn tower_placement_rejects_invalid_positions_without_changing_world() {
    use super::placement::PlacementError;

    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let grass = TilePosition { column: 1, row: 0 };
    let outside = TilePosition { column: 3, row: 0 };
    let map = Map::new(TerrainGrid::new(3, 1, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);

    for (position, error) in [
        (outside, PlacementError::OutOfBounds),
        (portal, PlacementError::ReservedTile),
        (flag, PlacementError::ReservedTile),
        (grass, PlacementError::InvalidTerrain),
    ] {
        assert_eq!(world.place_tower(position, TowerType::Archer), Err(error));
        assert_eq!(world.occupancy.get(position), None);
        assert!(world.entities().iter::<Tower>().next().is_none());
    }
}

#[test]
fn creates_all_tower_types() {
    use super::placement::BuildingKind;

    let position = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 1, row: 0 };
    let mut grid = TerrainGrid::new(2, 1, Tile::Grass);
    grid[position] = Tile::Rock;
    let mut world = World::with_flag(grid, flag).unwrap();
    for tower_type in [
        TowerType::Archer,
        TowerType::Flame,
        TowerType::Frost,
        TowerType::Wizard,
    ] {
        assert_eq!(
            world.validate_placement(position, BuildingKind::Tower),
            Ok(())
        );
        assert_eq!(world.occupancy.get(position), None);
        assert!(world.entities().iter::<Tower>().next().is_none());
        let key = world.place_tower(position, tower_type).unwrap();
        assert!(world.entities().get(key).unwrap().tower_type() == tower_type);
        world.remove_tower(key).unwrap();
    }
}

#[test]
fn barricade_lifecycle_updates_paths_and_enemy_waypoints() {
    use super::{entities::barricade::Barricade, navigation::FlowCell};

    let portal = tile_pos(0, 0);
    let blocked = tile_pos(1, 0);
    let flag = tile_pos(2, 0);
    let map = Map::new(TerrainGrid::new(3, 2, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);
    let enemy = spawn_test_enemy(&mut world, portal, 2.0);

    // Start moving towards the tile that will become blocked.
    advance_ticks(&mut world, 6);
    let before_placement = enemy_pos(&world, enemy);
    assert!(before_placement.abs_diff_eq(Vec2::new(0.7, 0.5), 1e-5));
    let key = world.place_barricade(blocked).unwrap();
    assert_eq!(world.entities().get(key).unwrap().position(), blocked);
    assert_eq!(world.occupancy.get(blocked), Some(key.into()));
    assert!(!world.navigation.is_reachable(blocked));
    assert_eq!(
        world.navigation.flow_cell(portal),
        Some(FlowCell::Next(tile_pos(0, 1)))
    );

    // Follow the detour without entering the blocked tile.
    for _ in 0..15 {
        world.update(MOVEMENT_TICK);
        let tile = world
            .entities()
            .get(enemy)
            .unwrap()
            .position()
            .to_tile_position()
            .unwrap();
        assert_ne!(tile, blocked);
        assert!(
            world
                .terrain_grid()
                .get(tile)
                .is_some_and(|tile| tile.is_walkable())
        );
    }
    let detour_position = enemy_pos(&world, enemy);
    assert!(detour_position.y > before_placement.y);

    assert_eq!(world.remove_barricade(key).unwrap().position(), blocked);
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert!(world.remove_barricade(key).is_none());
    assert_eq!(world.occupancy.get(blocked), None);
    assert_eq!(
        world.navigation.flow_cell(portal),
        Some(FlowCell::Next(blocked))
    );

    // The enemy can turn smoothly rather than instantly pointing at the flag.
    // The newly opened tile should be used instead of completing the old detour.
    let mut used_shortcut = false;
    for _ in 0..180 {
        world.update(MOVEMENT_TICK);
        let position = world.entities().get(enemy).unwrap().position();
        let tile = position.to_tile_position().expect("Enemy left the grid");
        assert!(
            world
                .terrain_grid()
                .get(tile)
                .is_some_and(|tile| tile.is_walkable())
        );
        used_shortcut |= tile == blocked;
    }
    assert!(used_shortcut, "Enemy did not use the reopened tile");
    assert!(enemy_pos(&world, enemy).abs_diff_eq(flag.center().as_vec2(), 1e-5));
}

#[test]
fn barricade_placement_rejects_invalid_positions() {
    use super::{entities::barricade::Barricade, placement::PlacementError};

    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let rock = TilePosition { column: 0, row: 1 };
    let grass = TilePosition { column: 1, row: 1 };
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[rock] = Tile::Rock;
    let mut world = World::new(Map::new(grid, portal, flag).unwrap());
    let key = world.place_barricade(grass).unwrap();

    for (position, error) in [
        (
            TilePosition { column: 3, row: 0 },
            PlacementError::OutOfBounds,
        ),
        (portal, PlacementError::ReservedTile),
        (flag, PlacementError::ReservedTile),
        (rock, PlacementError::InvalidTerrain),
        (grass, PlacementError::AlreadyOccupied),
    ] {
        assert_eq!(world.place_barricade(position), Err(error));
    }
    assert_eq!(world.entities().iter::<Barricade>().count(), 1);
    assert_eq!(world.occupancy.get(grass), Some(key.into()));
}

#[test]
fn barricade_cannot_block_portal_path() {
    use super::{entities::barricade::Barricade, placement::PlacementError};

    let portal = TilePosition { column: 0, row: 0 };
    let blocked = TilePosition { column: 1, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let map = Map::new(TerrainGrid::new(3, 1, Tile::Grass), portal, flag).unwrap();
    let mut world = World::new(map);

    assert_eq!(
        world.place_barricade(blocked),
        Err(PlacementError::PathBlocked)
    );
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert_eq!(world.occupancy.get(blocked), None);
    assert!(world.navigation.is_reachable(portal));
    assert!(world.navigation.is_reachable(blocked));
}

#[test]
fn barricade_cannot_trap_an_enemy() {
    use super::{entities::barricade::Barricade, placement::PlacementError};

    let portal = tile_pos(0, 0);
    let flag = tile_pos(2, 0);
    let exit = tile_pos(1, 1);
    let start = tile_pos(1, 2);
    let mut grid = TerrainGrid::new(3, 3, Tile::Rock);
    for position in [portal, tile_pos(1, 0), flag, exit, start] {
        grid[position] = Tile::Grass;
    }
    let mut world = World::new(Map::new(grid, portal, flag).unwrap());
    let enemy = spawn_test_enemy(&mut world, start, 2.0);

    // The portal remains connected even if the enemy's only exit is blocked.
    assert!(
        world
            .compute_flow_field(Some(exit))
            .unwrap()
            .is_reachable(portal)
    );
    for (position, expected_error) in [
        (exit, PlacementError::PathBlocked),
        (start, PlacementError::EnemyOverlap),
    ] {
        assert_eq!(world.place_barricade(position), Err(expected_error));
        assert_eq!(world.occupancy.get(position), None);
    }
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert!(world.navigation.is_reachable(start));
    assert_eq!(enemy_pos(&world, enemy), start.center().as_vec2());
}

#[test]
fn barricade_cannot_overlap_enemy_radius() {
    use super::entities::barricade::Barricade;

    const RADIUS: f32 = 0.25;
    let portal = tile_pos(1, 1);
    let barricade = tile_pos(2, 1);
    let flag = tile_pos(5, 1);
    let mut world =
        World::new(Map::new(TerrainGrid::new(6, 3, Tile::Grass), portal, flag).unwrap());
    let key = spawn_test_enemy(&mut world, portal, 2.0);

    advance_ticks(&mut world, 10);
    let position = world.entities().get(key).unwrap().position();
    assert_eq!(position.to_tile_position(), Some(portal));
    let distance = 2.0 - position.as_vec2().x;
    assert!(
        distance > 0.0 && distance < RADIUS,
        "Enemy must overlap the prospective barricade only with its radius"
    );
    assert!(
        world.place_barricade(barricade).is_err(),
        "Placement accepted a barricade overlapping the enemy at {:?}",
        position.as_vec2()
    );
    assert_eq!(world.occupancy.get(barricade), None);
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert!(world.navigation.is_reachable(barricade));
    assert_eq!(enemy_pos(&world, key), position.as_vec2());
}
