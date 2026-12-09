use slotmap::new_key_type;

use crate::world::{
    Enemy,
    entities::{entity::Entity, tower::Tower},
};

/// A typed key associated with exactly one entity type.
pub trait EntityKey: slotmap::Key + 'static {
    type Entity: Entity<Key = Self>;
}

new_key_type! {
    /// Stable enemy identifier, scoped to the world that created it.
    /// Becomes invalid when the enemy is removed.
    pub struct EnemyKey;
}

impl EntityKey for EnemyKey {
    type Entity = Enemy;
}

new_key_type! {
    /// Stable tower identifier, scoped to the world that created it.
    /// Becomes invalid when the tower is removed.
    pub struct TowerKey;
}

impl EntityKey for TowerKey {
    type Entity = Tower;
}

/// Identifies an entity within its owning world, regardless of entity type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(dead_code, reason = "Reserved for references across entity types")]
pub enum EntityId {
    Enemy(EnemyKey),
    Tower(TowerKey),
}
