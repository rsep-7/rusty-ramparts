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
    /// Selects the [`BuildingKind`] that the next `Place` action will build.
    Select(BuildingKind),
    /// Clears the selected building.
    Deselect,
    /// Interacts with whatever lies beneath the cursor.
    ///
    /// Resolved into a concrete action based on the cursor target before it reaches the app, so it is never handled directly.
    CursorInteract,
    /// Places the building in `selected_building` on the given tile.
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
            Action::Deselect => 7,
            Action::CursorInteract => 8,
            Action::Place(_) => 9,
            Action::ToggleDebugOverlay => 10,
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
