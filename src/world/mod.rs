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
use pathfinding::FlowField;
use terrain::TerrainGrid;

/// Why an enemy could not be spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    OutOfBounds,
    UnwalkableTile,
    NoPathToDestination,
}

/// Owns the terrain, navigation data and active enemies.
pub struct World {
    terrain_grid: TerrainGrid,
    flow_field: FlowField,
    enemies: Vec<Enemy>,
}

impl World {
    /// Creates a world, or returns `None` if pathfinding cannot be initialized.
    pub fn new(terrain_grid: TerrainGrid, destination: TilePosition) -> Option<Self> {
        let flow_field = FlowField::compute(&terrain_grid, destination)?;
        Some(Self {
            terrain_grid,
            flow_field,
            enemies: Vec::new(),
        })
    }

    /// Creates a world from a loaded map, with the flag as the enemies' destination.
    pub fn from_map(map: Map) -> Self {
        let flag = map.flag();
        Self::new(map.into_grid(), flag).expect("validated maps have a reachable flag")
    }

    // Used by grid rendering (#21).
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn terrain_grid(&self) -> &TerrainGrid {
        &self.terrain_grid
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
            .terrain_grid
            .get(position)
            .ok_or(SpawnError::OutOfBounds)?;
        if !tile.is_walkable() {
            return Err(SpawnError::UnwalkableTile);
        }
        if !self.flow_field.is_reachable(position) {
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
            enemy.follow_path(&self.flow_field, tick_duration, &self.terrain_grid);
        }
    }
}

#[cfg(test)]
mod tests;
