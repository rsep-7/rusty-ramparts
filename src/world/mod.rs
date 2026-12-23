//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod entities;
mod grid;
pub mod map;
mod navigation;
mod occupancy;
mod placement;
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

use crate::world::{
    entities::entity::Entity,
    navigation::{FlowField, Navigation},
    occupancy::OccupancyGrid,
};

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
    navigation: Navigation,
    occupancy: OccupancyGrid,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        let occupancy = OccupancyGrid::new(map.grid());
        let movement_cost = |position| Self::movement_cost(&map, &occupancy, position);
        let navigation = Navigation::new(map.grid(), map.flag(), movement_cost)
            .expect("Validated map must have valid navigation towards the flag");

        Self {
            map,
            entities: EntityStore::default(),
            navigation,
            occupancy,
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
        if !self.navigation.is_reachable(position) {
            return Err(SpawnError::NoPathToDestination);
        }

        Ok(self
            .entities
            .insert(Enemy::new(position, health, base_speed)))
    }

    /// Returns terrain traversal cost, treating occupied tiles as blocked.
    fn movement_cost(map: &Map, occupancy: &OccupancyGrid, position: TilePosition) -> Option<u32> {
        let tile = map.grid().get(position)?;
        if occupancy.get(position).is_some() {
            return None;
        }
        tile.movement_cost()
    }

    /// Computes navigation for the current occupancy and an optional hypothetical obstacle.
    fn compute_flow_field(
        &self,
        additional_blocked_tile: Option<TilePosition>,
    ) -> Option<FlowField> {
        FlowField::compute(self.map.grid(), self.map.flag(), |position| {
            if Some(position) == additional_blocked_tile {
                return None;
            }
            Self::movement_cost(&self.map, &self.occupancy, position)
        })
    }

    /// Installs a new flow field for the current occupancy.
    fn rebuild_navigation(&mut self, new_flow_field: FlowField) {
        self.navigation.rebuild(new_flow_field);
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

        self.entities.retain::<Enemy>(|_, enemy| enemy.is_alive());

        self.navigation.update_movement(
            Enemy::storage_mut(&mut self.entities).values_as_mut_slice(),
            self.map.grid(),
            |position| Self::movement_cost(&self.map, &self.occupancy, position),
            tick_duration,
        );
    }
}

#[cfg(test)]
mod tests;
