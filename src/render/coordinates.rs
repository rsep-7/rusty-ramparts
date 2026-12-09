//! Coordinate transformations independent of window size and display scaling.

use crate::world::WorldPosition;
use macroquad::math::Vec2;

/// Finite virtual pixel coordinates, measured right and down from the canvas's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasPosition(Vec2);

impl CanvasPosition {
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
}

/// Maps world coordinates to canvas coordinates using a uniform scale in pixels
/// per tile and a canvas-space origin. Does not check map or canvas bounds.
pub struct WorldTransform {
    origin: CanvasPosition,
    pixels_per_tile: f32,
}

impl WorldTransform {
    /// Returns `None` unless the scale is finite and strictly positive.
    pub fn new(origin: CanvasPosition, pixels_per_tile: f32) -> Option<Self> {
        if !pixels_per_tile.is_finite() || pixels_per_tile <= 0.0 {
            return None;
        }
        Some(Self {
            origin,
            pixels_per_tile,
        })
    }

    /// Converts world units to virtual pixels, returning `None` for non-finite results.
    pub fn world_to_canvas(&self, position: WorldPosition) -> Option<CanvasPosition> {
        let result = self.origin.0 + (position.as_vec2() * self.pixels_per_tile);
        CanvasPosition::new(result.x, result.y)
    }

    /// Converts virtual pixels to world units, returning `None` for non-finite results.
    pub fn canvas_to_world(&self, position: CanvasPosition) -> Option<WorldPosition> {
        let result = (position.as_vec2() - self.origin.0) / self.pixels_per_tile;
        WorldPosition::new(result.x, result.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transform(x: f32, y: f32, scale: f32) -> WorldTransform {
        WorldTransform::new(CanvasPosition::new(x, y).unwrap(), scale).unwrap()
    }

    #[test]
    fn canvas_position_rejects_non_finite_coordinates() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(CanvasPosition::new(value, 0.0).is_none());
            assert!(CanvasPosition::new(0.0, value).is_none());
        }
    }

    #[test]
    fn transform_rejects_invalid_scales() {
        let origin = CanvasPosition::new(0.0, 0.0).unwrap();
        for scale in [0.0, -0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(WorldTransform::new(origin, scale).is_none());
        }
    }

    #[test]
    fn world_to_canvas_applies_scale_and_translation() {
        let transform = transform(100.0, 50.0, 32.0);
        for (x, y, cx, cy) in [
            (0.0, 0.0, 100.0, 50.0),
            (2.5, 3.0, 180.0, 146.0),
            (-1.0, -1.0, 68.0, 18.0),
        ] {
            let world = WorldPosition::new(x, y).unwrap();
            assert_eq!(
                transform.world_to_canvas(world),
                CanvasPosition::new(cx, cy)
            );
        }
    }

    #[test]
    fn canvas_to_world_reverses_scale_and_translation() {
        let transform = transform(100.0, 50.0, 32.0);
        for (cx, cy, x, y) in [
            (100.0, 50.0, 0.0, 0.0),
            (180.0, 146.0, 2.5, 3.0),
            (68.0, 18.0, -1.0, -1.0),
        ] {
            let canvas = CanvasPosition::new(cx, cy).unwrap();
            assert_eq!(
                transform.canvas_to_world(canvas).unwrap().as_vec2(),
                Vec2::new(x, y)
            );
        }
    }

    #[test]
    fn world_positions_round_trip_within_float_tolerance() {
        let transform = transform(127.3, 63.7, 23.5);
        for (x, y) in [(0.0, 0.0), (2.3, 1.7), (31.8, 17.1), (-0.3, 2.7)] {
            let world = WorldPosition::new(x, y).unwrap();
            let canvas = transform.world_to_canvas(world).unwrap();
            let restored = transform.canvas_to_world(canvas).unwrap();
            assert!(restored.as_vec2().abs_diff_eq(world.as_vec2(), 1e-5));
        }
    }

    #[test]
    fn transformations_reject_overflow() {
        let world = WorldPosition::new(f32::MAX, 0.0).unwrap();
        let canvas = CanvasPosition::new(0.0, f32::MAX).unwrap();

        assert!(transform(0.0, 0.0, 2.0).world_to_canvas(world).is_none());
        assert!(transform(0.0, 0.0, 0.5).canvas_to_world(canvas).is_none());
    }
}
