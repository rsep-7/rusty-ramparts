use slotmap::DenseSlotMap;

use crate::world::{
    TilePosition,
    entities::{entity::Entity, id::TowerKey, store::EntityStore},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TowerType {
    Archer,
    Flame,
    Frost,
    Wizard,
}

pub struct Tower {
    position: TilePosition,
    tower_type: TowerType,
}

impl Entity for Tower {
    type Key = TowerKey;

    fn storage(store: &EntityStore) -> &DenseSlotMap<Self::Key, Self> {
        &store.towers
    }

    fn storage_mut(store: &mut EntityStore) -> &mut DenseSlotMap<Self::Key, Self> {
        &mut store.towers
    }
}

impl Tower {
    pub(in crate::world) fn new(position: TilePosition, tower_type: TowerType) -> Self {
        Self {
            position,
            tower_type,
        }
    }

    pub fn position(&self) -> TilePosition {
        self.position
    }

    pub fn tower_type(&self) -> TowerType {
        self.tower_type
    }
}
