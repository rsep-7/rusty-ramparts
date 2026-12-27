//! Fixed-size canvas that the whole game is drawn on, independent of window size and display scaling.

use macroquad::prelude::*;

/// Width of the canvas in virtual pixels.
pub const CANVAS_WIDTH: f32 = 1280.0;
/// Height of the canvas in virtual pixels.
pub const CANVAS_HEIGHT: f32 = 720.0;

/// Creates a camera that stretches the canvas to fill the whole window.
pub fn new_camera() -> Camera2D {
    Camera2D {
        target: Vec2::new(CANVAS_WIDTH / 2.0, CANVAS_HEIGHT / 2.0),
        zoom: Vec2::new(2.0 / CANVAS_WIDTH, 2.0 / CANVAS_HEIGHT),
        ..Default::default()
    }
}

/// Converts a position in the window, such as the mouse position, to canvas coordinates.
pub fn window_to_canvas(position: Vec2) -> Vec2 {
    new_camera().screen_to_world(position)
}
