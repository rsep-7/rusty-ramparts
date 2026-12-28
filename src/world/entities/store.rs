use crate::world::{
    Enemy,
    entities::{
        barricade::Barricade,
        entity::Entity,
        id::{BarricadeKey, EnemyKey, EntityKey, TowerKey},
        tower::Tower,
    },
};
use slotmap::DenseSlotMap;

/// Owns the typed entity storage for a world.
#[derive(Default)]
pub struct EntityStore {
    pub(super) enemies: DenseSlotMap<EnemyKey, Enemy>,
    pub(super) towers: DenseSlotMap<TowerKey, Tower>,
    pub(super) barricades: DenseSlotMap<BarricadeKey, Barricade>,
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

    /// Borrows towers mutably and enemies immutably at the same time,
    /// so that towers can be updated depending on the enemies.
    pub(in crate::world) fn towers_mut_and_enemies(
        &mut self,
    ) -> (
        &mut DenseSlotMap<TowerKey, Tower>,
        &DenseSlotMap<EnemyKey, Enemy>,
    ) {
        (&mut self.towers, &self.enemies)
    }
}
