//! Coordinates session ownership, actions and simulation independently of input and rendering.

use crate::action::{Action, ActionResult};
use crate::session::{GameSession, SessionActionResult};
use crate::world::{World, map::Map};
use std::collections::HashSet;

/// TODO, level chooser
const MAP_PATH: &str = "assets/maps/dev.map";

/// Owns the application state and coordinates the session lifecycle.
pub struct App {
    state: AppState,
    debug_overlay_visible: bool,
}

pub enum AppState {
    MainMenu,
    InGame(Box<GameSession>),
    /// Terminal state in which no further actions are accepted.
    Exiting,
}

impl App {
    /// Creates an application in the main menu, without a session.
    pub fn new() -> Self {
        App {
            state: AppState::MainMenu,
            debug_overlay_visible: false,
        }
    }

    pub fn is_running(&self) -> bool {
        !matches!(self.state, AppState::Exiting)
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Returns whether the debug overlay should be drawn.
    pub fn is_debug_overlay_visible(&self) -> bool {
        self.debug_overlay_visible
    }

    /// Handles application transitions and delegates session-specific actions.
    fn handle_action(&mut self, action: Action) -> ActionResult {
        // Works in every state except exiting and never changes the input context.
        if action == Action::ToggleDebugOverlay && self.is_running() {
            self.debug_overlay_visible = !self.debug_overlay_visible;
            return ActionResult::Handled;
        }

        match &mut self.state {
            AppState::MainMenu => match action {
                Action::StartGame => match Map::load(MAP_PATH) {
                    Ok(map) => {
                        let world = World::new(map);
                        self.state = AppState::InGame(Box::new(GameSession::new(world)));
                        ActionResult::Transitioned
                    }
                    Err(error) => {
                        eprintln!("error: {error}");
                        ActionResult::Ignored
                    }
                },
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

    /// Processes a frame's actions in the supplied order, without duplicates.
    /// After the first transition, only context-independent actions are applied,
    /// since the others belong to the old context.
    pub fn handle_actions(&mut self, mut actions: Vec<Action>) {
        let mut seen = HashSet::new();
        actions.retain(|action| seen.insert(*action));

        let mut transitioned = false;
        for action in actions {
            if transitioned && !action.is_context_independent() {
                continue;
            }
            if let ActionResult::Transitioned = self.handle_action(action) {
                transitioned = true;
            }
        }
    }

    /// Delegates simulation ticks (in seconds) to the active session, if any.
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
        use crate::world::{
            Enemy, Health, MovementSpeed, TilePosition,
            terrain::{TerrainGrid, Tile},
        };

        let mut world = World::with_flag(
            TerrainGrid::new(3, 1, Tile::Grass),
            TilePosition { column: 2, row: 0 },
        )
        .unwrap();
        world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap();
        let mut app = App {
            state: AppState::InGame(Box::new(GameSession::new(world))),
            debug_overlay_visible: false,
        };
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
        let AppState::InGame(session) = app.state() else {
            unreachable!("Expected an active game session");
        };
        assert!(session.world().entities().iter::<Enemy>().next().is_none());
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
    fn conflicting_actions_follow_batch_order() {
        use Action as A;

        let mut app = App::new();
        app.handle_actions(vec![A::StartGame, A::QuitGame]);
        assert_session_state(&app, SessionState::Playing);

        app.handle_actions(vec![A::GameOver, A::Pause]);
        assert_session_state(&app, SessionState::GameOver);

        let mut app = App::new();
        app.handle_actions(vec![A::QuitGame, A::StartGame]);
        assert!(matches!(app.state(), AppState::Exiting));
    }

    #[test]
    fn batch_stops_after_context_transition() {
        use Action as A;

        let mut app = App::new();
        // Pause would become valid after StartGame, but belongs to the old batch.
        app.handle_actions(vec![A::StartGame, A::Pause]);
        assert_session_state(&app, SessionState::Playing);

        // Resume would become valid after Pause.
        app.handle_actions(vec![A::Pause, A::Resume]);
        assert_session_state(&app, SessionState::Paused);

        // GameOver would become valid after Resume.
        app.handle_actions(vec![A::Resume, A::GameOver]);
        assert_session_state(&app, SessionState::Playing);
    }

    #[test]
    fn ignored_actions_do_not_stop_batch() {
        use Action as A;

        let mut app = App::new();
        app.handle_action(A::StartGame);
        app.handle_actions(vec![A::StartGame, A::QuitGame, A::GameOver]);
        assert_session_state(&app, SessionState::GameOver);
    }

    #[test]
    fn debug_overlay_toggles_in_every_state() {
        let mut app = App::new();
        assert!(!app.is_debug_overlay_visible());

        assert_eq!(
            app.handle_action(Action::ToggleDebugOverlay),
            ActionResult::Handled
        );
        assert!(app.is_debug_overlay_visible());

        app.handle_action(Action::StartGame);
        assert_eq!(
            app.handle_action(Action::ToggleDebugOverlay),
            ActionResult::Handled
        );
        assert!(!app.is_debug_overlay_visible());
        assert_session_state(&app, SessionState::Playing);
    }
}
