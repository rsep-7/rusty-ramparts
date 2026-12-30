mod crowd_density;
mod flow_field;
mod obstacles;
mod steering;

use crate::world::{
    Enemy, EnemyKey, EntityStore, TilePosition,
    navigation::{
        crowd_density::CrowdDensity, obstacles::StaticObstacles, steering::PREDICTION_TIME,
    },
    physics::Physics,
    terrain::{MovementCosts, TerrainGrid},
};
#[cfg(test)]
pub(super) use flow_field::FlowCell;
pub(super) use flow_field::FlowField;
use glam::Vec2;
use rapier2d::geometry::SharedShape;
use rayon::prelude::*;
use slotmap::DenseSlotMap;

/// Time an enemy needs to accelerate from standstill to its maximum speed in seconds.
const ACCELERATION_TIME: f32 = 0.25;
/// Distance in tiles within which an enemy considers others.
const SEARCH_RADIUS: f32 = 3.0;

/// Manages the shared flow field and enemy movement.
pub struct Navigation {
    flow_field: FlowField,
    movement_costs: MovementCosts,
    obstacles: StaticObstacles,
    crowd_density: CrowdDensity,
    destination: TilePosition,
}

impl Navigation {
    /// Creates navigation for a shared destination, or returns `None` if it is invalid or blocked.
    pub fn new(destination: TilePosition, movement_costs: MovementCosts) -> Option<Self> {
        let flow_field = FlowField::compute(destination, &movement_costs)?;
        let obstacles = StaticObstacles::new(&movement_costs);
        let crowd_density = CrowdDensity::new(&movement_costs);
        Some(Self {
            flow_field,
            movement_costs,
            obstacles,
            crowd_density,
            destination,
        })
    }

    /// Returns whether the given tile can reach the destination.
    pub fn is_reachable(&self, position: TilePosition) -> bool {
        self.flow_field.is_reachable(position)
    }

    #[cfg(test)]
    pub(super) fn flow_cell(&self, position: TilePosition) -> Option<FlowCell> {
        self.flow_field.get(position)
    }

    /// Returns the walls as a shape for the physics collider.
    pub fn obstacle_shape(&self) -> &SharedShape {
        self.obstacles.shared_shape()
    }

    /// Replaces the movement costs and rebuilds the walls from them.
    /// The flow field stays unchanged and must be recomputed separately.
    pub fn set_movement_costs(&mut self, movement_costs: MovementCosts) {
        self.obstacles = StaticObstacles::new(&movement_costs);
        self.movement_costs = movement_costs;
    }

    /// Computes navigation for the current occupancy and an optional hypothetical obstacle.
    pub fn compute_flow_field(
        &self,
        additional_blocked_tile: Option<TilePosition>,
    ) -> Option<FlowField> {
        let mut movement_costs = self.movement_costs.clone();
        if let Some(tile) = additional_blocked_tile {
            movement_costs[tile] = None;
        }
        for position in self.movement_costs.positions() {
            if let Some(cost) = &mut movement_costs[position] {
                *cost += self.crowd_density.surcharge(position);
            }
        }
        FlowField::compute(self.destination, &movement_costs)
    }

    /// Replaces the flow field that enemies follow.
    pub fn set_flow_field(&mut self, flow_field: FlowField) {
        self.flow_field = flow_field;
    }

    /// Tracks how crowded each tile is and replaces the flow field after every new count.
    pub fn update_crowd_density(&mut self, entities: &EntityStore, tick_duration: f32) {
        if self.crowd_density.update(entities, tick_duration)
            && let Some(new_flow_field) = self.compute_flow_field(None)
        {
            self.set_flow_field(new_flow_field);
        }
    }

    /// Returns the next velocity of every enemy, in storage order.
    ///
    /// Enemies only read the state of the last tick, so they can be computed in parallel.
    pub fn compute_velocities(
        &self,
        enemy_map: &DenseSlotMap<EnemyKey, Enemy>,
        terrain_grid: &TerrainGrid,
        physics: &Physics,
        tick_duration: f32,
    ) -> Vec<Vec2> {
        let (keys, enemies) = enemy_map.as_slices();
        (keys, enemies)
            .into_par_iter()
            .map(|(key, enemy)| {
                self.compute_velocity((*key, enemy), terrain_grid, physics, tick_duration)
            })
            .collect()
    }

    /// Returns the next velocity of an enemy, limited by its maximum speed and acceleration.
    fn compute_velocity(
        &self,
        (key, enemy): (EnemyKey, &Enemy),
        terrain_grid: &TerrainGrid,
        physics: &Physics,
        tick_duration: f32,
    ) -> Vec2 {
        /// Distance in tiles by which neighbours are shifted sideways.
        const SIDE_OFFSET: f32 = 0.02;

        let max_speed = enemy
            .max_speed(terrain_grid)
            .expect("Enemy must be on walkable terrain");
        let max_acceleration = max_speed.as_f32() / ACCELERATION_TIME;
        let position = enemy.position().as_vec2();
        let preferred_direction = self.flow_field.direction_at(position);
        let preferred_position =
            position + preferred_direction * max_speed.as_f32() * PREDICTION_TIME;

        let neighbours = physics.neighbours(SEARCH_RADIUS, key);
        // Shift neighbours slightly sideways so an enemy directly ahead
        // does not leave the enemy stuck between passing left and right.
        let offset = enemy.velocity().perp().normalize_or_zero() * SIDE_OFFSET;
        let predicted_neighbours: Vec<Vec2> = neighbours
            .iter()
            .map(|neighbour_state| neighbour_state.position_after(PREDICTION_TIME) + offset)
            .collect();

        let preferred_acceleration = steering::acceleration(
            &enemy.kinematics(),
            preferred_position,
            &predicted_neighbours,
            &self.obstacles,
        );

        // Limit the speed first, then how much the velocity may change in one tick.
        let preferred_velocity = (enemy.velocity() + preferred_acceleration * tick_duration)
            .clamp_length_max(max_speed.as_f32());
        let velocity_change = (preferred_velocity - enemy.velocity())
            .clamp_length_max(max_acceleration * tick_duration);
        enemy.velocity() + velocity_change
    }
}
