use crate::{app::AppState, session::SessionState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Context {
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

/// Derives active contexts from game state, highest priority first.
pub(super) fn active_contexts(app_state: &AppState) -> &'static [Context] {
    match app_state {
        AppState::MainMenu => &[Context::MainMenu],
        AppState::InGame(session) => match session.state() {
            SessionState::Playing => &[Context::Playing],
            SessionState::Paused => &[Context::Paused],
            SessionState::GameOver => &[Context::GameOver],
        },
        AppState::Exiting => &[],
    }
}
