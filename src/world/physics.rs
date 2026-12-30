use crate::world::{Enemy, EnemyKey, WorldPosition};
use glam::Vec2;
use rapier2d::{
    dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle},
    geometry::{ColliderBuilder, ColliderHandle, SharedShape},
    parry::bounding_volume::Aabb,
    pipeline::{PhysicsWorld, QueryFilter},
};
use slotmap::SecondaryMap;

/// Position and velocity of an enemy at one point in time.
#[derive(Clone, Copy, PartialEq)]
pub struct KinematicState {
    pub position: WorldPosition,
    pub velocity: Vec2,
}

impl KinematicState {
    /// Predicts the position after the given time in seconds, assuming a constant velocity.
    pub fn position_after(&self, duration: f32) -> Vec2 {
        self.position.as_vec2() + self.velocity * duration
    }
}

/// Moves enemies and resolves their collisions using Rapier.
pub struct Physics {
    world: PhysicsWorld,
    enemies: SecondaryMap<EnemyKey, RigidBodyHandle>,
    obstacles: ColliderHandle,
}

impl Physics {
    /// Creates a physics world without enemies.
    pub fn new(obstacle_collider: SharedShape) -> Self {
        let mut world = PhysicsWorld {
            // The map is seen from above, so nothing falls down.
            gravity: Vec2::ZERO,
            ..Default::default()
        };

        // Without friction, crowds slide through narrow gaps instead of getting jammed.
        let collider = ColliderBuilder::new(obstacle_collider).friction(0.0);
        let handle = world.insert_collider(collider, None);

        Self {
            world,
            enemies: SecondaryMap::new(),
            obstacles: handle,
        }
    }

    /// Replaces the shape of the walls.
    pub fn set_obstacle_collider(&mut self, obstacle_collider: SharedShape) {
        let collider = self.world.colliders.get_mut(self.obstacles).unwrap();
        collider.set_shape(obstacle_collider);
    }

    /// Adds a resting body for the enemy; panics if it already has one.
    pub fn insert_enemy(&mut self, key: EnemyKey, enemy: &Enemy) {
        /// Shrinks the physics collider slightly so that two enemies side by side
        /// do not fill a one-tile corridor exactly and get wedged.
        const COLLIDER_MARGIN: f32 = 0.01;

        assert!(!self.enemies.contains_key(key));

        let body = RigidBodyBuilder::dynamic()
            .translation(enemy.position().as_vec2())
            .linvel(Vec2::ZERO)
            .lock_rotations()
            .build();

        let collider = ColliderBuilder::ball(enemy.radius() - COLLIDER_MARGIN)
            .mass(1.0)
            .friction(0.0)
            .build();

        let (body_handle, _) = self.world.insert(body, collider);
        self.enemies.insert(key, body_handle);
    }

    /// Removes the body of the enemy, if it has one.
    pub fn remove_enemy(&mut self, key: EnemyKey) {
        let Some(handle) = self.enemies.remove(key) else {
            return;
        };
        self.world.remove_body(handle);
    }

    /// Sets the velocity of the enemy.
    pub fn set_velocity(&mut self, key: EnemyKey, velocity: Vec2) {
        let handle = self.enemies.get(key).unwrap();
        let body = self.world.bodies.get_mut(*handle).unwrap();
        body.set_linvel(velocity, true);
    }

    /// Returns the current position and velocity of the enemy.
    pub fn enemy_kinematics(&self, key: EnemyKey) -> KinematicState {
        let handle = *self.enemies.get(key).unwrap();
        let body = self.world.bodies.get(handle).unwrap();
        body_kinematics(body)
    }

    /// Returns all other enemies within the search radius, and possibly a few slightly further away.
    pub fn neighbours(&self, search_radius: f32, key: EnemyKey) -> Vec<KinematicState> {
        let body_handle = *self.enemies.get(key).unwrap();
        let body = self.world.bodies.get(body_handle).unwrap();
        let aabb = Aabb::from_half_extents(body.translation(), Vec2::splat(search_radius));

        self.world
            .intersect_aabb_conservative(
                aabb,
                QueryFilter::only_dynamic().exclude_rigid_body(body_handle),
            )
            .filter_map(|(_, collider)| {
                let neighbour_body = self.world.bodies.get(collider.parent()?)?;
                Some(body_kinematics(neighbour_body))
            })
            .collect()
    }

    /// Advances the simulation by the given time in seconds and resolves collisions.
    pub fn step(&mut self, tick_duration: f32) {
        assert!(tick_duration.is_finite() && tick_duration > 0.0);
        self.world.integration_parameters.dt = tick_duration;
        self.world.step();
    }
}

fn body_kinematics(body: &RigidBody) -> KinematicState {
    let position = body.translation();
    KinematicState {
        position: WorldPosition::new(position.x, position.y).expect("Body position must be finite"),
        velocity: body.linvel(),
    }
}
