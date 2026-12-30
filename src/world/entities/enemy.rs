use glam::Vec2;
use slotmap::DenseSlotMap;

use crate::world::{
    TilePosition,
    coordinates::WorldPosition,
    entities::{EnemyKey, Entity, EntityStore},
    physics::KinematicState,
    terrain::TerrainGrid,
};

/// An enemy that follows the flow field towards its destination.
pub struct Enemy {
    kinematics: KinematicState,
    health: Health,
    base_speed: MovementSpeed,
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
        let kinematics = KinematicState {
            position: position.center(),
            velocity: Vec2::ZERO,
        };
        Self {
            kinematics,
            health,
            base_speed,
        }
    }

    pub fn position(&self) -> WorldPosition {
        self.kinematics.position
    }

    /// Returns the actual velocity in world units per second.
    pub fn velocity(&self) -> Vec2 {
        self.kinematics.velocity
    }

    pub(in crate::world) fn is_alive(&self) -> bool {
        !self.health.is_depleted()
    }

    /// Returns the collision radius in world units.
    pub fn radius(&self) -> f32 {
        0.25
    }

    pub fn kinematics(&self) -> KinematicState {
        self.kinematics
    }

    /// Replaces position and velocity with the result of the physics step.
    pub fn set_kinematics(&mut self, kinematics: KinematicState) {
        self.kinematics = kinematics;
    }

    // Used by combat once it is integrated.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(in crate::world) fn take_damage(&mut self, damage: u32) {
        self.health.take_damage(damage);
    }

    /// Returns the terrain-adjusted speed limit, or `None` outside walkable terrain.
    pub fn max_speed(&self, terrain_grid: &TerrainGrid) -> Option<MovementSpeed> {
        let tile = terrain_grid.get(self.position().to_tile_position()?)?;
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

    pub fn as_f32(&self) -> f32 {
        self.0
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
