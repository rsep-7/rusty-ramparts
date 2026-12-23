use macroquad::math::Vec2;
use slotmap::DenseSlotMap;

use crate::world::{
    TilePosition,
    coordinates::WorldPosition,
    entities::{entity::Entity, id::EnemyKey, store::EntityStore},
    terrain::TerrainGrid,
};

/// An enemy that follows the flow field towards its destination.
pub struct Enemy {
    position: WorldPosition,
    velocity: Vec2,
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
        Self {
            position: position.center(),
            velocity: Vec2::ZERO,
            health,
            base_speed,
        }
    }

    pub fn position(&self) -> WorldPosition {
        self.position
    }

    /// Returns the actual velocity in world units per second.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn velocity(&self) -> Vec2 {
        self.velocity
    }

    pub(in crate::world) fn is_alive(&self) -> bool {
        !self.health.is_depleted()
    }

    /// Returns the collision radius in world units.
    pub fn radius(&self) -> f32 {
        0.25
    }

    // Used by combat once it is integrated.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(in crate::world) fn take_damage(&mut self, damage: u32) {
        self.health.take_damage(damage);
    }

    /// Returns the terrain-adjusted speed limit, or `None` outside walkable terrain.
    pub fn max_speed(&self, terrain_grid: &TerrainGrid) -> Option<MovementSpeed> {
        self.effective_speed(terrain_grid, self.position().to_tile_position()?)
    }

    /// Advances the position using the supplied velocity and tick duration in seconds.
    /// The caller must ensure the movement is valid; panics if the position becomes non-finite.
    pub fn apply_velocity(&mut self, velocity: Vec2, tick_duration: f32) {
        self.position = self.position.offset_by(velocity * tick_duration).unwrap();
        self.velocity = velocity;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_speed_respects_terrain() {
        use crate::world::terrain::Tile;

        let mut grid = TerrainGrid::new(2, 1, Tile::Grass);
        grid[TilePosition { column: 1, row: 0 }] = Tile::Swamp;
        let mut enemy = Enemy::new(
            TilePosition { column: 0, row: 0 },
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        );

        for (position, expected) in [(0.75, 2.0), (1.0, 1.0), (1.25, 1.0), (0.5, 2.0)] {
            enemy.position = WorldPosition::new(position, 0.5).unwrap();
            assert_eq!(enemy.max_speed(&grid).unwrap().as_f32(), expected);
        }
    }

    #[test]
    fn enemy_reaches_destination_despite_near_corner_rounding() {
        use crate::world::terrain::Tile;

        let mut grid = TerrainGrid::new(4, 4, Tile::Grass);
        grid[TilePosition { column: 3, row: 1 }] = Tile::Rock;
        let destination = TilePosition { column: 3, row: 0 };
        let mut world = crate::world::World::with_flag(grid, destination).unwrap();
        let key = world
            .spawn_enemy(
                TilePosition { column: 0, row: 3 },
                Health::new(100),
                MovementSpeed::new(0.7).unwrap(),
            )
            .unwrap();
        // Start one f32 representable step off the tile center.
        world.entities_mut().get_mut(key).unwrap().position =
            WorldPosition::new(0.5, 3.5_f32.next_down()).unwrap();

        for _ in 0..1200 {
            world.update(1.0 / 60.0);
            let position = world.entities().get(key).unwrap().position();
            let tile = position.to_tile_position().unwrap();
            assert!(
                world
                    .terrain_grid()
                    .get(tile)
                    .is_some_and(|tile| tile.is_walkable()),
                "Enemy entered blocked tile {tile:?}"
            );
            if position
                .as_vec2()
                .abs_diff_eq(destination.center().as_vec2(), 1e-5)
            {
                return;
            }
        }
        panic!("Enemy failed to reach the destination");
    }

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
