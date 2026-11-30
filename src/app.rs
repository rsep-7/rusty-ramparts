//! Application state and lifecycle management.
//!
//! Coordinates session ownership and routes actions and simulation updates
//! independently of input devices and rendering.

use crate::action::{Action, ActionResult};
use crate::session::{GameSession, SessionActionResult};
use std::collections::HashSet;

/// Owns the application state and coordinates the session lifecycle.
pub struct App {
    state: AppState,
}

/// Application state.
pub enum AppState {
    /// No active game session.
    MainMenu,
    /// Owns an existing game session.
    InGame(GameSession),
    /// Terminal state in which no further actions are accepted.
    Exiting,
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
    /// Returns the outcome of the action, including any lifecycle transition.
    pub fn handle_action(&mut self, action: Action) -> ActionResult {
        match &mut self.state {
            AppState::MainMenu => match action {
                Action::StartGame => {
                    self.state = AppState::InGame(GameSession::new());
                    ActionResult::Transitioned
                }
                Action::QuitGame => {
                    self.state = AppState::Exiting;
                    ActionResult::Transitioned
                }
                _ => ActionResult::Ignored,
            },
            AppState::InGame(session) => match session.handle_action(action) {
                SessionActionResult::Handled => ActionResult::Handled,
                SessionActionResult::Ignored => ActionResult::Ignored,
                SessionActionResult::Transitioned => ActionResult::Transitioned,
                SessionActionResult::ExitToMenu => {
                    self.state = AppState::MainMenu;
                    ActionResult::Transitioned
                }
            },
            AppState::Exiting => ActionResult::Ignored,
        }
    }

    /// Processes a frame's actions in priority order, without duplicates.
    /// Stops after the first transition to avoid applying actions from the old context.
    pub fn handle_actions(&mut self, mut actions: Vec<Action>) {
        let mut seen = HashSet::new();
        actions.retain(|action| seen.insert(*action));
        actions.sort_by_key(Action::priority);
        for action in actions {
            if let ActionResult::Transitioned = self.handle_action(action) {
                break;
            }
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

        assert_eq!(
            app.handle_action(Action::StartGame),
            ActionResult::Transitioned
        );
        assert_session_state(&app, SessionState::Playing);

        assert_eq!(app.handle_action(Action::Pause), ActionResult::Transitioned);
        assert_session_state(&app, SessionState::Paused);

        assert_eq!(
            app.handle_action(Action::Resume),
            ActionResult::Transitioned
        );
        assert_session_state(&app, SessionState::Playing);

        assert_eq!(
            app.handle_action(Action::GameOver),
            ActionResult::Transitioned
        );
        assert_session_state(&app, SessionState::GameOver);

        assert_eq!(
            app.handle_action(Action::ExitToMenu),
            ActionResult::Transitioned
        );
        assert!(matches!(app.state(), AppState::MainMenu));
    }

    #[test]
    fn starting_again_creates_fresh_session() {
        let mut app = App::new();

        assert_eq!(
            app.handle_action(Action::StartGame),
            ActionResult::Transitioned
        );
        assert_eq!(app.handle_action(Action::Pause), ActionResult::Transitioned);
        assert_eq!(
            app.handle_action(Action::ExitToMenu),
            ActionResult::Transitioned
        );

        assert!(matches!(app.state(), AppState::MainMenu));

        assert_eq!(
            app.handle_action(Action::StartGame),
            ActionResult::Transitioned
        );
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn invalid_actions_preserve_state() {
        let mut app = App::new();

        assert_eq!(app.handle_action(Action::Pause), ActionResult::Ignored);
        assert!(matches!(app.state(), AppState::MainMenu));

        assert_eq!(
            app.handle_action(Action::StartGame),
            ActionResult::Transitioned
        );

        assert_eq!(app.handle_action(Action::StartGame), ActionResult::Ignored);
        assert_eq!(app.handle_action(Action::ExitToMenu), ActionResult::Ignored);
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn exiting_is_terminal() {
        let mut app = App::new();

        assert_eq!(
            app.handle_action(Action::QuitGame),
            ActionResult::Transitioned
        );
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
            assert_eq!(app.handle_action(action), ActionResult::Ignored);
            assert!(matches!(app.state(), AppState::Exiting));
        }
    }

    #[test]
    fn conflicting_actions_follow_priority_independent_of_batch_order() {
        use Action as A;

        for reverse in [false, true] {
            let ordered = |mut actions: Vec<Action>| {
                if reverse {
                    actions.reverse();
                }
                actions
            };

            let mut app = App::new();
            app.handle_actions(ordered(vec![A::StartGame, A::QuitGame]));
            assert!(matches!(app.state(), AppState::Exiting));

            let mut app = App::new();
            app.handle_action(A::StartGame);
            app.handle_actions(ordered(vec![A::GameOver, A::Pause]));
            assert_session_state(&app, SessionState::Paused);

            app.handle_actions(ordered(vec![A::ExitToMenu, A::Resume]));
            assert_session_state(&app, SessionState::Playing);
        }
    }

    #[test]
    fn batch_stops_after_context_transition() {
        use Action as A;

        let mut app = App::new();
        // Pause would become valid after StartGame, but belongs to the old batch.
        app.handle_actions(vec![A::Pause, A::StartGame]);
        assert_session_state(&app, SessionState::Playing);

        // Resume would become valid after Pause.
        app.handle_actions(vec![A::Resume, A::Pause]);
        assert_session_state(&app, SessionState::Paused);

        // GameOver would become valid after Resume.
        app.handle_actions(vec![A::GameOver, A::Resume]);
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn ignored_actions_do_not_stop_batch() {
        use Action as A;

        let mut app = App::new();
        app.handle_action(A::StartGame);
        app.handle_actions(vec![A::GameOver, A::StartGame, A::QuitGame]);
        assert_session_state(&app, SessionState::GameOver);
    }
}
