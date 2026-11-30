/// Semantic actions whose validity depends on the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Requests a return to the main menu.
    ExitToMenu,
    /// Signals the end of gameplay.
    GameOver,
    /// Requests suspension of gameplay.
    Pause,
    /// Requests application shutdown.
    QuitGame,
    /// Requests continuation of suspended gameplay.
    Resume,
    /// Requests a new game session.
    StartGame,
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
        }
    }
}

/// Outcome of an action processed by the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResult {
    /// The action was not accepted.
    Ignored,
    /// The action succeeded without invalidating the current input context.
    Handled,
    /// A transition invalidated the current input context.
    Transitioned,
}
