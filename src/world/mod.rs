//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod economy;
mod entities;
mod grid;
pub mod map;
mod navigation;
mod occupancy;
mod physics;
mod placement;
pub mod terrain;

use crate::world::{
    entities::Entity, navigation::Navigation, occupancy::OccupancyGrid, physics::Physics,
    terrain::MovementCosts,
};
pub use coordinates::{TilePosition, WorldPosition};
use economy::{GoldStash, STARTING_GOLD};
pub use entities::{
    EnemyKey, EntityStore, TowerKey,
    barricade::Barricade,
    enemy::{Enemy, Health, MovementSpeed},
    tower::{Tower, TowerType},
};
use map::Map;
pub use placement::{BuildingKind, PlacementError};
use terrain::TerrainGrid;

/// Why an entity could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    OutOfBounds,
    UnwalkableTile,
    NoPathToDestination,
}

/// Owns the map, its navigation and occupancy data, active entities and the player's gold.
pub struct World {
    map: Map,
    entities: EntityStore,
    navigation: Navigation,
    occupancy: OccupancyGrid,
    physics: Physics,
    gold_stash: GoldStash,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        let entities = EntityStore::default();
        let occupancy = OccupancyGrid::new(map.grid());
        let movement_costs = Self::compute_movement_costs(&map, &occupancy);
        let navigation = Navigation::new(map.flag(), movement_costs)
            .expect("Validated map must have valid navigation towards the flag");
        let physics = Physics::new(navigation.obstacle_shape().clone());

        Self {
            map,
            entities,
            navigation,
            occupancy,
            physics,
            gold_stash: GoldStash::new(STARTING_GOLD),
        }
    }

    /// Returns the entity store.
    pub fn entities(&self) -> &EntityStore {
        &self.entities
    }

    /// Returns the gold stash.
    pub fn gold_stash(&self) -> &GoldStash {
        &self.gold_stash
    }

    #[cfg(test)]
    fn entities_mut(&mut self) -> &mut EntityStore {
        &mut self.entities
    }

    /// Creates a world with the portal on the flag, for tests that spawn enemies directly.
    #[cfg(test)]
    pub fn with_flag(terrain_grid: TerrainGrid, flag: TilePosition) -> Option<Self> {
        Map::new(terrain_grid, flag, flag).ok().map(Self::new)
    }

    /// Returns the terrain grid of the map.
    pub fn terrain_grid(&self) -> &TerrainGrid {
        self.map.grid()
    }

    /// Returns the tile position of the portal.
    pub fn portal(&self) -> TilePosition {
        self.map.portal()
    }

    // Used by flag rendering.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn flag(&self) -> TilePosition {
        self.map.flag()
    }

    /// Spawns an enemy at the center of a reachable, walkable tile and returns its key.
    // Used by the upcoming wave/spawn logic.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn spawn_enemy(
        &mut self,
        position: TilePosition,
        health: Health,
        base_speed: MovementSpeed,
    ) -> Result<EnemyKey, SpawnError> {
        let tile = self
            .map
            .grid()
            .get(position)
            .ok_or(SpawnError::OutOfBounds)?;
        if !tile.is_walkable() {
            return Err(SpawnError::UnwalkableTile);
        }
        if !self.navigation.is_reachable(position) {
            return Err(SpawnError::NoPathToDestination);
        }

        let enemy = Enemy::new(position, health, base_speed);
        let key = self.entities.insert(enemy);
        self.physics
            .insert_enemy(key, self.entities.get(key).unwrap());
        Ok(key)
    }

    /// Returns the terrain costs of the map with all occupied tiles blocked.
    fn compute_movement_costs(map: &Map, occupancy: &OccupancyGrid) -> MovementCosts {
        let mut cost_grid = map.grid().movement_costs();
        for position in map.grid().positions() {
            if occupancy.get(position).is_some() {
                cost_grid[position] = None;
            }
        }
        cost_grid
    }

    /// Updates movement costs, obstacle geometry and the physics collider to the current occupancy.
    fn rebuild_obstacles(&mut self) {
        self.navigation
            .set_movement_costs(Self::compute_movement_costs(&self.map, &self.occupancy));
        self.physics
            .set_obstacle_collider(self.navigation.obstacle_shape().clone());
    }

    /// Removes dead enemies and advances movement by the given time in seconds.
    pub fn update(&mut self, tick_duration: f32) {
        assert!(
            tick_duration.is_finite() && tick_duration >= 0.0,
            "Tick duration must be finite and non-negative, got {tick_duration}"
        );

        if tick_duration == 0.0 {
            return;
        }

        self.entities.retain::<Enemy>(|key, enemy| {
            if !enemy.is_alive() {
                self.physics.remove_enemy(key);
                return false;
            }
            true
        });

        self.navigation
            .update_crowd_density(&self.entities, tick_duration);

        // All enemies decide based on the same state before any of them moves.
        let velocities = self.navigation.compute_velocities(
            Enemy::storage(&self.entities),
            self.map.grid(),
            &self.physics,
            tick_duration,
        );

        Enemy::storage(&self.entities)
            .keys_as_slice()
            .iter()
            .zip(velocities)
            .for_each(|(key, velocity)| {
                self.physics.set_velocity(*key, velocity);
            });

        self.physics.step(tick_duration);

        self.entities.iter_mut::<Enemy>().for_each(|(key, enemy)| {
            enemy.set_kinematics(self.physics.enemy_kinematics(key));
        });
    }
}

#[cfg(test)]
mod tests;
