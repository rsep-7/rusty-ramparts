use super::FlowField;
use crate::world::{MovementSpeed, TilePosition, WorldPosition};
use macroquad::math::Vec2;

/// Selects a visible tile center along the flow field, if reachable.
pub(super) fn fallback_waypoint(
    flow_field: &FlowField,
    position: WorldPosition,
    movement_cost: impl Fn(TilePosition) -> Option<u32>,
) -> Option<WorldPosition> {
    const MAX_LOOKAHEAD: usize = 8;
    flow_field
        .find_visible_waypoint(position, MAX_LOOKAHEAD, movement_cost)
        .map(|x| x.center())
}

/// Returns the desired velocity towards the waypoint in world units per second.
/// Limits speed to avoid overshooting in one tick; returns zero without a waypoint.
pub fn preferred_velocity(
    position: WorldPosition,
    waypoint: Option<WorldPosition>,
    max_speed: MovementSpeed,
    tick_duration: f32,
) -> Vec2 {
    let Some(waypoint) = waypoint else {
        return Vec2::ZERO;
    };

    let displacement = waypoint.as_vec2() - position.as_vec2();
    let distance = displacement.length();
    let direction = displacement.normalize_or_zero();
    let speed = max_speed.as_f32().min(distance / tick_duration);
    direction * speed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_velocity_respects_waypoint_and_speed_limit() {
        let tick_duration = 1.0 / 60.0;
        let start = WorldPosition::new(0.5, 0.5).unwrap();
        let max_speed = MovementSpeed::new(2.0).unwrap();
        assert_eq!(
            preferred_velocity(start, None, max_speed, tick_duration),
            Vec2::ZERO
        );
        assert_eq!(
            preferred_velocity(start, Some(start), max_speed, tick_duration),
            Vec2::ZERO
        );

        for (position, waypoint, speed, expected) in [
            (0.75, 0.5, 2.0, -2.0),
            (0.75, 1.5, 2.0, 2.0),
            (1.0, 0.5, 1.0, -1.0),
            (1.0, 1.5, 1.0, 1.0),
            (1.25, 0.5, 1.0, -1.0),
            (1.25, 1.5, 1.0, 1.0),
        ] {
            assert_eq!(
                preferred_velocity(
                    WorldPosition::new(position, 0.5).unwrap(),
                    WorldPosition::new(waypoint, 0.5),
                    MovementSpeed::new(speed).unwrap(),
                    tick_duration,
                ),
                Vec2::new(expected, 0.0)
            );
        }

        // Arrival steering reduces desired speed near the waypoint.
        assert!(
            preferred_velocity(
                start,
                WorldPosition::new(0.515625, 0.5),
                max_speed,
                tick_duration,
            )
            .abs_diff_eq(Vec2::new(0.9375, 0.0), 1e-5)
        );
    }
}
