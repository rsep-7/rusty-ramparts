//! Gold stash and construction costs of buildings.

use crate::world::{Barricade, BuildingKind, TowerType, World};

/// Gold every new world starts with.
pub const STARTING_GOLD: u32 = 100;
/// Cost of the first barricade.
const BARRICADE_BASE_COST: u32 = 2;
/// Extra cost added for each barricade already placed.
const BARRICADE_COST_INCREMENT: u32 = 1;

/// Returned when a stash holds less gold than a requested cost.
#[derive(Debug, PartialEq, Eq)]
pub struct InsufficientFundsError;

/// The player's gold, which can never become negative.
#[derive(Debug, PartialEq, Eq)]
pub struct GoldStash(u32);

impl GoldStash {
    /// Creates a new stash holding the given amount of gold.
    pub fn new(amount: u32) -> Self {
        Self(amount)
    }

    /// Returns the current amount of gold.
    pub fn amount(&self) -> u32 {
        self.0
    }

    /// Returns whether the stash holds at least `cost` gold.
    pub fn can_afford(&self, cost: u32) -> bool {
        self.0 >= cost
    }

    /// Adds gold, capping at `u32::MAX` instead of overflowing.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn add(&mut self, amount: u32) {
        self.0 = self.0.saturating_add(amount);
    }

    /// Removes `cost` gold if affordable. Leaves the stash unchanged and returns an error if unaffordable.
    pub fn spend(&mut self, cost: u32) -> Result<(), InsufficientFundsError> {
        if self.can_afford(cost) {
            self.0 -= cost;
            Ok(())
        } else {
            Err(InsufficientFundsError)
        }
    }
}

/// Returns the construction cost of the given tower type.
pub fn tower_cost(tower_type: TowerType) -> u32 {
    match tower_type {
        TowerType::Archer => 5,
        TowerType::Flame => 10,
        TowerType::Frost => 10,
        TowerType::Wizard => 7,
    }
}

/// Returns the cost of the next barricade, rising with the number already placed.
pub fn barricade_cost(existing_barricades: usize) -> u32 {
    let count = u32::try_from(existing_barricades).unwrap_or(u32::MAX);
    BARRICADE_BASE_COST.saturating_add(BARRICADE_COST_INCREMENT.saturating_mul(count))
}

impl World {
    /// Returns the current construction cost of the building kind.
    pub fn building_cost(&self, building_kind: BuildingKind) -> u32 {
        match building_kind {
            BuildingKind::Tower(tower_type) => tower_cost(tower_type),
            BuildingKind::Barricade => barricade_cost(self.entities.iter::<Barricade>().len()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spend_fails_when_not_enough_gold() {
        let mut stash = GoldStash::new(30);
        assert_eq!(stash.spend(31), Err(InsufficientFundsError));
        assert_eq!(stash.amount(), 30);
    }

    #[test]
    fn spend_exact_amount_leaves_zero() {
        let mut stash = GoldStash::new(30);
        assert_eq!(stash.spend(30), Ok(()));
        assert_eq!(stash.amount(), 0);
    }

    #[test]
    fn add_saturates_at_max() {
        let mut stash = GoldStash::new(u32::MAX - 1);
        stash.add(5);
        assert_eq!(stash.amount(), u32::MAX);
    }

    #[test]
    fn barricade_cost_rises_with_count() {
        assert_eq!(barricade_cost(0), BARRICADE_BASE_COST);
        assert_eq!(
            barricade_cost(3),
            BARRICADE_BASE_COST + 3 * BARRICADE_COST_INCREMENT
        );
    }

    #[test]
    fn barricade_cost_saturates_for_huge_counts() {
        assert_eq!(barricade_cost(usize::MAX), u32::MAX);
    }
}
