//! Owns the gameplay state and advances its simulation.

mod enemy;
pub mod grid;
mod grid2d;

pub use enemy::{Enemy, Health, MovementSpeed, Position};
use grid::Grid;

pub struct World {
    grid: Grid,
    enemies: Vec<Enemy>,
}

impl World {
    pub fn new(grid: Grid) -> Self {
        Self {
            grid,
            enemies: Vec::new(),
        }
    }

    // Used by grid rendering (#21).
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    // Used by the upcoming wave/spawn logic.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn spawn_enemy(
        &mut self,
        position: Position,
        health: Health,
        movement_speed: MovementSpeed,
    ) {
        self.enemies
            .push(Enemy::new(position, health, movement_speed));
    }

    // Used by enemy rendering.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    /// Removes dead enemies and advances movement by the given time in seconds.
    pub fn update(&mut self, tick_duration: f32) {
        // Temporary destination until pathfinding is integrated.
        let target_position = Position::new(30.0, 16.0).unwrap();
        self.enemies.retain(Enemy::is_alive);
        for enemy in &mut self.enemies {
            enemy.move_towards(target_position, tick_duration);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::grid::Tile;
    use super::*;
    use macroquad::math::Vec2;

    #[test]
    fn enemies_move_towards_target_without_overshooting() {
        let mut world = World::new(Grid::new(32, 32, Tile::Grass));
        world.spawn_enemy(
            Position::new(27.0, 12.0).unwrap(),
            Health::new(100),
            MovementSpeed::new(2.0).unwrap(),
        );

        world.update(0.0);
        assert_eq!(
            world.enemies()[0].position().as_vec2(),
            Vec2::new(27.0, 12.0)
        );

        world.update(0.5);
        assert!(
            world.enemies()[0]
                .position()
                .as_vec2()
                .abs_diff_eq(Vec2::new(27.6, 12.8), 1e-5)
        );

        world.update(3.0);
        assert_eq!(
            world.enemies()[0].position().as_vec2(),
            Vec2::new(30.0, 16.0)
        );
    }

    #[test]
    fn update_removes_only_dead_enemies() {
        let mut world = World::new(Grid::new(32, 32, Tile::Grass));
        let speed = MovementSpeed::new(2.0).unwrap();
        world.spawn_enemy(Position::new(2.0, 16.0).unwrap(), Health::new(10), speed);
        world.spawn_enemy(Position::new(4.0, 16.0).unwrap(), Health::new(100), speed);

        world.enemies[0].take_damage(20);
        world.enemies[1].take_damage(20);
        world.update(0.5);

        assert_eq!(world.enemies().len(), 1);
        assert!(world.enemies()[0].is_alive());
        assert_eq!(
            world.enemies()[0].position().as_vec2(),
            Vec2::new(5.0, 16.0)
        );
    }
}
