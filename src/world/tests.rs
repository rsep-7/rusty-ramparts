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
    let flag = TilePosition { column: 2, row: 1 };
    let first_pos = TilePosition { column: 0, row: 0 };
    let second_pos = TilePosition { column: 1, row: 0 };
    let mut grid = TerrainGrid::new(3, 2, Tile::Grass);
    grid[first_pos] = Tile::Rock;
    grid[second_pos] = Tile::Rock;
    let mut world = World::with_flag(grid, flag).unwrap();
    world.gold_stash.add(100);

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
    world.gold_stash.add(100);
    for tower_type in [
        TowerType::Archer,
        TowerType::Flame,
        TowerType::Frost,
        TowerType::Wizard,
    ] {
        assert_eq!(
            world.validate_tile_and_affordability(position, BuildingKind::Tower(tower_type)),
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
    assert!(world.flow_field.is_reachable(portal));
    assert!(world.flow_field.is_reachable(blocked));
}

#[test]
fn barricade_cannot_trap_an_enemy() {
    use super::{entities::barricade::Barricade, placement::PlacementError};

    let portal = TilePosition { column: 0, row: 0 };
    let flag = TilePosition { column: 2, row: 0 };
    let exit = TilePosition { column: 1, row: 1 };
    let start = TilePosition { column: 1, row: 2 };
    let mut grid = TerrainGrid::new(3, 3, Tile::Rock);
    for position in [
        portal,
        TilePosition { column: 1, row: 0 },
        flag,
        exit,
        start,
    ] {
        grid[position] = Tile::Grass;
    }
    let mut world = World::new(Map::new(grid, portal, flag).unwrap());
    let enemy = world
        .spawn_enemy(start, Health::new(100), MovementSpeed::new(2.0).unwrap())
        .unwrap();

    // The portal remains connected even if the enemy's only exit is blocked.
    assert!(
        world
            .compute_flow_field(Some(exit))
            .unwrap()
            .is_reachable(portal)
    );
    for position in [exit, start] {
        assert_eq!(
            world.place_barricade(position),
            Err(PlacementError::PathBlocked)
        );
        assert_eq!(world.occupancy.get(position), None);
    }
    assert!(world.entities().iter::<Barricade>().next().is_none());
    assert!(world.flow_field.is_reachable(start));
    assert_eq!(
        world.entities().get(enemy).unwrap().position().as_vec2(),
        start.center().as_vec2()
    );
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

#[test]
fn towers_choose_targets_after_enemies_have_moved() {
    let tower_position = TilePosition { column: 0, row: 1 };
    let mut grid = TerrainGrid::new(10, 2, Tile::Grass);
    grid[tower_position] = Tile::Rock;
    let mut world = World::with_flag(grid, TilePosition { column: 9, row: 0 }).unwrap();
    world.gold_stash.add(100);
    let tower = world.place_tower(tower_position, TowerType::Frost).unwrap();
    let enemy = world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(1),
            MovementSpeed::new(5.0).unwrap(),
        )
        .unwrap();

    world.update(0.0);
    assert_eq!(world.entities().get(tower).unwrap().target(), Some(enemy));

    // The enemy leaves the range within a single tick.
    world.update(1.0);
    assert_eq!(world.entities().get(tower).unwrap().target(), None);
}

#[test]
fn update_removes_enemy_defeated_by_tower() {
    let tower_position = TilePosition { column: 0, row: 1 };
    let mut grid = TerrainGrid::new(5, 2, Tile::Grass);
    grid[tower_position] = Tile::Rock;
    let mut world = World::with_flag(grid, TilePosition { column: 4, row: 0 }).unwrap();
    world
        .place_tower(tower_position, TowerType::Archer)
        .unwrap();
    let key = world
        .spawn_enemy(
            TilePosition { column: 0, row: 0 },
            Health::new(TowerType::Archer.damage()),
            MovementSpeed::new(1.0).unwrap(),
        )
        .unwrap();

    world.update(0.01);
    assert!(world.entities().get(key).is_none());
}
