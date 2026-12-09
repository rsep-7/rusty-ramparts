//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod entities;
mod grid;
pub mod map;
mod pathfinding;
pub mod terrain;

pub use coordinates::{TilePosition, WorldPosition};
pub use entities::{
    enemy::{Enemy, Health, MovementSpeed},
    id::{EnemyKey, TowerKey},
    store::EntityStore,
    tower::{Tower, TowerType},
};
use map::Map;
use terrain::TerrainGrid;

/// Why an entity could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    OutOfBounds,
    UnwalkableTile,
    NoPathToDestination,
}

/// Owns the map, its navigation data and active entities.
pub struct World {
    map: Map,
    entities: EntityStore,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        Self {
            map,
            entities: EntityStore::default(),
        }
    }

    /// Returns the entity store.
    pub fn entities(&self) -> &EntityStore {
        &self.entities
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

    // Used by the upcoming wave/spawn logic.
    #[cfg_attr(not(test), expect(dead_code))]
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
        if !self.map.flow_field().is_reachable(position) {
            return Err(SpawnError::NoPathToDestination);
        }

        Ok(self
            .entities
            .insert(Enemy::new(position, health, base_speed)))
    }

    /// Creates a tower at an in-bounds tile without validating placement.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn create_tower(
        &mut self,
        position: TilePosition,
        tower_type: TowerType,
    ) -> Result<TowerKey, SpawnError> {
        if self.map.grid().get(position).is_none() {
            return Err(SpawnError::OutOfBounds);
        }

        Ok(self.entities.insert(Tower::new(position, tower_type)))
    }

    /// Removes dead enemies and advances movement by the given time in seconds.
    pub fn update(&mut self, tick_duration: f32) {
        self.entities.retain::<Enemy>(|_, enemy| enemy.is_alive());
        for (_, enemy) in self.entities.iter_mut::<Enemy>() {
            enemy.follow_path(self.map.flow_field(), tick_duration, self.map.grid());
        }
    }
}

#[cfg(test)]
mod tests;
