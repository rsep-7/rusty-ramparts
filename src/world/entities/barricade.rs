use slotmap::DenseSlotMap;

use crate::world::{
    EntityStore, TilePosition,
    entities::{entity::Entity, id::BarricadeKey},
};

/// A building that blocks enemy movement on its tile.
pub struct Barricade {
    position: TilePosition,
}

impl Entity for Barricade {
    type Key = BarricadeKey;

    fn storage(store: &EntityStore) -> &DenseSlotMap<Self::Key, Self> {
        &store.barricades
    }

    fn storage_mut(store: &mut EntityStore) -> &mut DenseSlotMap<Self::Key, Self> {
        &mut store.barricades
    }
}

impl Barricade {
    pub(in crate::world) fn new(position: TilePosition) -> Self {
        Self { position }
    }

    pub fn position(&self) -> TilePosition {
        self.position
    }
}
