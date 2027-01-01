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

use crate::action::Action;
use crate::input::{InputBindings, process_input};
use crate::render::{CursorTarget, cursor_target};
use macroquad::prelude::*;

use crate::app::{App, AppState};
use crate::debug_overlay::FrameStats;
use crate::render::{Assets, draw};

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
    let assets = match Assets::load() {
        Ok(assets) => assets,
        Err(error) => {
            eprintln!("Failed to load assets: {error}");
            std::process::exit(1);
        }
    };
    let mut app = App::new();
    let mut accumulator: f32 = 0.0;
    let input_bindings = InputBindings::default();
    let mut frame_stats = FrameStats::new();
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Jersey25-Regular.ttf"))
        .expect("font has to be valid");
    set_default_font(font);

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
        draw(&app, &assets, &frame_stats, input.cursor);

        next_frame().await
    }
}

/// Replaces each cursor action (`CursorInteract`, `CursorRemove`) with the concrete action
/// for the target beneath the cursor, or drops it if there is no target.
fn convert_cursor_interaction(actions: Vec<Action>, target: Option<CursorTarget>) -> Vec<Action> {
    actions
        .into_iter()
        .filter_map(|action| match action {
            Action::CursorInteract => target.map(|target| match target {
                CursorTarget::Button(action) => action,
                CursorTarget::Tile(tile_position) => Action::Place(tile_position),
            }),
            Action::CursorRemove => target.and_then(|target| match target {
                CursorTarget::Button(_) => None,
                CursorTarget::Tile(tile_position) => Some(Action::Remove(tile_position)),
            }),
            _ => Some(action),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{CANVAS_HEIGHT, CANVAS_WIDTH};
    use crate::world::{BuildingKind, TilePosition};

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

    #[test]
    fn cursor_actions_resolve_to_the_target_beneath_the_cursor() {
        let tile_position = TilePosition { column: 1, row: 2 };
        let action = Action::Select(BuildingKind::Barricade);
        let actions = vec![
            Action::CursorInteract,
            Action::ToggleDebugOverlay,
            Action::CursorRemove,
        ];

        assert_eq!(
            convert_cursor_interaction(actions.clone(), Some(CursorTarget::Tile(tile_position))),
            vec![
                Action::Place(tile_position),
                Action::ToggleDebugOverlay,
                Action::Remove(tile_position)
            ]
        );
        assert_eq!(
            convert_cursor_interaction(actions.clone(), Some(CursorTarget::Button(action))),
            vec![action, Action::ToggleDebugOverlay,]
        );
        assert_eq!(
            convert_cursor_interaction(actions, None),
            vec![Action::ToggleDebugOverlay]
        );
    }
}
