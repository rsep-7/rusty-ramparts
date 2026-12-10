use slotmap::new_key_type;

new_key_type! {
    /// Stable enemy identifier, scoped to the world that created it.
    /// Becomes invalid when the enemy is removed.
    pub struct EnemyKey;
}

/// Identifies an entity within its owning world, regardless of entity type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(dead_code, reason = "Reserved for references across entity types")]
pub enum EntityId {
    Enemy(EnemyKey),
}
