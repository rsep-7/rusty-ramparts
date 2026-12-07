use super::terrain::Tile;
use super::*;
use macroquad::math::Vec2;

#[test]
fn enemy_stops_at_destination_without_overshooting() {
    let target = TilePosition { column: 2, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(3, 1, Tile::Grass), target).unwrap();
    world
        .spawn_enemy(
            TilePosition { column: 1, row: 0 },
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        )
        .unwrap();

    world.update(0.0);
    assert_eq!(world.enemies()[0].position().as_vec2(), Vec2::new(1.5, 0.5));

    world.update(0.125);
    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        Vec2::new(1.75, 0.5)
    );

    world.update(3.0);
    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        target.center().as_vec2()
    );

    world.update(1.0);
    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        target.center().as_vec2()
    );
}

#[test]
fn enemy_reaches_waypoint_center_before_turning() {
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Rock;
    let mut world = World::with_flag(grid, TilePosition { column: 2, row: 0 }).unwrap();
    world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        )
        .unwrap();

    // Already inside the next tile, but not yet at its center.
    world.update(0.375);
    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        Vec2::new(0.5, 1.25)
    );

    world.update(0.125);
    assert_eq!(world.enemies()[0].position().as_vec2(), Vec2::new(0.5, 1.5));

    // The enemy can now turn and follow the route around the rock.
    for expected in [
        Vec2::new(1.5, 1.5),
        Vec2::new(2.5, 1.5),
        Vec2::new(2.5, 0.5),
    ] {
        world.update(0.5);
        assert_eq!(world.enemies()[0].position().as_vec2(), expected);
    }
}

#[test]
fn spawn_enemy_places_enemy_at_tile_center() {
    let start = TilePosition { column: 0, row: 1 };
    let mut world = World::with_flag(
        TerrainGrid::new(3, 2, Tile::Grass),
        TilePosition { column: 2, row: 1 },
    )
    .unwrap();

    let count = world.enemies().len();
    assert_eq!(
        world.spawn_enemy(start, Health::new(100), MovementSpeed::new(2.0).unwrap()),
        Ok(())
    );
    assert_eq!(world.enemies().len(), count + 1);
    assert_eq!(
        world.enemies()[count].position().as_vec2(),
        Vec2::new(0.5, 1.5)
    );
}

#[test]
fn invalid_spawn_positions_leave_existing_enemies_unchanged() {
    let mut grid = TerrainGrid::new(4, 1, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Water;
    let mut world = World::with_flag(grid, TilePosition { column: 3, row: 0 }).unwrap();
    let speed = MovementSpeed::new(2.0).unwrap();
    world
        .spawn_enemy(TilePosition { column: 2, row: 0 }, Health::new(100), speed)
        .unwrap();

    let count = world.enemies().len();
    let original_position = world.enemies()[0].position().as_vec2();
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
        assert_eq!(world.enemies().len(), count);
        assert_eq!(world.enemies()[0].position().as_vec2(), original_position);
    }
}

#[test]
fn enemy_spawned_on_destination_stays_there() {
    let target = TilePosition { column: 1, row: 0 };
    let mut world = World::with_flag(TerrainGrid::new(2, 1, Tile::Grass), target).unwrap();
    world
        .spawn_enemy(target, Health::new(100), MovementSpeed::new(2.0).unwrap())
        .unwrap();

    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        target.center().as_vec2()
    );
    world.update(1.0);
    assert_eq!(
        world.enemies()[0].position().as_vec2(),
        target.center().as_vec2()
    );
}

#[test]
fn update_removes_only_dead_enemies() {
    let mut world = World::with_flag(
        TerrainGrid::new(4, 1, Tile::Grass),
        TilePosition { column: 3, row: 0 },
    )
    .unwrap();
    let speed = MovementSpeed::new(2.0).unwrap();
    world
        .spawn_enemy(TilePosition { column: 0, row: 0 }, Health::new(10), speed)
        .unwrap();
    world
        .spawn_enemy(TilePosition { column: 1, row: 0 }, Health::new(100), speed)
        .unwrap();

    world.enemies[0].take_damage(20);
    world.enemies[1].take_damage(20);
    world.update(0.5);

    assert_eq!(world.enemies().len(), 1);
    assert!(world.enemies()[0].is_alive());
    assert_eq!(world.enemies()[0].position().as_vec2(), Vec2::new(2.5, 0.5));
}
#[test]
fn enemy_uses_remaining_time_across_waypoints() {
    let mut grid = TerrainGrid::new(4, 2, Tile::Grass);
    grid[TilePosition { column: 1, row: 0 }] = Tile::Rock;
    let target = TilePosition { column: 3, row: 1 };
    let mut world = World::with_flag(grid.clone(), target).unwrap();
    let mut split_world = World::with_flag(grid, target).unwrap();

    for world in [&mut world, &mut split_world] {
        world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap();
    }

    world.update(1.25);
    for _ in 0..5 {
        split_world.update(0.25);
    }

    let expected = Vec2::new(2.0, 1.5);
    assert_eq!(world.enemies()[0].position().as_vec2(), expected);
    assert_eq!(split_world.enemies()[0].position().as_vec2(), expected);
}

#[test]
fn enemy_with_zero_speed_does_not_move() {
    let mut world = World::with_flag(
        TerrainGrid::new(2, 1, Tile::Grass),
        TilePosition { column: 1, row: 0 },
    )
    .unwrap();
    world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(100),
            MovementSpeed::new(0.0).unwrap(),
        )
        .unwrap();

    world.update(1.0);

    assert_eq!(world.enemies()[0].position().as_vec2(), Vec2::new(0.5, 0.5));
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
        world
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
                world.enemies()[0].position().as_vec2(),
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
    for world in [&mut world, &mut split_world] {
        world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap();
    }

    world.update(1.375);
    for _ in 0..11 {
        split_world.update(0.125);
    }

    let expected = Vec2::new(2.25, 0.5);
    assert_eq!(world.enemies()[0].position().as_vec2(), expected);
    assert_eq!(split_world.enemies()[0].position().as_vec2(), expected);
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
