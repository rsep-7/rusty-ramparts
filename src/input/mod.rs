//! Context-based input mapping, independent of action execution.

pub use self::bindings::InputBindings;
use self::{context::active_contexts, resolver::resolve, snapshot::capture};
use crate::{action::Action, app::AppState};
use macroquad::math::Vec2;

mod bindings;
mod context;
mod resolver;
mod snapshot;

/// Contains the frame's actions and cursor position, in screen pixels.
pub struct FrameInput {
    pub actions: Vec<Action>,
    pub cursor: Vec2,
}

/// Resolves the current frame's input against the active contexts.
pub fn process_input(app_state: &AppState, keybindings: &InputBindings) -> FrameInput {
    let snapshot = capture();
    let contexts = active_contexts(app_state);
    FrameInput {
        actions: resolve(&snapshot, contexts, keybindings),
        cursor: snapshot.cursor(),
    }
}
