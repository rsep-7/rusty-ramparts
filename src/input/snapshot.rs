use macroquad::input::{
    KeyCode, MouseButton, get_keys_pressed, is_mouse_button_pressed, mouse_position,
};
use macroquad::math::Vec2;
use std::collections::HashSet;

use crate::canvas::window_to_canvas;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum PhysicalInput {
    Keyboard(KeyCode),
    Mouse(MouseButton),
}

/// Physical inputs captured for a single frame.
pub(super) struct InputSnapshot {
    pressed: HashSet<PhysicalInput>,
    cursor: Vec2,
}

impl InputSnapshot {
    pub(super) fn new(captured_inputs: HashSet<PhysicalInput>, cursor: Vec2) -> Self {
        Self {
            pressed: captured_inputs,
            cursor,
        }
    }

    pub(super) fn is_pressed(&self, input: PhysicalInput) -> bool {
        self.pressed.contains(&input)
    }

    pub(super) fn cursor(&self) -> Vec2 {
        self.cursor
    }
}

pub(super) fn capture() -> InputSnapshot {
    let mouse_buttons = [MouseButton::Left, MouseButton::Middle, MouseButton::Right];
    let keys = get_keys_pressed().into_iter().map(PhysicalInput::Keyboard);
    let mouse = mouse_buttons
        .into_iter()
        .filter(|&button| is_mouse_button_pressed(button))
        .map(PhysicalInput::Mouse);

    InputSnapshot::new(
        keys.chain(mouse).collect(),
        window_to_canvas(Vec2::from(mouse_position())),
    )
}
