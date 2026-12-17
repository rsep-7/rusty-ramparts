use crate::world::entities::{id::EntityKey, store::EntityStore};
use slotmap::DenseSlotMap;

/// Associates an entity with its key type and storage in the world.
pub trait Entity: Sized + 'static {
    type Key: EntityKey<Entity = Self>;

    fn storage(store: &EntityStore) -> &DenseSlotMap<Self::Key, Self>;
    fn storage_mut(store: &mut EntityStore) -> &mut DenseSlotMap<Self::Key, Self>;
}
