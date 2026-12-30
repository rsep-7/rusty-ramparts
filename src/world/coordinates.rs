use glam::Vec2;

/// Finite world coordinates in tile units (one tile is one unit wide).
#[derive(Clone, Copy, PartialEq)]
pub struct WorldPosition(Vec2);

impl WorldPosition {
    /// Returns `None` if either coordinate is non-finite.
    pub fn new(x: f32, y: f32) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Self(Vec2 { x, y }))
    }

    pub fn as_vec2(&self) -> Vec2 {
        self.0
    }

    /// Moves towards a target by at most the given distance in world units.
    /// Returns the new position and the remaining distance budget.
    pub(super) fn move_towards(self, target_position: Self, distance_budget: f32) -> (Self, f32) {
        assert!(
            distance_budget.is_finite() && distance_budget >= 0.0,
            "Movement distance must be finite and non-negative, got {distance_budget}"
        );

        if distance_budget == 0.0 {
            return (self, 0.0);
        }

        let displacement = target_position.0 - self.0;
        let distance = displacement.length();

        if distance <= distance_budget {
            return (target_position, distance_budget - distance);
        }

        let movement = (displacement / distance) * distance_budget;
        let new_position = self.0 + movement;

        (
            Self::new(new_position.x, new_position.y)
                .expect("Movement produced a non-finite position"),
            0.0,
        )
    }

    /// Returns the containing tile coordinates, without checking map bounds.
    pub fn to_tile_position(self) -> Option<TilePosition> {
        let x = self.0.x;
        let y = self.0.y;

        if x < 0.0 || y < 0.0 || x >= usize::MAX as f32 || y >= usize::MAX as f32 {
            return None;
        }

        Some(TilePosition::from_vec2(Vec2 { x, y }))
    }

    pub fn distance_to(&self, position: WorldPosition) -> f32 {
        self.0.distance(position.0)
    }

    /// Returns the midpoint without overflowing the coordinate sum.
    pub(super) fn midpoint(self, other: Self) -> Self {
        Self(self.0 * 0.5 + other.0 * 0.5)
    }
}

/// Tile position on the grid, counted from the top-left corner, starting with 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TilePosition {
    pub column: usize,
    pub row: usize,
}

impl TilePosition {
    /// Returns the tile center in world coordinates.
    pub fn center(&self) -> WorldPosition {
        WorldPosition(Vec2 {
            x: self.column as f32 + 0.5,
            y: self.row as f32 + 0.5,
        })
    }

    /// Returns the tile center as a vector in world coordinates.
    pub fn center_vec2(&self) -> Vec2 {
        self.center().0
    }

    /// Returns the top-left corner in world coordinates.
    pub fn top_left(&self) -> WorldPosition {
        WorldPosition(Vec2 {
            x: self.column as f32,
            y: self.row as f32,
        })
    }

    pub fn from_vec2(position: Vec2) -> Self {
        TilePosition {
            column: position.x as usize,
            row: position.y as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_avoids_overflow() {
        let a = WorldPosition::new(f32::MAX, -f32::MAX).unwrap();
        let b = WorldPosition::new(f32::MAX * 0.5, -f32::MAX * 0.5).unwrap();
        let expected = Vec2::new(f32::MAX * 0.75, -f32::MAX * 0.75);
        assert_eq!(a.midpoint(b).as_vec2(), expected);
    }

    #[test]
    fn movement_respects_budget_near_target() {
        let start = WorldPosition::new(0.0, 0.0).unwrap();
        let target = WorldPosition::new(0.00005, 0.0).unwrap();

        let (position, remaining) = start.move_towards(target, 0.00001);

        assert!(
            position
                .as_vec2()
                .abs_diff_eq(Vec2::new(0.00001, 0.0), 1e-8)
        );
        assert_eq!(remaining, 0.0);
    }
    #[test]
    fn movement_returns_unused_distance_budget() {
        let start = WorldPosition::new(0.0, 0.0).unwrap();
        let target = WorldPosition::new(3.0, 4.0).unwrap();

        for (budget, expected_position, expected_remaining) in [
            (0.0, Vec2::ZERO, 0.0),
            (2.5, Vec2::new(1.5, 2.0), 0.0),
            (5.0, Vec2::new(3.0, 4.0), 0.0),
            (7.0, Vec2::new(3.0, 4.0), 2.0),
        ] {
            let (position, remaining) = start.move_towards(target, budget);
            assert!(position.as_vec2().abs_diff_eq(expected_position, 1e-6));
            assert_eq!(remaining, expected_remaining);
        }

        let (position, remaining) = target.move_towards(target, 2.0);
        assert_eq!(position.as_vec2(), target.as_vec2());
        assert_eq!(remaining, 2.0);
    }
}
