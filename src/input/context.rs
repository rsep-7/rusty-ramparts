use crate::{app::AppState, session::SessionState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Context {
    Global,
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

/// Derives active contexts from game state, highest priority first.
/// `Global` is active in every state, with the lowest priority.
pub(super) fn active_contexts(app_state: &AppState) -> &'static [Context] {
    match app_state {
        AppState::MainMenu => &[Context::MainMenu, Context::Global],
        AppState::InGame(session) => match session.state() {
            SessionState::Playing => &[Context::Playing, Context::Global],
            SessionState::Paused => &[Context::Paused, Context::Global],
            SessionState::GameOver => &[Context::GameOver, Context::Global],
        },
        AppState::Exiting => &[],
    }
}
