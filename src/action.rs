use crate::world::{BuildingKind, TilePosition};

/// Semantic actions whose validity depends on the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    ExitToMenu,
    GameOver,
    Pause,
    QuitGame,
    Resume,
    StartGame,
    ToggleDebugOverlay,
    Select(BuildingKind),
    /// Interacts with whatever lies beneath the cursor (e.g. Tiles or later on, buttons).
    /// Resolved into a concrete action based on the cursor target (e.g. Place) before
    /// it reaches the app. It is never handled directly.
    CursorInteract,
    /// Places the building in `seleced_building` on the given tile.
    Place(TilePosition),
}

impl Action {
    /// Lower values are processed first, independently of keybindings.
    pub fn priority(&self) -> u8 {
        match self {
            Action::QuitGame => 0,
            Action::StartGame => 1,
            Action::Pause => 2,
            Action::Resume => 3,
            Action::GameOver => 4,
            Action::ExitToMenu => 5,
            Action::Select(_) => 6,
            Action::CursorInteract => 7,
            Action::Place(_) => 8,
            Action::ToggleDebugOverlay => 9,
        }
    }

    pub fn is_context_independent(&self) -> bool {
        matches!(self, Action::ToggleDebugOverlay)
    }
}

/// Outcome of an action processed by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResult {
    Ignored,
    /// The action succeeded without invalidating the current input context.
    Handled,
    /// A transition invalidated the current input context.
    Transitioned,
}
