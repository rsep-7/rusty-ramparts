//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod enemy;
mod entity;
mod grid;
pub mod map;
mod pathfinding;
pub mod terrain;

pub use coordinates::{TilePosition, WorldPosition};
pub use enemy::{Enemy, Health, MovementSpeed};
pub use entity::EnemyKey;
use map::Map;
use slotmap::DenseSlotMap;
use terrain::TerrainGrid;

/// Why an enemy could not be spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    OutOfBounds,
    UnwalkableTile,
    NoPathToDestination,
}

/// Owns the map, its navigation data and active enemies.
pub struct World {
    map: Map,
    enemies: DenseSlotMap<EnemyKey, Enemy>,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        Self {
            map,
            enemies: DenseSlotMap::with_key(),
        }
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
            .enemies
            .insert(Enemy::new(position, health, base_speed)))
    }

    /// Iterates over active enemies and their keys, in unspecified order.
    pub fn enemies(&self) -> impl ExactSizeIterator<Item = (EnemyKey, &Enemy)> {
        self.enemies.iter()
    }

    /// Returns the enemy for a key from this world, or `None` if it is no longer valid.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn enemy(&self, key: EnemyKey) -> Option<&Enemy> {
        self.enemies.get(key)
    }

    /// Returns a mutable reference to the enemy, or `None` if the key is no longer valid.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn enemy_mut(&mut self, key: EnemyKey) -> Option<&mut Enemy> {
        self.enemies.get_mut(key)
    }

    /// Removes dead enemies and advances movement by the given time in seconds.
    pub fn update(&mut self, tick_duration: f32) {
        self.enemies.retain(|_, enemy| enemy.is_alive());
        for enemy in self.enemies.values_mut() {
            enemy.follow_path(self.map.flow_field(), tick_duration, self.map.grid());
        }
    }
}

#[cfg(test)]
mod tests;
