//! Application state and lifecycle management.
//!
//! Coordinates session ownership and routes actions and simulation updates
//! independently of input devices and rendering.

use crate::session::{GameSession, SessionActionResult};

/// Owns the application state and coordinates the session lifecycle.
pub struct App {
    state: AppState,
}

/// Application state and associated session ownership.
pub enum AppState {
    /// No active game session.
    MainMenu,
    /// Owns an existing game session.
    InGame(GameSession),
    /// Terminal state in which no further actions are accepted.
    Exiting,
}

/// Semantic actions whose validity depends on the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl App {
    /// Creates an application in the main menu, without a session.
    pub fn new() -> Self {
        App {
            state: AppState::MainMenu,
        }
    }

    /// Returns whether the application should continue running.
    pub fn is_running(&self) -> bool {
        !matches!(self.state, AppState::Exiting)
    }

    /// Returns the current application state.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Processes an action according to the current application state.
    ///
    /// Coordinates application transitions and delegates session-specific
    /// behavior to the active session.
    ///
    /// Returns `true` if handled, or `false` without changing state if the
    /// action is not accepted.
    pub fn handle_action(&mut self, action: Action) -> bool {
        match &mut self.state {
            AppState::MainMenu => match action {
                Action::StartGame => {
                    self.state = AppState::InGame(GameSession::new());
                    true
                }
                Action::QuitGame => {
                    self.state = AppState::Exiting;
                    true
                }
                _ => false,
            },
            AppState::InGame(session) => match session.handle_action(action) {
                SessionActionResult::Handled => true,
                SessionActionResult::Ignored => false,
                SessionActionResult::ExitToMenu => {
                    self.state = AppState::MainMenu;
                    true
                }
            },
            AppState::Exiting => false,
        }
    }

    /// Processes a simulation tick of the given duration in seconds.
    ///
    /// Does nothing without an active session. The session controls whether
    /// gameplay advances.
    pub fn update(&mut self, tick_duration: f32) {
        if let AppState::InGame(session) = &mut self.state {
            session.update(tick_duration);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionState;

    fn assert_session_state(app: &App, expected: SessionState) {
        match app.state() {
            AppState::InGame(session) => {
                assert_eq!(session.state(), &expected);
            }
            _ => panic!("Expected an active game session"),
        }
    }

    #[test]
    fn new_app_starts_in_main_menu() {
        let app = App::new();

        assert!(matches!(app.state(), AppState::MainMenu));
        assert!(app.is_running());
    }

    #[test]
    fn game_session_lifecycle() {
        let mut app = App::new();

        assert!(app.handle_action(Action::StartGame));
        assert_session_state(&app, SessionState::Playing);

        assert!(app.handle_action(Action::Pause));
        assert_session_state(&app, SessionState::Paused);

        assert!(app.handle_action(Action::Resume));
        assert_session_state(&app, SessionState::Playing);

        assert!(app.handle_action(Action::GameOver));
        assert_session_state(&app, SessionState::GameOver);

        assert!(app.handle_action(Action::ExitToMenu));
        assert!(matches!(app.state(), AppState::MainMenu));
    }

    #[test]
    fn starting_again_creates_fresh_session() {
        let mut app = App::new();

        assert!(app.handle_action(Action::StartGame));
        assert!(app.handle_action(Action::Pause));
        assert!(app.handle_action(Action::ExitToMenu));

        assert!(matches!(app.state(), AppState::MainMenu));

        assert!(app.handle_action(Action::StartGame));
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn invalid_actions_preserve_state() {
        let mut app = App::new();

        assert!(!app.handle_action(Action::Pause));
        assert!(matches!(app.state(), AppState::MainMenu));

        assert!(app.handle_action(Action::StartGame));

        assert!(!app.handle_action(Action::StartGame));
        assert!(!app.handle_action(Action::ExitToMenu));
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn exiting_is_terminal() {
        let mut app = App::new();

        assert!(app.handle_action(Action::QuitGame));
        assert!(!app.is_running());

        let actions = [
            Action::StartGame,
            Action::Pause,
            Action::Resume,
            Action::GameOver,
            Action::ExitToMenu,
            Action::QuitGame,
        ];

        for action in actions {
            assert!(!app.handle_action(action));
            assert!(matches!(app.state(), AppState::Exiting));
        }
    }
}
