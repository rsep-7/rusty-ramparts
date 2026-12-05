//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod enemy;
mod grid;
pub mod map;
mod pathfinding;
pub mod terrain;

pub use coordinates::TilePosition;
pub use enemy::{Enemy, Health, MovementSpeed};
use map::Map;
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
    enemies: Vec<Enemy>,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        Self {
            map,
            enemies: Vec::new(),
        }
    }

    /// Creates a world with the portal on the flag, for tests that spawn enemies directly.
    #[cfg(test)]
    pub fn with_flag(terrain_grid: TerrainGrid, flag: TilePosition) -> Option<Self> {
        Map::new(terrain_grid, flag, flag).ok().map(Self::new)
    }

    // Used by grid rendering (#21).
    #[cfg_attr(not(test), expect(dead_code))]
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

    /// Spawns an enemy at the center of a reachable, walkable tile.
    // Used by the upcoming wave/spawn logic.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn spawn_enemy(
        &mut self,
        position: TilePosition,
        health: Health,
        base_speed: MovementSpeed,
    ) -> Result<(), SpawnError> {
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

        self.enemies.push(Enemy::new(position, health, base_speed));
        Ok(())
    }

    // Used by enemy rendering.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    /// Removes dead enemies and advances movement by the given time in seconds.
    pub fn update(&mut self, tick_duration: f32) {
        self.enemies.retain(Enemy::is_alive);
        for enemy in &mut self.enemies {
            enemy.follow_path(self.map.flow_field(), tick_duration, self.map.grid());
        }
    }
}

#[cfg(test)]
mod tests;
