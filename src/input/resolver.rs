use super::{
    bindings::{Binding, InputBindings, Trigger},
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
    input_bindings: &InputBindings,
) -> Vec<Action> {
    let mut actions = vec![];
    let mut consumed = HashSet::new();

    for context in contexts {
        let start = actions.len();
        for binding in input_bindings.bindings_for(*context) {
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
    use macroquad::{input::MouseButton, math::Vec2};

    #[test]
    fn mouse_click_resolves_to_bound_action() {
        let pressed = HashSet::from([PhysicalInput::Mouse(MouseButton::Left)]);
        let snapshot = InputSnapshot::new(pressed, Vec2::ZERO);
        let contexts = &[Context::MainMenu, Context::Global];
        let input_bindings = InputBindings::default();
        assert_eq!(
            resolve(&snapshot, contexts, &input_bindings),
            vec![Action::StartGame]
        );
    }
}
