use super::terrain::Tile;
use super::*;
use macroquad::math::Vec2;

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
    let mut world = World::with_flag(
        TerrainGrid::new(4, 1, Tile::Grass),
        TilePosition { column: 3, row: 0 },
    )
    .unwrap();
    let speed = MovementSpeed::new(2.0).unwrap();
    let dead_key = world
        .spawn_enemy(TilePosition { column: 0, row: 0 }, Health::new(10), speed)
        .unwrap();
    let live_key = world
        .spawn_enemy(TilePosition { column: 1, row: 0 }, Health::new(100), speed)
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
    world.update(0.5);

    assert_eq!(world.entities().iter::<Enemy>().count(), 1);
    assert!(world.entities().get(dead_key).is_none());
    assert!(world.entities_mut().get_mut(dead_key).is_none());
    assert!(world.entities().get(live_key).unwrap().is_alive());
    assert_eq!(
        world.entities().get(live_key).unwrap().position().as_vec2(),
        Vec2::new(2.5, 0.5)
    );

    let new_key = world
        .spawn_enemy(TilePosition { column: 0, row: 0 }, Health::new(100), speed)
        .unwrap();

    assert_ne!(dead_key, new_key);
    assert_ne!(live_key, new_key);
    assert!(world.entities().get(dead_key).is_none());
    assert!(world.entities_mut().get_mut(dead_key).is_none());
    assert_eq!(world.entities().iter::<Enemy>().count(), 2);
    assert_eq!(
        world.entities().get(live_key).unwrap().position().as_vec2(),
        Vec2::new(2.5, 0.5)
    );
    assert_eq!(
        world.entities().get(new_key).unwrap().position().as_vec2(),
        Vec2::new(0.5, 0.5)
    );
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
    let flag = TilePosition { column: 2, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(3, 1, Tile::Grass), flag).unwrap();
    let first_pos = TilePosition { column: 0, row: 0 };
    let second_pos = TilePosition { column: 1, row: 0 };

    let first = world.create_tower(first_pos, TowerType::Archer).unwrap();
    let second = world.create_tower(second_pos, TowerType::Flame).unwrap();
    assert_ne!(first, second);
    let enemy = world
        .spawn_enemy(
            first_pos,
            Health::new(100),
            MovementSpeed::new(1.0).unwrap(),
        )
        .unwrap();

    let tower = world.entities().get(first).unwrap();
    assert_eq!(tower.position(), first_pos);
    assert!(tower.tower_type() == TowerType::Archer);
    assert_eq!(world.entities().iter::<Tower>().count(), 2);

    let removed = world.entities_mut().remove(first).unwrap();
    assert_eq!(removed.position(), first_pos);
    assert!(world.entities().get(first).is_none());
    assert!(world.entities_mut().get_mut(first).is_none());
    assert!(world.entities_mut().remove(first).is_none());

    let replacement = world.create_tower(first_pos, TowerType::Frost).unwrap();
    assert_ne!(first, replacement);
    assert!(world.entities().get(first).is_none());
    let remaining = world.entities().get(second).unwrap();
    assert_eq!(remaining.position(), second_pos);
    assert!(remaining.tower_type() == TowerType::Flame);
    assert!(world.entities().get(replacement).unwrap().tower_type() == TowerType::Frost);
    assert!(world.entities().get(enemy).is_some());
    assert_eq!(world.entities().iter::<Tower>().count(), 2);
    assert_eq!(world.entities().iter::<Enemy>().count(), 1);
}

#[test]
fn tower_creation_rejects_out_of_bounds_position() {
    let flag = TilePosition { column: 2, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(3, 1, Tile::Grass), flag).unwrap();
    let outside = TilePosition { column: 3, row: 0 };

    assert_eq!(
        world.create_tower(outside, TowerType::Archer),
        Err(SpawnError::OutOfBounds)
    );
    assert!(world.entities().iter::<Tower>().next().is_none());
}

#[test]
fn creates_all_tower_types() {
    let position = TilePosition { column: 0, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(1, 1, Tile::Grass), position).unwrap();
    for tower_type in [
        TowerType::Archer,
        TowerType::Flame,
        TowerType::Frost,
        TowerType::Wizard,
    ] {
        let key = world.create_tower(position, tower_type).unwrap();
        assert!(world.entities().get(key).unwrap().tower_type() == tower_type);
    }
}
