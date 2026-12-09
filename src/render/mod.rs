//! Renders the current state using Macroquad without modifying it.

mod coordinates;

use crate::{
    app::{App, AppState},
    debug_overlay::{self, FrameStats},
    session::{GameSession, SessionState},
    world::TilePosition,
    world::terrain::{TerrainGrid, Tile},
};
use macroquad::prelude::*;

/// Height of the HUD bar at the bottom of the screen, in pixels.
/// A multiple of [`TILE_SIZE`], so that the map area stays tile-aligned.
const HUD_HEIGHT: f32 = 144.0;

/// Edge length of a tile in 1x scale, in pixels.
const TILE_SIZE: f32 = 16.0;

/// Returns a placeholder color for the tile type, until the actual sprites are rendered.
fn tile_color(tile: Tile) -> Color {
    match tile {
        Tile::Grass => DARKGREEN,
        Tile::Rock => DARKGRAY,
        Tile::Swamp => DARKBROWN,
        Tile::Water => DARKBLUE,
    }
}

/// Returns the largest tile size at which the grid fits into `area`.
/// The result is always a whole multiple of [`TILE_SIZE`], and never smaller than [`TILE_SIZE`],
/// even if the grid doesn't fit at 1x.
fn tile_size(grid: &TerrainGrid, area: Rect) -> f32 {
    let scale_x = area.w / (grid.width() as f32 * TILE_SIZE);
    let scale_y = area.h / (grid.height() as f32 * TILE_SIZE);
    let scale = scale_x.min(scale_y).floor().max(1.0);
    scale * TILE_SIZE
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

/// Returns the position of the grid's top left corner,
/// so that the grid is centered in `area`.
fn grid_origin(grid: &TerrainGrid, area: Rect, tile_size: f32) -> Vec2 {
    let grid_size = vec2(
        grid.width() as f32 * tile_size,
        grid.height() as f32 * tile_size,
    );
    area.center() - grid_size / 2.0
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
    let area = map_area();
    let tile_size = tile_size(grid, area);
    let origin = grid_origin(grid, area, tile_size);

    for row in 0..grid.height() {
        for column in 0..grid.width() {
            if let Some(&tile) = grid.get(TilePosition { column, row }) {
                let x = origin.x + column as f32 * tile_size;
                let y = origin.y + row as f32 * tile_size;
                draw_rectangle(x, y, tile_size, tile_size, tile_color(tile));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP_AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1280.0,
        h: 576.0,
    };

    #[test]
    fn tile_size_picks_largest_fitting_scale() {
        assert_eq!(
            tile_size(&TerrainGrid::new(80, 36, Tile::Grass), MAP_AREA),
            16.0
        );
        assert_eq!(
            tile_size(&TerrainGrid::new(40, 18, Tile::Grass), MAP_AREA),
            32.0
        );
        assert_eq!(
            tile_size(&TerrainGrid::new(26, 12, Tile::Grass), MAP_AREA),
            48.0
        );
    }

    #[test]
    fn tile_size_never_drops_below_1x() {
        let grid = TerrainGrid::new(200, 100, Tile::Grass);
        assert_eq!(tile_size(&grid, MAP_AREA), TILE_SIZE);
    }

    #[test]
    fn grid_origin_centers_grid_in_area() {
        let grid = TerrainGrid::new(32, 18, Tile::Grass);
        assert_eq!(grid_origin(&grid, MAP_AREA, 32.0), vec2(128.0, 0.0));
    }
}
