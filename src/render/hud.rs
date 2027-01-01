//! Draws the hud at the bottom of the screen.

use crate::action::Action;
use crate::canvas::{CANVAS_HEIGHT, CANVAS_WIDTH};
use crate::render::{building_color, building_name};
use crate::world::BuildingKind;
use crate::world::TowerType::*;
use crate::world::World;
use macroquad::prelude::*;

/// Height of the HUD bar at the bottom of the screen, in pixels.
pub const HUD_HEIGHT: f32 = 144.0;

/// Buildings that can be selected in the HUD, with the corresponding keybind.
const BUILDING_BUTTONS: [(BuildingKind, &str); 5] = [
    (BuildingKind::Barricade, "Q"),
    (BuildingKind::Tower(Archer), "W"),
    (BuildingKind::Tower(Flame), "E"),
    (BuildingKind::Tower(Frost), "R"),
    (BuildingKind::Tower(Wizard), "T"),
];

const HUD_BACKGROUND: Color = Color::from_hex(0x5a3824);
const BUTTON_FILL: Color = Color::from_hex(0x6f4830);
const BUTTON_BORDER: Color = Color::from_hex(0x24130c);
const BUTTON_BORDER_SELECTED: Color = Color::from_hex(0xfff6de);
const BUTTON_TOP_EDGE: Color = Color::new(1.0, 1.0, 1.0, 0.2);
const BUTTON_BOTTOM_EDGE: Color = Color::new(0.0, 0.0, 0.0, 0.2);
const BUTTON_HOVER: Color = Color::new(1.0, 1.0, 1.0, 0.1);
const PANEL_DARK: Color = Color::from_hex(0x36221a);
const PANEL_LIGHT: Color = Color::from_hex(0xead8ab);
const DARK_FONT: Color = Color::from_hex(0x3b2412);
const LIGHT_FONT: Color = Color::from_hex(0xfff6de);
const GOLD_FONT: Color = Color::from_hex(0xf6bb38);
const UNAFFORDABLE_FONT: Color = Color::from_hex(0xf0705e);

/// Draws the HUD.
pub fn draw_hud(selected_building: Option<BuildingKind>, world: &World, cursor: Option<Vec2>) {
    let hud_area = hud_area();
    draw_button(hud_area, HUD_BACKGROUND, BUTTON_BORDER, false);
    draw_stats_panel(world);
    draw_building_menu(selected_building, world, cursor);
    draw_info_panel(selected_building, world);
}

/// Draws a button for every building with its hotkey and cost, highlighting the selected one.
fn draw_building_menu(
    selected_building: Option<BuildingKind>,
    world: &World,
    cursor: Option<Vec2>,
) {
    for (i, (building_kind, keybind)) in BUILDING_BUTTONS.iter().enumerate() {
        let cost = world.building_cost(*building_kind);
        let area = building_button_area(i);
        let outline_color = if selected_building == Some(*building_kind) {
            BUTTON_BORDER_SELECTED
        } else {
            BUTTON_BORDER
        };
        let is_hovered = cursor.is_some_and(|cursor| area.contains(cursor));
        draw_button(area, BUTTON_FILL, outline_color, is_hovered);
        draw_rectangle(
            area.x + 20.0,
            area.y + 28.0,
            56.0,
            56.0,
            building_color(*building_kind),
        );
        draw_building_button_keybind(area, keybind);
        let cost_text = format!("{cost}g");
        let cost_text_width = measure_text(&cost_text, None, 20, 1.0).width;
        let cost_color = if world.gold_stash().can_afford(cost) {
            GOLD_FONT
        } else {
            UNAFFORDABLE_FONT
        };
        draw_text(
            cost_text,
            area.x + area.w / 2.0 - cost_text_width / 2.0,
            area.y + 104.0,
            20.0,
            cost_color,
        );
    }
}

/// Draws a panel displaying the current amount of gold (and later on, HP).
fn draw_stats_panel(world: &World) {
    let area = hud_panel(8.0, 160.0);
    draw_panel(area, PANEL_DARK, BUTTON_BORDER);
    draw_text(
        format!("Gold: {}", world.gold_stash().amount()),
        area.x + 16.0,
        area.y + 36.0,
        30.0,
        GOLD_FONT,
    );
}

/// Draws a panel that shows the information of the selected building. The panel is empty if none is selected.
fn draw_info_panel(selected_building: Option<BuildingKind>, world: &World) {
    let area = hud_panel(696.0, 320.0);
    let x = area.x + 16.0;
    draw_panel(area, PANEL_LIGHT, BUTTON_BORDER);
    if let Some(building_kind) = selected_building {
        draw_text(
            building_name(building_kind),
            x,
            area.y + 36.0,
            30.0,
            DARK_FONT,
        );
        let cost_text = format!("Cost: {}g", world.building_cost(building_kind));
        draw_text(cost_text, x, area.y + 64.0, 30.0, DARK_FONT);
    }
}

/// Returns the canvas area that is reserved for the HUD.
fn hud_area() -> Rect {
    Rect::new(0.0, CANVAS_HEIGHT - HUD_HEIGHT, CANVAS_WIDTH, HUD_HEIGHT)
}

/// Returns the canvas area (the `Rect`) of the building button at `index`.
fn building_button_area(index: usize) -> Rect {
    hud_panel(176.0 + index as f32 * 104.0, 96.0)
}

/// Draws a panel with a 3D edge effect that is highlighted when hovered.
fn draw_button(area: Rect, fill_color: Color, outline_color: Color, is_hovered: bool) {
    draw_panel(area, fill_color, outline_color);
    let x = area.x + 4.0;
    let width = area.w - 8.0;
    draw_rectangle(x, area.y + 4.0, width, 4.0, BUTTON_TOP_EDGE);
    draw_rectangle(x, area.y + area.h - 8.0, width, 4.0, BUTTON_BOTTOM_EDGE);
    if is_hovered {
        draw_rectangle(x, area.y + 4.0, width, area.h - 8.0, BUTTON_HOVER);
    }
}

/// Draws the keybind in a small box in the top left corner of the button.
fn draw_building_button_keybind(area: Rect, keybind: &str) {
    let size = 24.0;
    draw_rectangle(area.x, area.y, size, size, BUTTON_BORDER);
    let text_width = measure_text(keybind, None, 20, 1.0).width;
    draw_text(
        keybind,
        area.x + (size - text_width) / 2.0,
        area.y + 18.0,
        20.0,
        LIGHT_FONT,
    );
}

/// Draws a filled Rect with a border.
fn draw_panel(area: Rect, fill_color: Color, outline_color: Color) {
    draw_rectangle(area.x, area.y, area.w, area.h, fill_color);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 8.0, outline_color);
}

/// Returns the area of a full-HUD-height panel.
fn hud_panel(x: f32, width: f32) -> Rect {
    let hud = hud_area();
    Rect::new(hud.x + x, hud.y + 12.0, width, 120.0)
}

/// Returns the action of the button beneath the cursor, if any.
pub fn button_action_at(cursor: Vec2) -> Option<Action> {
    for (i, (building_kind, _)) in BUILDING_BUTTONS.iter().enumerate() {
        if building_button_area(i).contains(cursor) {
            return Some(Action::Select(*building_kind));
        }
    }
    None
}
