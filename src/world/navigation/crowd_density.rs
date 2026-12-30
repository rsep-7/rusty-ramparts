use crate::world::{Enemy, EntityStore, TilePosition, grid::Grid, terrain::MovementCosts};

/// Tracks how many enemies have recently been on each tile, so that others can avoid crowds.
pub struct CrowdDensity {
    /// Smoothed number of enemies per tile.
    density: Grid<f32>,
    /// Time since the last count in seconds.
    age: f32,
}

impl CrowdDensity {
    pub fn new(movement_costs: &MovementCosts) -> Self {
        Self {
            density: Grid::new(movement_costs.width(), movement_costs.height(), 0.0),
            age: 0.0,
        }
    }

    /// Counts the enemies on each tile once per second and returns whether it did so.
    pub fn update(&mut self, entities: &EntityStore, tick_duration: f32) -> bool {
        /// Share of the old density that is kept, so that routes do not change abruptly.
        const RETAINED_SHARE: f32 = 0.5;

        self.age += tick_duration;
        if self.age < 1.0 {
            return false;
        }

        for density in &mut self.density {
            *density *= RETAINED_SHARE;
        }

        for (_, enemy) in entities.iter::<Enemy>() {
            if let Some(tile) = enemy.position().to_tile_position()
                && let Some(density) = self.density.get_mut(tile)
            {
                *density += 1.0 - RETAINED_SHARE;
            }
        }

        self.age -= 1.0;
        true
    }

    /// Returns the extra movement cost of a tile; the first enemy on it is free.
    pub fn surcharge(&self, position: TilePosition) -> u32 {
        /// Extra cost for each further enemy on the tile.
        const CROWD_SURCHARGE: f32 = 100.0;
        ((self.density[position] - 1.0) * CROWD_SURCHARGE).max(0.0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Health, MovementSpeed};

    #[test]
    fn density_approaches_the_enemy_count_once_per_second() {
        let tile = TilePosition { column: 0, row: 0 };
        let mut entities = EntityStore::default();
        for _ in 0..4 {
            let speed = MovementSpeed::new(1.0).unwrap();
            entities.insert(Enemy::new(tile, Health::new(1), speed));
        }
        let mut crowd = CrowdDensity::new(&MovementCosts::new(1, 1, Some(100)));

        // Every second update halves the distance to the actual count of 4.
        // The first enemy is free, each further one costs 100.
        for (updated, density, surcharge) in [
            (false, 0.0, 0),
            (true, 2.0, 100),
            (false, 2.0, 100),
            (true, 3.0, 200),
        ] {
            assert_eq!(crowd.update(&entities, 0.5), updated);
            assert_eq!(crowd.density[tile], density);
            assert_eq!(crowd.surcharge(tile), surcharge);
        }
    }
}
