//! Keyboard input handling and action mapping.
//!
//! Maps physical keybindings to semantic actions and provides
//! action candidates without evaluating their validity
//! in the current game state.

use crate::game::Action;
use macroquad::prelude::*;

/// Returns the key associated with the given action.
///
/// Displayed input hints must remain consistent with these bindings.
pub fn action_to_key(action: Action) -> KeyCode {
    match action {
        Action::ExitToMenu => KeyCode::Escape,
        Action::GameOver => KeyCode::Key2,
        Action::Pause => KeyCode::Escape,
        Action::QuitGame => KeyCode::Escape,
        Action::Resume => KeyCode::Key1,
        Action::StartGame => KeyCode::Key1,
    }
}

/// Returns whether the key associated with the action was pressed this
/// frame.
pub fn is_action_pressed(action: Action) -> bool {
    is_key_pressed(action_to_key(action))
}

/// Returns triggered action candidates in priority order.
///
/// Multiple actions may share a binding. The caller determines which
/// candidates are valid in the current state.
pub fn process_input() -> impl Iterator<Item = Action> {
    [
        Action::QuitGame,
        Action::StartGame,
        Action::Pause,
        Action::Resume,
        Action::GameOver,
        Action::ExitToMenu,
    ]
    .into_iter()
    .filter(|action| is_action_pressed(*action))
}
