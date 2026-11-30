//! Context-based input mapping, independent of action execution.

pub(crate) use self::bindings::Keybindings;
use self::{context::active_contexts, resolver::resolve, snapshot::capture};
use crate::{action::Action, app::AppState};

mod bindings;
mod context;
mod resolver;
mod snapshot;

/// Resolves the current frame's input against the active contexts.
pub(crate) fn process_input(app_state: &AppState, keybindings: &Keybindings) -> Vec<Action> {
    let snapshot = capture();
    let contexts = active_contexts(app_state);
    resolve(&snapshot, contexts, keybindings)
}
