use crate::world::{navigation::obstacles::StaticObstacles, physics::KinematicState};
use glam::Vec2;

/// How far enemies look ahead in seconds.
pub const PREDICTION_TIME: f32 = 0.3;
/// Preferred distance between the centers of two enemies in tiles.
const NEIGHBOUR_DISTANCE: f32 = 0.7;
/// How strongly neighbours push an enemy away, relative to the pull of its path.
const NEIGHBOUR_WEIGHT: f32 = 4.0;
/// Preferred distance between the center of an enemy and the nearest wall in tiles.
const WALL_DISTANCE: f32 = 0.35;
/// How strongly walls push an enemy away, relative to the pull of its path.
const WALL_WEIGHT: f32 = 80.0;

/// Returns the preferred acceleration, without considering the limits of the enemy.
pub fn acceleration(
    enemy: &KinematicState,
    target_position: Vec2,
    predicted_neighbours: &[Vec2],
    obstacles: &StaticObstacles,
) -> Vec2 {
    /// How strongly the enemy reacts. Higher values correct faster but cause jerky movement.
    const SENSITIVITY: f32 = 4.0;

    let predicted_position = enemy.position_after(PREDICTION_TIME);

    // Derivative of the squared distance to the target position.
    let path_slope = 2.0 * (predicted_position - target_position);

    let mut neighbour_slope = Vec2::ZERO;
    for &neighbour_position in predicted_neighbours {
        neighbour_slope += proximity_slope(
            predicted_position,
            neighbour_position,
            NEIGHBOUR_DISTANCE,
            NEIGHBOUR_WEIGHT,
        );
    }

    let wall_position = obstacles.nearest_wall_point(predicted_position);
    let wall_slope = proximity_slope(
        predicted_position,
        wall_position,
        WALL_DISTANCE,
        WALL_WEIGHT,
    );

    (path_slope + neighbour_slope + wall_slope) * -SENSITIVITY
}

/// Returns the gradient of the penalty `weight * (distance² - preferred_distance²)²`
/// with respect to the predicted position.
///
/// Points towards the obstacle and is zero at or beyond the preferred distance.
fn proximity_slope(
    predicted_position: Vec2,
    obstacle_position: Vec2,
    preferred_distance: f32,
    weight: f32,
) -> Vec2 {
    let offset = predicted_position - obstacle_position;
    let squared_clearance = offset.length_squared() - preferred_distance.powi(2);

    if squared_clearance >= 0.0 {
        return Vec2::ZERO;
    }

    // Chain rule: the outer and the inner square each contribute a factor of 2.
    4.0 * weight * squared_clearance * offset
}
