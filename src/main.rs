//! # Rusty Ramparts
//!
//! A tower defense game written in Rust using Macroquad.

mod action;
mod app;
mod debug_overlay;
mod input;
mod render;
mod session;
mod world;

use crate::action::Action;
use crate::input::{InputBindings, process_input};
use crate::render::{CursorTarget, cursor_target};
use macroquad::prelude::*;

use crate::app::{App, AppState};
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
        let cursor_target = match app.state() {
            AppState::InGame(session) => {
                cursor_target(session.world().terrain_grid(), input.cursor)
            }
            _ => None,
        };
        app.handle_actions(convert_cursor_interaction(input.actions, cursor_target));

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

/// Replaces each `CursorInteract` action with the concrete action for the target beneath the cursor,
/// or drops it if there is no target.
fn convert_cursor_interaction(actions: Vec<Action>, target: Option<CursorTarget>) -> Vec<Action> {
    actions
        .into_iter()
        .filter_map(|action| match action {
            Action::CursorInteract => {
                target.map(|CursorTarget::Tile(tile_position)| Action::Place(tile_position))
            }
            _ => Some(action),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TilePosition;

    #[test]
    fn cursor_interaction_becomes_place_on_a_tile() {
        let tile = TilePosition { column: 1, row: 2 };
        let actions = vec![Action::CursorInteract, Action::ToggleDebugOverlay];

        assert_eq!(
            convert_cursor_interaction(actions.clone(), Some(CursorTarget::Tile(tile))),
            vec![Action::Place(tile), Action::ToggleDebugOverlay]
        );
        assert_eq!(
            convert_cursor_interaction(actions, None),
            vec![Action::ToggleDebugOverlay]
        );
    }
}
