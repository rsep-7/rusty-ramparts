use slotmap::new_key_type;

use crate::world::{
    Enemy,
    entities::{barricade::Barricade, entity::Entity, tower::Tower},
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

new_key_type! {
    /// Stable barricade identifier, scoped to the world that created it.
    /// Becomes invalid when the barricade is removed.
    pub struct BarricadeKey;
}

impl EntityKey for BarricadeKey {
    type Entity = Barricade;
}

/// Identifies an entity within its owning world, regardless of entity type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(dead_code, reason = "Reserved for references across entity types")]
pub enum EntityId {
    Enemy(EnemyKey),
    Building(BuildingId),
}

impl From<BuildingId> for EntityId {
    fn from(value: BuildingId) -> Self {
        Self::Building(value)
    }
}

impl From<EnemyKey> for EntityId {
    fn from(value: EnemyKey) -> Self {
        Self::Enemy(value)
    }
}

/// Identifies a tower or barricade within its owning world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingId {
    Tower(TowerKey),
    Barricade(BarricadeKey),
}

impl From<TowerKey> for BuildingId {
    fn from(value: TowerKey) -> Self {
        Self::Tower(value)
    }
}

impl From<BarricadeKey> for BuildingId {
    fn from(value: BarricadeKey) -> Self {
        Self::Barricade(value)
    }
}
