use macroquad::math::Vec2;

pub struct Enemy {
    position: Position,
    health: Health,
    movement_speed: MovementSpeed,
}

impl Enemy {
    pub(super) fn new(position: Position, health: Health, movement_speed: MovementSpeed) -> Self {
        Self {
            position,
            health,
            movement_speed,
        }
    }
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn position(&self) -> Position {
        self.position
    }
    // Used by combat once it is integrated.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(super) fn take_damage(&mut self, damage: u32) {
        self.health.take_damage(damage);
    }
    pub(super) fn is_alive(&self) -> bool {
        !self.health.is_depleted()
    }

    pub(super) fn move_towards(&mut self, target_position: Position, tick_duration: f32) {
        assert!(
            tick_duration.is_finite() && tick_duration >= 0.0,
            "Delta time must be finite and non-negative, got {tick_duration}"
        );
        let max_distance = self.movement_speed.0 * tick_duration;

        self.position = self.position.move_towards(target_position, max_distance);
    }
}

/// Finite world coordinates in tile units (one tile is one unit wide).
#[derive(Clone, Copy)]
pub struct Position(Vec2);

impl Position {
    pub fn new(x: f32, y: f32) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Self(Vec2 { x, y }))
    }

    #[cfg_attr(not(test), expect(dead_code))]
    pub fn as_vec2(&self) -> Vec2 {
        self.0
    }

    /// Moves towards a target by at most the given distance in world units.
    fn move_towards(self, target_position: Self, max_distance: f32) -> Self {
        assert!(
            max_distance.is_finite() && max_distance >= 0.0,
            "Movement distance must be finite and non-negative, got {max_distance}"
        );

        // glam may snap to a nearby target even with a zero movement budget.
        if max_distance == 0.0 {
            return self;
        }

        let result = self.0.move_towards(target_position.0, max_distance);
        Self::new(result.x, result.y).expect("Movement produced a non-finite position")
    }
}

/// Finite, non-negative speed in world units per second.
#[derive(Clone, Copy)]
pub struct MovementSpeed(f32);

impl MovementSpeed {
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn new(movement_speed: f32) -> Option<Self> {
        if !movement_speed.is_finite() || movement_speed < 0.0 {
            return None;
        }
        Some(Self(movement_speed))
    }
}

pub struct Health(u32);

impl Health {
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn new(health: u32) -> Self {
        Self(health)
    }

    fn take_damage(&mut self, damage: u32) {
        self.0 = self.0.saturating_sub(damage);
    }

    fn is_depleted(&self) -> bool {
        self.0 == 0
    }
}
