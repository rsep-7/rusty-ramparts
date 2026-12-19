//! Renders the current state using Macroquad without modifying it.

mod transformation;

use crate::{
    app::{App, AppState},
    debug_overlay::{self, FrameStats},
    render::transformation::{CanvasPosition, WorldTransform},
    session::{GameSession, SessionState},
    world::{
        BuildingKind, TilePosition,
        TowerType::*,
        terrain::{TerrainGrid, Tile},
    },
};
use macroquad::prelude::*;

/// Height of the HUD bar at the bottom of the screen, in pixels.
const HUD_HEIGHT: f32 = 144.0;

/// Fill color for the hovered tile highlight.
const HOVER_FILL: Color = Color::new(1.0, 1.0, 1.0, 0.2);
/// Outline color for the hovered tile highlight.
const HOVER_OUTLINE: Color = Color::new(1.0, 1.0, 1.0, 0.8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorTarget {
    Tile(TilePosition),
}

/// Returns what lies beneath the cursor.
pub fn cursor_target(grid: &TerrainGrid, cursor: Vec2) -> Option<CursorTarget> {
    let transform = world_transform(grid);
    let canvas_position = (CanvasPosition::new(cursor.x, cursor.y))?;
    let tile_position = transform.canvas_to_tile(canvas_position)?;
    Some(CursorTarget::Tile(tile_position))
}

/// Returns a placeholder color for the tile type, until the actual sprites are rendered.
fn tile_color(tile: Tile) -> Color {
    match tile {
        Tile::Grass => DARKGREEN,
        Tile::Rock => DARKGRAY,
        Tile::Swamp => DARKBROWN,
        Tile::Water => DARKBLUE,
    }
}

/// Returns `ORANGE` if the `BuildingKind` is selected, otherwise `WHITE`.
fn building_button_color(selected_building: Option<BuildingKind>, kind: BuildingKind) -> Color {
    if selected_building == Some(kind) {
        ORANGE
    } else {
        WHITE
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

/// Returns the `WorldTransform` that is used to draw the grid and map area.
fn world_transform(grid: &TerrainGrid) -> WorldTransform {
    WorldTransform::fit(grid, map_area())
}

/// Renders the current application state without modifying gameplay data.
///
/// Does nothing when the application is exiting.
pub fn draw(app: &App, frame_stats: &FrameStats, cursor: Vec2) {
    match app.state() {
        AppState::MainMenu => draw_main_menu(),
        AppState::InGame(session) => draw_session(session, cursor),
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
    draw_text("[LeftClick] start game", 20.0, 100.0, 20.0, WHITE);
}

fn draw_session(session: &GameSession, cursor: Vec2) {
    let grid = session.world().terrain_grid();
    let transform = world_transform(grid);

    match session.state() {
        SessionState::Playing => {
            clear_background(BLACK);
            draw_grid(grid, &transform);
            draw_hovered_tile(cursor, &transform);
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_building_menu(session.selected_building());
            draw_text("PLAYING", 20.0, 40.0, 40.0, WHITE);
            draw_text("[Esc] pause game", 20.0, 60.0, 20.0, WHITE);
            draw_text("[2] enter game over state", 20.0, 80.0, 20.0, WHITE);
        }
        SessionState::Paused => {
            clear_background(BLACK);
            draw_grid(grid, &transform);
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_building_menu(session.selected_building());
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
fn draw_grid(grid: &TerrainGrid, transform: &WorldTransform) {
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

/// Highlights the tile beneath the cursor.
fn draw_hovered_tile(cursor: Vec2, transform: &WorldTransform) {
    let size = transform.pixels_per_tile();

    if let Some(cursor_canvas) = CanvasPosition::new(cursor.x, cursor.y)
        && let Some(cursor_tile) = transform.canvas_to_tile(cursor_canvas)
        && let Some(cursor_canvas_corner) = transform.tile_to_canvas(cursor_tile)
    {
        let corner = cursor_canvas_corner.as_vec2();
        draw_rectangle(corner.x, corner.y, size, size, HOVER_FILL);
        draw_rectangle_lines(corner.x, corner.y, size, size, 1.0, HOVER_OUTLINE);
    }
}

fn draw_building_menu(selected_building: Option<BuildingKind>) {
    let buildings = [
        (BuildingKind::Barricade, "[Q] Barricade"),
        (BuildingKind::Tower(Archer), "[W] Archer"),
        (BuildingKind::Tower(Flame), "[E] Flame"),
        (BuildingKind::Tower(Frost), "[R] Frost"),
        (BuildingKind::Tower(Wizard), "[T] Wizard"),
    ];
    let hud_area = hud_area();
    for (i, (building_kind, text)) in buildings.iter().enumerate() {
        draw_text(
            text,
            hud_area.x + 10.0,
            hud_area.y + i as f32 * 20.0 + 20.0,
            16.0,
            building_button_color(selected_building, *building_kind),
        );
    }
}
