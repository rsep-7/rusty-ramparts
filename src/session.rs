//! Session lifecycle and gameplay simulation.
//!
//! Encapsulates session-scoped state and behavior independently of the
//! application lifecycle.

use crate::game::Action;

/// Lifecycle state of a game session.
#[derive(Debug, PartialEq, Eq)]
pub enum SessionState {
    /// Gameplay simulation may advance.
    Playing,
    /// Gameplay simulation is suspended without discarding session data.
    Paused,
    /// Gameplay has ended; session data remains available until exit.
    GameOver,
}

/// Outcome of an action delegated to a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionActionResult {
    /// The action was not accepted and the session is unchanged.
    Ignored,
    /// The action was handled entirely within the session.
    Handled,
    /// Requests a return to the main menu; the session remains unchanged.
    ExitToMenu,
}

/// Owns the state and behavior of a single game session.
pub struct GameSession {
    state: SessionState,
}

impl GameSession {
    /// Creates a fresh session in the playing state.
    pub fn new() -> Self {
        GameSession {
            state: SessionState::Playing,
        }
    }

    /// Returns the current session state.
    pub fn state(&self) -> &SessionState {
        &self.state
    }

    /// Processes an action according to the current session state.
    ///
    /// Reports whether the action was handled locally, ignored, or requires
    /// an application-level transition. Application transitions are left to
    /// the caller.
    pub fn handle_action(&mut self, action: Action) -> SessionActionResult {
        match (&self.state, action) {
            (SessionState::Playing, Action::Pause) => {
                self.state = SessionState::Paused;
                SessionActionResult::Handled
            }
            (SessionState::Playing, Action::GameOver) => {
                self.state = SessionState::GameOver;
                SessionActionResult::Handled
            }
            (SessionState::Paused, Action::Resume) => {
                self.state = SessionState::Playing;
                SessionActionResult::Handled
            }
            (SessionState::Paused, Action::ExitToMenu)
            | (SessionState::GameOver, Action::ExitToMenu) => SessionActionResult::ExitToMenu,
            _ => SessionActionResult::Ignored,
        }
    }

    /// Advances gameplay by the given simulation tick duration in seconds.
    ///
    /// Gameplay advances only while playing; paused and finished sessions
    /// retain their state.
    pub fn update(&mut self, _tick_duration: f32) {
        if matches!(self.state, SessionState::Playing) {
            // Gameplay systems will be updated here.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_session_starts_playing() {
        let session = GameSession::new();

        assert_eq!(session.state(), &SessionState::Playing);
    }

    #[test]
    fn session_transitions() {
        use Action as A;
        use SessionActionResult as R;
        use SessionState as S;

        // (initial state, action, expected state, expected result)
        let cases = [
            // Playing
            (S::Playing, A::StartGame, S::Playing, R::Ignored),
            (S::Playing, A::Pause, S::Paused, R::Handled),
            (S::Playing, A::Resume, S::Playing, R::Ignored),
            (S::Playing, A::GameOver, S::GameOver, R::Handled),
            (S::Playing, A::ExitToMenu, S::Playing, R::Ignored),
            (S::Playing, A::QuitGame, S::Playing, R::Ignored),
            // Paused
            (S::Paused, A::StartGame, S::Paused, R::Ignored),
            (S::Paused, A::Pause, S::Paused, R::Ignored),
            (S::Paused, A::Resume, S::Playing, R::Handled),
            (S::Paused, A::GameOver, S::Paused, R::Ignored),
            (S::Paused, A::ExitToMenu, S::Paused, R::ExitToMenu),
            (S::Paused, A::QuitGame, S::Paused, R::Ignored),
            // GameOver
            (S::GameOver, A::StartGame, S::GameOver, R::Ignored),
            (S::GameOver, A::Pause, S::GameOver, R::Ignored),
            (S::GameOver, A::Resume, S::GameOver, R::Ignored),
            (S::GameOver, A::GameOver, S::GameOver, R::Ignored),
            (S::GameOver, A::ExitToMenu, S::GameOver, R::ExitToMenu),
            (S::GameOver, A::QuitGame, S::GameOver, R::Ignored),
        ];

        for (initial, action, expected_state, expected_result) in cases {
            let context = format!("{initial:?} + {action:?}");

            let mut session = GameSession { state: initial };

            let result = session.handle_action(action);

            assert_eq!(result, expected_result, "{context}");
            assert_eq!(session.state(), &expected_state, "{context}");
        }
    }
}
