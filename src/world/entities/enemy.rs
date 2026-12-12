use slotmap::DenseSlotMap;

use crate::world::{
    TilePosition,
    coordinates::WorldPosition,
    entities::{entity::Entity, id::EnemyKey, store::EntityStore},
    pathfinding::{FlowCell, FlowField},
    terrain::TerrainGrid,
};

/// An enemy that follows the flow field towards its destination.
pub struct Enemy {
    position: WorldPosition,
    health: Health,
    base_speed: MovementSpeed,
    waypoint: Option<TilePosition>,
}

impl Entity for Enemy {
    type Key = EnemyKey;

    fn storage(store: &EntityStore) -> &DenseSlotMap<Self::Key, Self> {
        &store.enemies
    }

    fn storage_mut(store: &mut EntityStore) -> &mut DenseSlotMap<Self::Key, Self> {
        &mut store.enemies
    }
}

impl Enemy {
    /// Creates an enemy at the center of the spawn tile.
    pub(in crate::world) fn new(
        position: TilePosition,
        health: Health,
        base_speed: MovementSpeed,
    ) -> Self {
        Self {
            position: position.center(),
            health,
            base_speed,
            waypoint: None,
        }
    }

    // Used by enemy rendering.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn position(&self) -> WorldPosition {
        self.position
    }

    // Used by combat once it is integrated.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(in crate::world) fn take_damage(&mut self, damage: u32) {
        self.health.take_damage(damage);
    }
    pub(in crate::world) fn is_alive(&self) -> bool {
        !self.health.is_depleted()
    }

    /// Advances at the given speed and returns the unused time in seconds.
    fn advance_towards(
        &mut self,
        destination: WorldPosition,
        time_budget: f32,
        effective_speed: MovementSpeed,
    ) -> f32 {
        assert!(
            time_budget.is_finite() && time_budget >= 0.0,
            "Delta time must be finite and non-negative, got {time_budget}"
        );

        if effective_speed.0 == 0.0 {
            return 0.0;
        }

        let mut distance_budget = effective_speed.0 * time_budget;

        (self.position, distance_budget) = self.position.move_towards(destination, distance_budget);
        distance_budget / effective_speed.0 // time_remaining
    }

    /// Follows tile-center waypoints within the tick budget in seconds.
    pub(in crate::world) fn follow_path(
        &mut self,
        flow_field: &FlowField,
        tick_duration: f32,
        terrain_grid: &TerrainGrid,
    ) {
        let mut time_budget = tick_duration;
        while time_budget > 0.0 {
            self.waypoint = self.waypoint.or_else(|| self.next_waypoint(flow_field));

            let Some(waypoint) = self.waypoint else {
                return;
            };

            let Some((destination, effective_speed)) =
                self.next_movement_segment(terrain_grid, waypoint)
            else {
                return;
            };

            time_budget = self.advance_towards(destination, time_budget, effective_speed);

            if self.position == waypoint.center() {
                self.waypoint = None;
            }
        }
    }

    fn next_waypoint(&self, flow_field: &FlowField) -> Option<TilePosition> {
        let terrain_position = self.position.to_tile_position()?;
        match flow_field.get(terrain_position)? {
            FlowCell::Next(next) => Some(next),
            FlowCell::Unreachable | FlowCell::Destination => None,
        }
    }

    /// Keeps reachable waypoints; otherwise redirects the enemy to its current tile center.
    pub(in crate::world) fn revalidate_waypoint(&mut self, flow_field: &FlowField) {
        let Some(waypoint) = self.waypoint else {
            return;
        };

        if flow_field.is_reachable(waypoint) {
            return;
        }

        let tile_position = self
            .position
            .to_tile_position()
            .expect("Enemy position must be convertible to a tile position");
        self.waypoint = Some(tile_position);
    }

    /// Splits movement at tile boundaries so each segment uses its own terrain speed.
    fn next_movement_segment(
        &self,
        terrain_grid: &TerrainGrid,
        waypoint: TilePosition,
    ) -> Option<(WorldPosition, MovementSpeed)> {
        let current_tile = self.position.to_tile_position()?;
        let waypoint_center = waypoint.center();
        let distance_to_waypoint = self.position.distance_to(waypoint_center);

        let (destination, terrain_position) = if distance_to_waypoint > 0.5 {
            (
                current_tile.center().midpoint(waypoint_center),
                current_tile,
            )
        } else {
            (waypoint_center, waypoint)
        };

        Some((
            destination,
            self.effective_speed(terrain_grid, terrain_position)?,
        ))
    }

    fn effective_speed(
        &self,
        terrain_grid: &TerrainGrid,
        terrain_position: TilePosition,
    ) -> Option<MovementSpeed> {
        let tile = terrain_grid.get(terrain_position)?;
        let speed_multiplier = tile.properties().speed_multiplier?;
        Some(self.base_speed.scaled(speed_multiplier))
    }
}

/// Finite, non-negative speed in world units per second.
#[derive(Clone, Copy)]
pub struct MovementSpeed(f32);

impl MovementSpeed {
    /// Returns `None` for negative or non-finite speeds.
    pub fn new(movement_speed: f32) -> Option<Self> {
        if !movement_speed.is_finite() || movement_speed < 0.0 {
            return None;
        }
        Some(Self(movement_speed))
    }

    /// Scales the speed; panics if the multiplier or result is invalid.
    pub(in crate::world) fn scaled(self, multiplier: f32) -> Self {
        assert!(
            multiplier.is_finite() && multiplier >= 0.0,
            "Speed multiplier must be finite and non-negative, got {multiplier}"
        );
        Self::new(self.0 * multiplier).expect("Scaled movement speed must be finite")
    }
}

/// Remaining hit points, with damage saturating at zero.
pub struct Health(u32);

impl Health {
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn new(health: u32) -> Self {
        Self(health)
    }

    fn take_damage(&mut self, damage: u32) {
        self.0 = self.0.saturating_sub(damage);
    }

    fn is_depleted(&self) -> bool {
        self.0 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_speed_rejects_invalid_values() {
        for value in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(MovementSpeed::new(value).is_none());
        }
        assert_eq!(MovementSpeed::new(0.0).unwrap().0, 0.0);
        assert_eq!(MovementSpeed::new(2.0).unwrap().0, 2.0);
    }

    #[test]
    fn scaling_preserves_valid_speed() {
        let speed = MovementSpeed::new(4.0).unwrap();
        for (multiplier, expected) in [(0.0, 0.0), (0.5, 2.0), (1.0, 4.0), (2.0, 8.0)] {
            assert_eq!(speed.scaled(multiplier).0, expected);
        }
    }

    #[test]
    fn scaling_rejects_invalid_multipliers() {
        // Even a zero base speed must not accept a negative multiplier.
        let speed = MovementSpeed::new(0.0).unwrap();
        for multiplier in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(std::panic::catch_unwind(|| speed.scaled(multiplier)).is_err());
        }
    }

    #[test]
    #[should_panic(expected = "Scaled movement speed must be finite")]
    fn scaling_rejects_overflow() {
        MovementSpeed::new(f32::MAX).unwrap().scaled(2.0);
    }
}
