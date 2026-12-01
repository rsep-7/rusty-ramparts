use super::{
    bindings::{Binding, Keybindings, Trigger},
    context::Context,
    snapshot::InputSnapshot,
};
use crate::action::Action;
use std::collections::HashSet;

fn is_triggered(binding: &Binding, snapshot: &InputSnapshot) -> bool {
    match binding.trigger {
        Trigger::Pressed => snapshot.is_pressed(binding.input),
    }
}

/// Resolves bindings in context priority order, sorting actions within each context.
/// Each triggered physical input is consumed at most once.
pub(super) fn resolve(
    snapshot: &InputSnapshot,
    contexts: &[Context],
    keybindings: &Keybindings,
) -> Vec<Action> {
    let mut actions = vec![];
    let mut consumed = HashSet::new();

    for context in contexts {
        let start = actions.len();
        for binding in keybindings.bindings_for(*context) {
            if is_triggered(binding, snapshot) && consumed.insert(binding.input) {
                actions.push(binding.action);
            }
        }
        actions[start..].sort_by_key(Action::priority);
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::snapshot::PhysicalInput;
    use macroquad::input::KeyCode;

    fn snapshot(keys: &[KeyCode]) -> InputSnapshot {
        InputSnapshot::new(keys.iter().copied().map(PhysicalInput::Keyboard).collect())
    }

    struct TestCase {
        name: &'static str,
        keys: &'static [KeyCode],
        contexts: &'static [Context],
        expected: &'static [Action],
    }

    #[test]
    fn resolves_input() {
        use Action as A;
        use Context as C;
        use KeyCode as K;

        let cases = [
            TestCase {
                name: "no input",
                keys: &[],
                contexts: &[C::Playing],
                expected: &[],
            },
            TestCase {
                name: "unbound key",
                keys: &[K::Space],
                contexts: &[C::Playing],
                expected: &[],
            },
            TestCase {
                name: "no active contexts",
                keys: &[K::Escape],
                contexts: &[],
                expected: &[],
            },
            TestCase {
                name: "quit from main menu",
                keys: &[K::Escape],
                contexts: &[C::MainMenu],
                expected: &[A::QuitGame],
            },
            TestCase {
                name: "start game",
                keys: &[K::Key1],
                contexts: &[C::MainMenu],
                expected: &[A::StartGame],
            },
            TestCase {
                name: "pause game",
                keys: &[K::Escape],
                contexts: &[C::Playing],
                expected: &[A::Pause],
            },
            TestCase {
                name: "game over",
                keys: &[K::Key2],
                contexts: &[C::Playing],
                expected: &[A::GameOver],
            },
            TestCase {
                name: "resume game",
                keys: &[K::Key1],
                contexts: &[C::Paused],
                expected: &[A::Resume],
            },
            TestCase {
                name: "exit paused session",
                keys: &[K::Escape],
                contexts: &[C::Paused],
                expected: &[A::ExitToMenu],
            },
            TestCase {
                name: "exit finished session",
                keys: &[K::Escape],
                contexts: &[C::GameOver],
                expected: &[A::ExitToMenu],
            },
            TestCase {
                name: "multiple distinct inputs",
                keys: &[K::Escape, K::Key2],
                contexts: &[C::Playing],
                expected: &[A::Pause, A::GameOver],
            },
            TestCase {
                name: "action priority within a context",
                keys: &[K::Escape, K::Key1],
                contexts: &[C::Paused],
                expected: &[A::Resume, A::ExitToMenu],
            },
            TestCase {
                name: "higher priority context consumes input",
                keys: &[K::Escape],
                contexts: &[C::Paused, C::Playing],
                expected: &[A::ExitToMenu],
            },
            TestCase {
                name: "reversed context priority",
                keys: &[K::Escape],
                contexts: &[C::Playing, C::Paused],
                expected: &[A::Pause],
            },
            TestCase {
                name: "unconsumed input reaches lower context",
                keys: &[K::Key2],
                contexts: &[C::Paused, C::Playing],
                expected: &[A::GameOver],
            },
            TestCase {
                name: "consumption is local to each input",
                keys: &[K::Escape, K::Key2],
                contexts: &[C::Paused, C::Playing],
                expected: &[A::ExitToMenu, A::GameOver],
            },
            TestCase {
                name: "context priority takes precedence over action priority",
                keys: &[K::Escape, K::Key1, K::Key2],
                contexts: &[C::Paused, C::Playing],
                expected: &[A::Resume, A::ExitToMenu, A::GameOver],
            },
        ];

        let keybindings = Keybindings::default();

        for case in cases {
            let actions = resolve(&snapshot(case.keys), case.contexts, &keybindings);

            assert_eq!(
                actions.as_slice(),
                case.expected,
                "Failed test case: {}",
                case.name
            );
        }
    }

    #[test]
    fn consumption_does_not_persist_between_frames() {
        let keybindings = Keybindings::default();
        let contexts = [Context::Playing];
        let input = snapshot(&[KeyCode::Escape]);

        for _ in 0..2 {
            assert_eq!(
                resolve(&input, &contexts, &keybindings),
                vec![Action::Pause],
            );
        }
    }
}
