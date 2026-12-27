use super::context::Context;
use super::snapshot::PhysicalInput;
use crate::action::Action;
use crate::world::BuildingKind::{Barricade, Tower};
use crate::world::TowerType::*;
use macroquad::input::MouseButton;
use macroquad::prelude::KeyCode;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Trigger {
    Pressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Binding {
    pub(super) input: PhysicalInput,
    pub(super) trigger: Trigger,
    pub(super) action: Action,
}

impl Binding {
    fn pressed(input: PhysicalInput, action: Action) -> Self {
        Self {
            input,
            trigger: Trigger::Pressed,
            action,
        }
    }
}

/// Bindings grouped by input context.
pub struct InputBindings {
    maps: HashMap<Context, Vec<Binding>>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let defaults = [
            (
                Context::MainMenu,
                vec![
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Escape), Action::QuitGame),
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Key1), Action::StartGame),
                    Binding::pressed(PhysicalInput::Mouse(MouseButton::Left), Action::StartGame),
                ],
            ),
            (
                Context::Playing,
                vec![
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Escape), Action::Pause),
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Key2), Action::GameOver),
                    Binding::pressed(
                        PhysicalInput::Mouse(MouseButton::Left),
                        Action::CursorInteract,
                    ),
                    Binding::pressed(
                        PhysicalInput::Keyboard(KeyCode::Q),
                        Action::Select(Barricade),
                    ),
                    Binding::pressed(
                        PhysicalInput::Keyboard(KeyCode::W),
                        Action::Select(Tower(Archer)),
                    ),
                    Binding::pressed(
                        PhysicalInput::Keyboard(KeyCode::E),
                        Action::Select(Tower(Flame)),
                    ),
                    Binding::pressed(
                        PhysicalInput::Keyboard(KeyCode::R),
                        Action::Select(Tower(Frost)),
                    ),
                    Binding::pressed(
                        PhysicalInput::Keyboard(KeyCode::T),
                        Action::Select(Tower(Wizard)),
                    ),
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::D), Action::CursorRemove),
                    Binding::pressed(PhysicalInput::Mouse(MouseButton::Right), Action::Deselect),
                ],
            ),
            (
                Context::Paused,
                vec![
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Escape), Action::ExitToMenu),
                    Binding::pressed(PhysicalInput::Keyboard(KeyCode::Key1), Action::Resume),
                ],
            ),
            (
                Context::GameOver,
                vec![Binding::pressed(
                    PhysicalInput::Keyboard(KeyCode::Escape),
                    Action::ExitToMenu,
                )],
            ),
            (
                Context::Global,
                vec![Binding::pressed(
                    PhysicalInput::Keyboard(KeyCode::GraveAccent),
                    Action::ToggleDebugOverlay,
                )],
            ),
        ];
        Self {
            maps: HashMap::from(defaults),
        }
    }
}

impl InputBindings {
    pub(super) fn bindings_for(&self, context: Context) -> &[Binding] {
        match self.maps.get(&context) {
            Some(bindings) => bindings.as_slice(),
            None => &[],
        }
    }
}
