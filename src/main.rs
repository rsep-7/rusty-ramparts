//! # Rusty Ramparts
//!
//! A tower defense game written in Rust using Macroquad.

mod action;
mod app;
mod canvas;
mod debug_overlay;
mod input;
mod render;
mod session;
mod world;

use crate::input::{InputBindings, process_input};
use macroquad::prelude::*;

use crate::app::App;
use crate::debug_overlay::FrameStats;
use crate::render::draw;

/// Duration of one simulation tick, in seconds.
const TICK_DURATION: f32 = 1.0 / 60.0;
/// Maximum frame duration added to the simulation accumulator, in seconds.
const MAX_FRAME_TIME: f32 = 0.2;

fn window_conf() -> Conf {
    Conf {
        window_title: String::from("Rusty Ramparts"),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: false,
        window_resizable: false,
        icon: None,
        platform: miniquad::conf::Platform {
            linux_backend: miniquad::conf::LinuxBackend::X11WithWaylandFallback,
            ..Default::default()
        },
        ..Conf::default()
    }
}

/// Runs the application loop using fixed-step simulation and frame-based
/// rendering.
#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    let mut accumulator: f32 = 0.0;
    let input_bindings = InputBindings::default();
    let mut frame_stats = FrameStats::new();

    // Handle input, run app logic in fixed ticks and draw.
    // Logic runs at a fixed tick rate, independent of the display refresh rate.
    while app.is_running() {
        // 1. Input
        let input = process_input(app.state(), &input_bindings);
        app.handle_actions(input.actions);

        if !app.is_running() {
            break;
        }

        // 2. Update
        accumulator += get_frame_time().min(MAX_FRAME_TIME);
        while accumulator >= TICK_DURATION {
            app.update(TICK_DURATION);
            accumulator -= TICK_DURATION;
        }

        // 3. Draw
        frame_stats.record(get_frame_time());
        draw(&app, &frame_stats, input.cursor);

        next_frame().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{CANVAS_HEIGHT, CANVAS_WIDTH};

    /// The camera stretches the canvas to the window, so a different aspect ratio would distort it.
    #[test]
    fn window_has_same_aspect_ratio_as_canvas() {
        let conf = window_conf();
        // Cross-multiplied to avoid rounding errors from dividing.
        assert_eq!(
            conf.window_width as f32 * CANVAS_HEIGHT,
            conf.window_height as f32 * CANVAS_WIDTH
        );
    }
}
