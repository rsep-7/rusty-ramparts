//! Renders the current state using Macroquad without modifying it and resolves what lies beneath the cursor.

mod assets;
mod transformation;

pub use assets::Assets;

use crate::{
    app::{App, AppState},
    canvas::{CANVAS_HEIGHT, CANVAS_WIDTH, new_camera},
    debug_overlay::{self, FrameStats},
    render::transformation::WorldTransform,
    session::{GameSession, SessionState},
    world::{
        Barricade, BuildingKind, Enemy, PlacementError, TilePosition, Tower,
        TowerType::*,
        World,
        terrain::{TerrainGrid, Tile},
    },
};
use macroquad::prelude::*;

/// Height of the HUD bar at the bottom of the screen, in pixels.
const HUD_HEIGHT: f32 = 144.0;

/// Fill color for the hovered tile highlight.
const HOVER_FILL: Color = Color::new(1.0, 1.0, 1.0, 0.2);
const PLACEABLE_HOVER_FILL: Color = Color::new(0.3, 0.85, 0.4, 0.2);
const NOT_PLACEABLE_HOVER_FILL: Color = Color::new(0.9, 0.25, 0.25, 0.2);
/// Outline color for the hovered tile highlight.
const HOVER_OUTLINE: Color = Color::new(1.0, 1.0, 1.0, 0.8);
const PLACEABLE_HOVER_OUTLINE: Color = Color::new(0.3, 0.85, 0.4, 0.8);
const NOT_PLACEABLE_HOVER_OUTLINE: Color = Color::new(0.9, 0.25, 0.25, 0.8);

const HOVER_LABEL_FONT_SIZE: f32 = 16.0;

/// Placeholder color for enemies.
const ENEMY_COLOR: Color = RED;
/// Enemy radius as a fraction of the tile size.
const ENEMY_RADIUS_FACTOR: f32 = 0.3;

/// Placeholder colors used to draw buildings.
const BARRICADE_COLOR: Color = Color::new(0.55, 0.38, 0.20, 1.0);
const ARCHER_COLOR: Color = Color::new(0.86, 0.64, 0.23, 1.0);
const FLAME_COLOR: Color = Color::new(0.84, 0.12, 0.19, 1.0);
const FROST_COLOR: Color = Color::new(0.19, 0.40, 0.67, 1.0);
const WIZARD_COLOR: Color = Color::new(0.44, 0.19, 0.56, 1.0);

/// Side length of the building placeholder relative to the tile size.
const BUILDING_PLACEHOLDER_SCALE: f32 = 0.6;

/// What lies beneath the cursor and can be interacted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorTarget {
    Tile(TilePosition),
}

/// Returns what lies beneath the cursor, or `None`, if there is no target.
pub fn cursor_target(grid: &TerrainGrid, cursor: Vec2) -> Option<CursorTarget> {
    let transform = world_transform(grid);
    transform.cursor_tile(cursor).map(CursorTarget::Tile)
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

/// Returns `ORANGE` if `building_kind` is the `selected_building`, otherwise `WHITE`.
fn building_button_color(
    selected_building: Option<BuildingKind>,
    building_kind: BuildingKind,
) -> Color {
    if selected_building == Some(building_kind) {
        ORANGE
    } else {
        WHITE
    }
}

/// Returns the placeholder `Color` of the given `BuildingKind`.
fn building_color(building_kind: BuildingKind) -> Color {
    match building_kind {
        BuildingKind::Barricade => BARRICADE_COLOR,
        BuildingKind::Tower(Archer) => ARCHER_COLOR,
        BuildingKind::Tower(Flame) => FLAME_COLOR,
        BuildingKind::Tower(Frost) => FROST_COLOR,
        BuildingKind::Tower(Wizard) => WIZARD_COLOR,
    }
}

/// Returns the canvas area that is reserved for the map.
fn map_area() -> Rect {
    Rect::new(0.0, 0.0, CANVAS_WIDTH, CANVAS_HEIGHT - HUD_HEIGHT)
}

/// Returns the canvas area that is reserved for the HUD.
fn hud_area() -> Rect {
    Rect::new(0.0, CANVAS_HEIGHT - HUD_HEIGHT, CANVAS_WIDTH, HUD_HEIGHT)
}

/// Returns the `WorldTransform` that is used to draw the grid and map area.
fn world_transform(grid: &TerrainGrid) -> WorldTransform {
    WorldTransform::fit(grid, map_area())
}

/// Returns the display name of the given `building_kind`.
fn building_name(building_kind: BuildingKind) -> &'static str {
    match building_kind {
        BuildingKind::Barricade => "Barricade",
        BuildingKind::Tower(Archer) => "Archer Tower",
        BuildingKind::Tower(Flame) => "Flame Tower",
        BuildingKind::Tower(Frost) => "Frost Tower",
        BuildingKind::Tower(Wizard) => "Wizard Tower",
    }
}

/// Returns a short message explaining why the building cannot be placed.
fn placement_error_message(error: PlacementError) -> &'static str {
    match error {
        PlacementError::AlreadyOccupied => "Already occupied",
        PlacementError::InsufficientFunds => "Insufficient funds",
        PlacementError::InvalidTerrain => "Invalid terrain",
        PlacementError::OutOfBounds => "Out of bounds",
        PlacementError::PathBlocked => "Path cannot be blocked",
        PlacementError::ReservedTile => "Tile reserved",
    }
}

/// Renders the current application state without modifying gameplay data.
///
/// Does nothing when the application is exiting.
pub fn draw(
    app: &App,
    // Used by textured map rendering.
    #[expect(unused_variables)] assets: &Assets,
    frame_stats: &FrameStats,
    cursor: Vec2,
) {
    set_camera(&new_camera());
    match app.state() {
        AppState::MainMenu => draw_main_menu(),
        AppState::InGame(session) => draw_session(session, cursor),
        AppState::Exiting => return,
    }
    if app.is_debug_overlay_visible() {
        debug_overlay::draw(app.state(), frame_stats, cursor);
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
    let world = session.world();
    let grid = world.terrain_grid();
    let transform = world_transform(grid);

    match session.state() {
        SessionState::Playing => {
            clear_background(BLACK);
            draw_grid(grid, &transform);
            draw_enemies(world, &transform);
            draw_buildings(world, &transform);
            draw_hovered_tile(cursor, &transform, world, session.selected_building());
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_building_menu(session.selected_building(), world);
            draw_gold_stash(world);
            draw_text("PLAYING", 20.0, 40.0, 40.0, WHITE);
            draw_text("[Esc] pause game", 20.0, 60.0, 20.0, WHITE);
            draw_text("[2] enter game over state", 20.0, 80.0, 20.0, WHITE);
            draw_text("[RightClick] deselect building", 20.0, 100.0, 20.0, WHITE);
            draw_text(
                "[D] remove building beneath cursor",
                20.0,
                120.0,
                20.0,
                WHITE,
            );
        }
        SessionState::Paused => {
            clear_background(BLACK);
            draw_grid(grid, &transform);
            draw_enemies(world, &transform);
            draw_buildings(world, &transform);
            let hud = hud_area();
            draw_rectangle(hud.x, hud.y, hud.w, hud.h, GRAY);
            draw_building_menu(session.selected_building(), world);
            draw_gold_stash(world);
            draw_rectangle(
                0.0,
                0.0,
                CANVAS_WIDTH,
                CANVAS_HEIGHT,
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

/// Draws every tile of the grid, scaled to fit and centered in the map area.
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

/// Draws every active enemy as a placeholder circle at its current position.
fn draw_enemies(world: &World, transform: &WorldTransform) {
    let radius = transform.pixels_per_tile() * ENEMY_RADIUS_FACTOR;

    for (_, enemy) in world.entities().iter::<Enemy>() {
        if let Some(center) = transform.world_to_canvas(enemy.position()) {
            let center = center.as_vec2();
            draw_circle(center.x, center.y, radius, ENEMY_COLOR);
        }
    }
}

/// Highlights the tile beneath the cursor.
/// With a selected building, also previews it and shows its costs or why it cannot be placed.
fn draw_hovered_tile(
    cursor: Vec2,
    transform: &WorldTransform,
    world: &World,
    selected_building: Option<BuildingKind>,
) {
    let size = transform.pixels_per_tile();

    if let Some(cursor_tile) = transform.cursor_tile(cursor)
        && let Some(cursor_canvas_corner) = transform.tile_to_canvas(cursor_tile)
    {
        let corner = cursor_canvas_corner.as_vec2();
        let (outline_color, fill_color, label) = match selected_building {
            Some(building_kind) => {
                let ghost_color = Color {
                    a: 0.6,
                    ..building_color(building_kind)
                };
                draw_building_placeholder(cursor_tile, ghost_color, transform);
                match world.check_placement(cursor_tile, building_kind) {
                    Ok(()) => {
                        let name = building_name(building_kind);
                        let cost = world.building_cost(building_kind);
                        let label = Some(format!("{name} | {cost}g"));
                        (PLACEABLE_HOVER_OUTLINE, PLACEABLE_HOVER_FILL, label)
                    }
                    Err(error) => {
                        let label = Some(placement_error_message(error).to_string());
                        (NOT_PLACEABLE_HOVER_OUTLINE, NOT_PLACEABLE_HOVER_FILL, label)
                    }
                }
            }
            None => (HOVER_OUTLINE, HOVER_FILL, None),
        };
        draw_rectangle(corner.x, corner.y, size, size, fill_color);
        draw_rectangle_lines(corner.x, corner.y, size, size, 3.0, outline_color);
        if let Some(label) = label {
            let label_width = measure_text(&label, None, HOVER_LABEL_FONT_SIZE as u16, 1.0).width;
            let label_x = if corner.x + size * 1.1 + label_width > CANVAS_WIDTH {
                corner.x - size * 0.1 - label_width
            } else {
                corner.x + size * 1.1
            };
            draw_text(
                label,
                label_x,
                corner.y + 12.0,
                HOVER_LABEL_FONT_SIZE,
                outline_color,
            );
        }
    }
}

/// Draws the building hotkeys and the current costs in the HUD, highlighting the selected building.
fn draw_building_menu(selected_building: Option<BuildingKind>, world: &World) {
    let buildings = [
        (BuildingKind::Barricade, "[Q] Barricade"),
        (BuildingKind::Tower(Archer), "[W] Archer"),
        (BuildingKind::Tower(Flame), "[E] Flame"),
        (BuildingKind::Tower(Frost), "[R] Frost"),
        (BuildingKind::Tower(Wizard), "[T] Wizard"),
    ];
    let hud_area = hud_area();
    for (i, (building_kind, text)) in buildings.iter().enumerate() {
        let cost = world.building_cost(*building_kind);
        draw_text(
            format!("{text} | {cost}g"),
            hud_area.x + 250.0,
            hud_area.y + i as f32 * 20.0 + 20.0,
            16.0,
            building_button_color(selected_building, *building_kind),
        );
    }
}

/// Draws the current amount of gold in the HUD.
fn draw_gold_stash(world: &World) {
    let hud_area = hud_area();
    draw_text(
        format!("Gold: {}", world.gold_stash().amount()),
        hud_area.x + 450.0,
        hud_area.y + 20.0,
        16.0,
        WHITE,
    );
}

/// Draws a placeholder for every placed tower and barricade.
fn draw_buildings(world: &World, transform: &WorldTransform) {
    for (_, tower) in world.entities().iter::<Tower>() {
        draw_building_placeholder(
            tower.position(),
            building_color(BuildingKind::Tower(tower.tower_type())),
            transform,
        );
    }
    for (_, barricade) in world.entities().iter::<Barricade>() {
        draw_building_placeholder(
            barricade.position(),
            building_color(BuildingKind::Barricade),
            transform,
        );
    }
}

/// Draws a centered colored square as a placeholder for the building on the tile.
fn draw_building_placeholder(tile: TilePosition, color: Color, transform: &WorldTransform) {
    let tile_size = transform.pixels_per_tile();
    let scaled_size = tile_size * BUILDING_PLACEHOLDER_SCALE;
    if let Some(canvas_position) = transform.tile_to_canvas(tile) {
        let tile_corner = canvas_position.as_vec2();
        let placeholder_corner = tile_corner + (tile_size - scaled_size) / 2.0;
        draw_rectangle(
            placeholder_corner.x,
            placeholder_corner.y,
            scaled_size,
            scaled_size,
            color,
        );
    }
}
