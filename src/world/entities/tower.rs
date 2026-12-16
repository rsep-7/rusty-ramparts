use slotmap::DenseSlotMap;

use crate::world::{
    TilePosition,
    entities::{entity::Entity, id::TowerKey, store::EntityStore},
};

#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(test), expect(dead_code))]
pub enum TowerType {
    Archer,
    Flame,
    Frost,
    Wizard,
}

#[cfg_attr(not(test), expect(dead_code))]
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
    #[cfg_attr(not(test), expect(dead_code))]
    pub(in crate::world) fn new(position: TilePosition, tower_type: TowerType) -> Self {
        Self {
            position,
            tower_type,
        }
    }

    #[cfg_attr(not(test), expect(dead_code))]
    pub fn position(&self) -> TilePosition {
        self.position
    }

    #[cfg_attr(not(test), expect(dead_code))]
    pub fn tower_type(&self) -> TowerType {
        self.tower_type
    }
}
