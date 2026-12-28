//! Owns the gameplay state and advances its simulation.

mod coordinates;
mod economy;
mod entities;
mod grid;
pub mod map;
mod occupancy;
mod pathfinding;
mod placement;
pub mod terrain;

pub use coordinates::{TilePosition, WorldPosition};
use economy::{GoldStash, STARTING_GOLD};
pub use entities::{
    barricade::Barricade,
    enemy::{Enemy, Health, MovementSpeed},
    id::{EnemyKey, TowerKey},
    store::EntityStore,
    tower::{Tower, TowerType},
};
use map::Map;
pub use placement::{BuildingKind, PlacementError};
use terrain::TerrainGrid;

use crate::world::{occupancy::OccupancyGrid, pathfinding::FlowField};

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
    flow_field: FlowField,
    occupancy: OccupancyGrid,
    gold_stash: GoldStash,
}

impl World {
    /// Creates a world from a validated map, with the flag as the enemies' destination.
    pub fn new(map: Map) -> Self {
        let flow_field = FlowField::compute_from_terrain(map.grid(), map.flag())
            .expect("Validated map must have a valid flow field towards the flag");
        let occupancy = OccupancyGrid::new(map.grid());
        Self {
            map,
            entities: EntityStore::default(),
            flow_field,
            occupancy,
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
        if !self.flow_field.is_reachable(position) {
            return Err(SpawnError::NoPathToDestination);
        }

        Ok(self
            .entities
            .insert(Enemy::new(position, health, base_speed)))
    }

    /// Returns terrain traversal cost, treating occupied tiles as blocked.
    fn movement_cost(&self, position: TilePosition) -> Option<u32> {
        let tile = self.map.grid().get(position)?;
        if self.occupancy.get(position).is_some() {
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
            self.movement_cost(position)
        })
    }

    /// Installs a new flow field and revalidates existing enemy waypoints.
    fn replace_flow_field(&mut self, new_flow_field: FlowField) {
        self.flow_field = new_flow_field;
        for (_, enemy) in self.entities.iter_mut::<Enemy>() {
            enemy.revalidate_waypoint(&self.flow_field);
        }
    }

    /// Advances movement and tower attacks by the given time in seconds and removes dead enemies.
    pub fn update(&mut self, tick_duration: f32) {
        for (_, enemy) in self.entities.iter_mut::<Enemy>() {
            enemy.follow_path(&self.flow_field, tick_duration, self.map.grid());
        }

        // Only after the movement, so that no target has already left the range.
        let (towers_mut, enemies) = self.entities.towers_mut_and_enemies_mut();
        for tower in towers_mut.values_mut() {
            tower.update_target(enemies);
            tower.try_attack(tick_duration, enemies);
        }

        // At the end, so that dead enemies are neither drawn nor targeted after the tick.
        self.entities.retain::<Enemy>(|_, enemy| enemy.is_alive());
    }
}

#[cfg(test)]
mod tests;
