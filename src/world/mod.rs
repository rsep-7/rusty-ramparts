//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod enemy;
mod grid;
mod pathfinding;
pub mod terrain;

pub use coordinates::TilePosition;
pub use enemy::{Enemy, Health, MovementSpeed};
use pathfinding::FlowField;
use terrain::TerrainGrid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    OutOfBounds,
    UnwalkableTile,
    NoPathToDestination,
}

pub struct World {
    terrain_grid: TerrainGrid,
    flow_field: FlowField,
    enemies: Vec<Enemy>,
}

impl World {
    pub fn new(terrain_grid: TerrainGrid, destination: TilePosition) -> Option<Self> {
        let flow_field = FlowField::compute(&terrain_grid, destination)?;
        Some(Self {
            terrain_grid,
            flow_field,
            enemies: Vec::new(),
        })
    }

    // Used by grid rendering (#21).
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn terrain_grid(&self) -> &TerrainGrid {
        &self.terrain_grid
    }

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
