use crate::world::{
    Enemy, EnemyKey, TilePosition,
    entities::{entity::Entity, id::TowerKey, store::EntityStore},
};
use slotmap::DenseSlotMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TowerType {
    Archer,
    Flame,
    Frost,
    Wizard,
}

impl TowerType {
    /// Returns the attack range in tiles, measured from the center of the tower's tile.
    pub fn range(self) -> f32 {
        match self {
            TowerType::Archer => 6.0,
            TowerType::Wizard => 5.0,
            TowerType::Flame => 3.0,
            TowerType::Frost => 4.0,
        }
    }

    /// Returns the damage of a single attack.
    pub fn damage(self) -> u32 {
        match self {
            TowerType::Archer => 10,
            TowerType::Wizard => 40,
            TowerType::Flame => 10,
            TowerType::Frost => 15,
        }
    }

    /// Returns the time between two attacks in seconds.
    pub fn attack_interval(self) -> f32 {
        match self {
            TowerType::Archer => 0.8,
            TowerType::Wizard => 2.0,
            TowerType::Flame => 0.2,
            TowerType::Frost => 1.0,
        }
    }
}

pub struct Tower {
    position: TilePosition,
    tower_type: TowerType,
    target: Option<EnemyKey>,
    /// Time until the next attack is possible, in seconds.
    cooldown: f32,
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
            target: None,
            cooldown: 0.0,
        }
    }

    pub fn position(&self) -> TilePosition {
        self.position
    }

    pub fn tower_type(&self) -> TowerType {
        self.tower_type
    }

    /// Returns the enemy chosen in the last update, or `None` if none was in range.
    /// The key may be outdated if the enemy has been removed since then.
    pub fn target(&self) -> Option<EnemyKey> {
        self.target
    }

    /// Returns the attack range of the tower's type, see [`TowerType::range`].
    pub fn range(&self) -> f32 {
        self.tower_type.range()
    }

    /// Keeps the current target while it is valid, otherwise chooses the closest valid enemy.
    /// The key decides between equally distant enemies, since their storage order may change.
    pub(in crate::world) fn update_target(&mut self, enemies: &DenseSlotMap<EnemyKey, Enemy>) {
        if let Some(key) = self.target
            && let Some(target) = enemies.get(key)
            && self.is_target_valid(target)
        {
            return;
        }

        let target = enemies
            .iter()
            .filter_map(|(key, enemy)| {
                if !self.is_target_valid(enemy) {
                    return None;
                }
                let distance = enemy.position().distance_to(self.position.center());
                Some((distance, key))
            })
            .min_by(|(a, key_a), (b, key_b)| a.total_cmp(b).then(key_a.cmp(key_b)))
            .map(|(_, key)| key);

        self.target = target;
    }

    /// Returns whether the enemy is alive and its center is within range, including the edge.
    fn is_target_valid(&self, target: &Enemy) -> bool {
        let distance = target.position().distance_to(self.position.center());
        distance <= self.range() && target.is_alive()
    }

    /// Reloads for the given time in seconds and attacks the target once if ready.
    pub(in crate::world) fn try_attack(
        &mut self,
        tick_duration: f32,
        enemies: &mut DenseSlotMap<EnemyKey, Enemy>,
    ) {
        self.cooldown -= tick_duration;

        if self.cooldown > 0.0 {
            return;
        }

        if let Some(target_key) = self.target()
            && let Some(target) = enemies.get_mut(target_key)
        {
            target.take_damage(self.tower_type.damage());
            // Adding instead of setting makes up for the delay until the current tick.
            self.cooldown += self.tower_type.attack_interval();
        } else {
            // Waiting for a target must not save up attacks.
            self.cooldown = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Health, MovementSpeed};

    fn archer() -> Tower {
        Tower::new(TilePosition { column: 0, row: 0 }, TowerType::Archer)
    }

    /// Returns the largest whole number of tiles that is still in range.
    fn range() -> usize {
        archer().range() as usize
    }

    /// Creates an enemy whose distance to the archer is the given number of tiles.
    fn enemy_at(distance: usize) -> Enemy {
        let position = TilePosition {
            column: distance,
            row: 0,
        };
        Enemy::new(position, Health::new(1), MovementSpeed::new(1.0).unwrap())
    }

    #[test]
    fn targets_closest_enemy_up_to_range() {
        let mut tower = archer();
        let mut enemies = DenseSlotMap::with_key();
        tower.update_target(&enemies);
        assert_eq!(tower.target(), None);

        enemies.insert(enemy_at(range() + 1));
        tower.update_target(&enemies);
        assert_eq!(tower.target(), None);

        let at_edge = enemies.insert(enemy_at(range()));
        tower.update_target(&enemies);
        assert_eq!(tower.target(), Some(at_edge));

        let closest = enemies.insert(enemy_at(2));
        let mut new_tower = archer();
        new_tower.update_target(&enemies);
        assert_eq!(new_tower.target(), Some(closest));
    }

    #[test]
    fn keeps_target_until_it_becomes_invalid() {
        let mut tower = archer();
        let mut enemies = DenseSlotMap::with_key();
        let first = enemies.insert(enemy_at(3));
        tower.update_target(&enemies);

        let second = enemies.insert(enemy_at(2));
        let third = enemies.insert(enemy_at(4));
        tower.update_target(&enemies);
        assert_eq!(tower.target(), Some(first), "closer enemy took over");

        enemies[first] = enemy_at(range() + 1);
        tower.update_target(&enemies);
        assert_eq!(tower.target(), Some(second), "first is out of range");

        enemies[second].take_damage(1);
        tower.update_target(&enemies);
        assert_eq!(tower.target(), Some(third), "second is dead");

        enemies.remove(third);
        tower.update_target(&enemies);
        assert_eq!(tower.target(), None, "third is removed");
    }

    #[test]
    fn equal_distance_is_independent_of_storage_order() {
        let mut enemies = DenseSlotMap::with_key();
        let removed = enemies.insert(enemy_at(5));
        let expected = enemies.insert(enemy_at(3));
        enemies.insert(enemy_at(3));

        // Removing the first enemy moves the last one to the front.
        for _ in 0..2 {
            let mut tower = archer();
            tower.update_target(&enemies);
            assert_eq!(tower.target(), Some(expected));
            enemies.remove(removed);
        }
    }
    /// Creates an enemy next to the archer that dies after the given number of attacks.
    fn enemy_dying_after(attacks: u32) -> Enemy {
        let health = Health::new(attacks * TowerType::Archer.damage());
        let position = TilePosition { column: 1, row: 0 };
        Enemy::new(position, health, MovementSpeed::new(1.0).unwrap())
    }

    /// Runs the archer for some ticks and returns how often it has attacked.
    fn count_attacks(tower: &mut Tower, tick_duration: f32, ticks: usize) -> usize {
        let mut enemies = DenseSlotMap::with_key();
        let key = enemies.insert(enemy_dying_after(1));
        (0..ticks)
            .filter(|_| {
                tower.update_target(&enemies);
                tower.try_attack(tick_duration, &mut enemies);
                let has_attacked = !enemies[key].is_alive();
                enemies[key] = enemy_dying_after(1);
                has_attacked
            })
            .count()
    }

    #[test]
    fn attack_deals_damage_of_tower_type() {
        let mut enemies = DenseSlotMap::with_key();
        let key = enemies.insert(enemy_dying_after(2));
        let interval = TowerType::Archer.attack_interval();
        let mut tower = archer();
        tower.update_target(&enemies);

        tower.try_attack(interval, &mut enemies);
        assert!(enemies[key].is_alive());
        tower.try_attack(interval, &mut enemies);
        assert!(!enemies[key].is_alive());
    }

    #[test]
    fn attack_rate_is_independent_of_tick_duration() {
        const ATTACKS: usize = 100;
        let duration = TowerType::Archer.attack_interval() * ATTACKS as f32;

        for tick_duration in [1.0 / 60.0, 0.07, 0.3] {
            let ticks = (duration / tick_duration) as usize;
            let attacks = count_attacks(&mut archer(), tick_duration, ticks);
            assert!(
                attacks.abs_diff(ATTACKS) <= 1,
                "{attacks} attacks with ticks of {tick_duration} s"
            );
        }
    }

    #[test]
    fn waiting_reloads_but_does_not_save_up_attacks() {
        const TICK: f32 = 0.01;
        let mut tower = archer();
        assert_eq!(count_attacks(&mut tower, TICK, 5), 1);

        let mut no_enemies = DenseSlotMap::with_key();
        for _ in 0..1000 {
            tower.update_target(&no_enemies);
            tower.try_attack(TICK, &mut no_enemies);
        }
        assert_eq!(count_attacks(&mut tower, TICK, 1), 1, "not reloaded");
        assert_eq!(count_attacks(&mut tower, TICK, 5), 0, "saved up attacks");
    }
}
