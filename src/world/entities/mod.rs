pub(super) mod barricade;
pub(super) mod enemy;
pub(super) mod tower;

use crate::world::{
    Enemy,
    entities::{barricade::Barricade, tower::Tower},
};
use slotmap::{DenseSlotMap, new_key_type};

/// Associates an entity with its key type and storage in the world.
pub trait Entity: Sized + 'static {
    type Key: EntityKey<Entity = Self>;

    /// Returns the storage for this entity type.
    fn storage(store: &EntityStore) -> &DenseSlotMap<Self::Key, Self>;
    /// Returns the mutable storage for this entity type.
    fn storage_mut(store: &mut EntityStore) -> &mut DenseSlotMap<Self::Key, Self>;
}

/// Owns the typed entity storage for a world.
#[derive(Default)]
pub struct EntityStore {
    enemies: DenseSlotMap<EnemyKey, Enemy>,
    towers: DenseSlotMap<TowerKey, Tower>,
    barricades: DenseSlotMap<BarricadeKey, Barricade>,
}

impl EntityStore {
    /// Returns the entity for a key from this store, or `None` if it is no longer valid.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn get<K: EntityKey>(&self, key: K) -> Option<&K::Entity> {
        K::Entity::storage(self).get(key)
    }

    /// Returns a mutable reference to the entity, or `None` if the key is no longer valid.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(in crate::world) fn get_mut<K: EntityKey>(&mut self, key: K) -> Option<&mut K::Entity> {
        K::Entity::storage_mut(self).get_mut(key)
    }

    /// Stores the entity and returns its new key.
    pub(in crate::world) fn insert<E: Entity>(&mut self, value: E) -> E::Key {
        E::storage_mut(self).insert(value)
    }

    /// Removes an entity by its key from this store, or returns `None` if it is absent.
    pub(in crate::world) fn remove<K: EntityKey>(&mut self, key: K) -> Option<K::Entity> {
        K::Entity::storage_mut(self).remove(key)
    }

    /// Keeps only entities for which the predicate returns true.
    pub(in crate::world) fn retain<E: Entity>(&mut self, f: impl FnMut(E::Key, &mut E) -> bool) {
        E::storage_mut(self).retain(f);
    }

    /// Iterates over entities of type `E` and their keys, in unspecified order.
    pub fn iter<E: Entity>(&self) -> impl ExactSizeIterator<Item = (E::Key, &E)> {
        E::storage(self).iter()
    }

    /// Mutably iterates over entities of type `E` and their keys, in unspecified order.
    pub(in crate::world) fn iter_mut<E: Entity>(
        &mut self,
    ) -> impl ExactSizeIterator<Item = (E::Key, &mut E)> {
        E::storage_mut(self).iter_mut()
    }
}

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
