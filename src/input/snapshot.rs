use macroquad::input::KeyCode;
use std::collections::HashSet;

use macroquad::input::get_keys_pressed;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum PhysicalInput {
    Keyboard(KeyCode),
}

/// Physical inputs captured for a single frame.
pub(super) struct InputSnapshot {
    pressed: HashSet<PhysicalInput>,
}

impl InputSnapshot {
    pub(super) fn new(captured_inputs: HashSet<PhysicalInput>) -> Self {
        Self {
            pressed: captured_inputs,
        }
    }

    pub(super) fn is_pressed(&self, input: PhysicalInput) -> bool {
        HashSet::contains(&self.pressed, &input)
    }
}

pub(super) fn capture() -> InputSnapshot {
    InputSnapshot::new(
        get_keys_pressed()
            .into_iter()
            .map(PhysicalInput::Keyboard)
            .collect(),
    )
}
