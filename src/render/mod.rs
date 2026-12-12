//! Renders the current state using Macroquad without modifying it.

mod transformation;

use crate::{
    app::{App, AppState},
    debug_overlay::{self, FrameStats},
    render::transformation::WorldTransform,
    session::{GameSession, SessionState},
    world::{
        TilePosition,
        terrain::{TerrainGrid, Tile},
    },
};
use macroquad::prelude::*;

/// Height of the HUD bar at the bottom of the screen, in pixels.
const HUD_HEIGHT: f32 = 144.0;

/// Returns a placeholder color for the tile type, until the actual sprites are rendered.
fn tile_color(tile: Tile) -> Color {
    match tile {
        Tile::Grass => DARKGREEN,
        Tile::Rock => DARKGRAY,
        Tile::Swamp => DARKBROWN,
        Tile::Water => DARKBLUE,
    }
}

/// Returns the screen area that is reserved for the map.
fn map_area() -> Rect {
    Rect::new(0.0, 0.0, screen_width(), screen_height() - HUD_HEIGHT)
}

/// Returns the screen area that is reserved for the HUD.
fn hud_area() -> Rect {
    Rect::new(
        0.0,
        screen_height() - HUD_HEIGHT,
        screen_width(),
        HUD_HEIGHT,
    )
}

/// Renders the current application state without modifying gameplay data.
///
/// Does nothing when the application is exiting.
pub fn draw(app: &App, frame_stats: &FrameStats) {
    match app.state() {
        AppState::MainMenu => draw_main_menu(),
        AppState::InGame(session) => draw_session(session),
        AppState::Exiting => return,
    }
    if app.is_debug_overlay_visible() {
        debug_overlay::draw(app.state(), frame_stats);
    }
}

fn draw_main_menu() {
    clear_background(DARKPURPLE);
    draw_text("MAIN MENU", 20.0, 40.0, 40.0, WHITE);
    draw_text("[Esc] close window", 20.0, 60.0, 20.0, WHITE);
    draw_text("[1] start game", 20.0, 80.0, 20.0, WHITE);
}

fn draw_session(session: &GameSession) {
    match session.state() {
        SessionState::Playing => {
            clear_background(BLACK);
            draw_grid(session.world().terrain_grid());
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_text("PLAYING", 20.0, 40.0, 40.0, WHITE);
            draw_text("[Esc] pause game", 20.0, 60.0, 20.0, WHITE);
            draw_text("[2] enter game over state", 20.0, 80.0, 20.0, WHITE);
        }
        SessionState::Paused => {
            clear_background(BLACK);
            draw_grid(session.world().terrain_grid());
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::new(0.0, 0.0, 0.0, 0.5),
            );
            draw_text("PAUSED", 20.0, 40.0, 40.0, WHITE);
            draw_text("[Esc] exit to main menu", 20.0, 60.0, 20.0, WHITE);
            draw_text("[1] resume game", 20.0, 80.0, 20.0, WHITE);
        }
        SessionState::GameOver => {
            clear_background(GREEN);
            draw_text("GAME OVER", 20.0, 40.0, 40.0, WHITE);
            draw_text("[Esc] exit to main menu", 20.0, 60.0, 20.0, WHITE);
        }
    }
}

/// Draws every tile of the grid, scaled to fit and centered in the map screen area.
fn draw_grid(grid: &TerrainGrid) {
    let transform = WorldTransform::fit(grid, map_area());
    let size = transform.pixels_per_tile();

    for row in 0..grid.height() {
        for column in 0..grid.width() {
            let tile_position = TilePosition { column, row };
            if let Some(&tile) = grid.get(tile_position)
                && let Some(corner) = transform.tile_to_canvas(tile_position)
            {
                let corner = corner.as_vec2();
                draw_rectangle(corner.x, corner.y, size, size, tile_color(tile));
            }
        }
    }
}
