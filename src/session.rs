//! Session lifecycle and gameplay simulation, independent of the application lifecycle.

use crate::world::BuildingKind;
use crate::{action::Action, world::World};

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
    /// The action succeeded without a context-changing transition.
    Handled,
    /// The session changed state, invalidating the current input context.
    Transitioned,
    /// Requests a return to the main menu; the session remains unchanged.
    ExitToMenu,
}

pub struct GameSession {
    state: SessionState,
    world: World,
    /// The building that `Action::Place` builds, if any is selected.
    selected_building: Option<BuildingKind>,
}

impl GameSession {
    /// Creates a fresh session in the playing state.
    pub fn new(world: World) -> Self {
        GameSession {
            state: SessionState::Playing,
            world,
            selected_building: None,
        }
    }

    pub fn state(&self) -> &SessionState {
        &self.state
    }

    /// Returns the game world of this session.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Returns the [`BuildingKind`] that is currently selected for building, if any.
    pub fn selected_building(&self) -> Option<BuildingKind> {
        self.selected_building
    }

    /// Handles session actions, leaving application transitions to the caller.
    pub fn handle_action(&mut self, action: Action) -> SessionActionResult {
        match (&self.state, action) {
            (SessionState::Playing, Action::Pause) => {
                self.state = SessionState::Paused;
                SessionActionResult::Transitioned
            }
            (SessionState::Playing, Action::GameOver) => {
                self.state = SessionState::GameOver;
                SessionActionResult::Transitioned
            }
            (SessionState::Playing, Action::Select(building_kind)) => {
                self.selected_building = Some(building_kind);
                SessionActionResult::Handled
            }
            (SessionState::Playing, Action::Deselect) => {
                self.selected_building = None;
                SessionActionResult::Handled
            }
            (SessionState::Playing, Action::Place(tile_position)) => {
                let was_placed = match self.selected_building {
                    Some(BuildingKind::Barricade) => {
                        self.world.place_barricade(tile_position).is_ok()
                    }
                    Some(BuildingKind::Tower(tower_type)) => {
                        self.world.place_tower(tile_position, tower_type).is_ok()
                    }
                    None => false,
                };
                if was_placed {
                    SessionActionResult::Handled
                } else {
                    SessionActionResult::Ignored
                }
            }
            (SessionState::Playing, Action::Remove(tile_position)) => {
                if self.world.remove_building(tile_position).is_some() {
                    SessionActionResult::Handled
                } else {
                    SessionActionResult::Ignored
                }
            }
            (SessionState::Paused, Action::Resume) => {
                self.state = SessionState::Playing;
                SessionActionResult::Transitioned
            }
            (SessionState::Paused, Action::ExitToMenu)
            | (SessionState::GameOver, Action::ExitToMenu) => SessionActionResult::ExitToMenu,
            _ => SessionActionResult::Ignored,
        }
    }

    /// Advances gameplay only while playing (tick duration in seconds).
    pub fn update(&mut self, tick_duration: f32) {
        if matches!(self.state, SessionState::Playing) {
            self.world.update(tick_duration);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        Health, MovementSpeed, TilePosition,
        terrain::{TerrainGrid, Tile},
    };

    #[test]
    fn new_session_starts_playing() {
        let session = GameSession::new(
            World::with_flag(
                TerrainGrid::new(3, 2, Tile::Grass),
                TilePosition { column: 2, row: 1 },
            )
            .unwrap(),
        );

        assert_eq!(session.state(), &SessionState::Playing);
        assert_eq!(session.world().terrain_grid().width(), 3);
        assert_eq!(session.world().terrain_grid().height(), 2);
    }

    #[test]
    fn simulation_advances_only_while_playing() {
        let mut world = World::with_flag(
            TerrainGrid::new(5, 1, Tile::Grass),
            TilePosition { column: 4, row: 0 },
        )
        .unwrap();
        let key = world
            .spawn_enemy(
                TilePosition { column: 0, row: 0 },
                Health::new(100),
                MovementSpeed::new(2.0).unwrap(),
            )
            .unwrap();
        let mut session = GameSession::new(world);
        let position = |session: &GameSession| {
            session
                .world()
                .entities()
                .get(key)
                .unwrap()
                .position()
                .as_vec2()
        };

        assert_eq!(
            position(&session),
            TilePosition { column: 0, row: 0 }.center().as_vec2()
        );
        session.update(0.5);
        let moved = position(&session);
        assert_eq!(moved, macroquad::math::Vec2::new(1.5, 0.5));

        session.handle_action(Action::Pause);
        session.update(0.5);
        assert_eq!(position(&session), moved);

        session.handle_action(Action::Resume);
        session.update(0.5);
        let resumed = position(&session);
        assert_eq!(resumed, macroquad::math::Vec2::new(2.5, 0.5));

        session.handle_action(Action::GameOver);
        session.update(0.5);
        assert_eq!(position(&session), resumed);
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
            (S::Playing, A::Pause, S::Paused, R::Transitioned),
            (S::Playing, A::Resume, S::Playing, R::Ignored),
            (S::Playing, A::GameOver, S::GameOver, R::Transitioned),
            (S::Playing, A::ExitToMenu, S::Playing, R::Ignored),
            (S::Playing, A::QuitGame, S::Playing, R::Ignored),
            // Paused
            (S::Paused, A::StartGame, S::Paused, R::Ignored),
            (S::Paused, A::Pause, S::Paused, R::Ignored),
            (S::Paused, A::Resume, S::Playing, R::Transitioned),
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

            let mut session = GameSession {
                state: initial,
                world: World::with_flag(
                    TerrainGrid::new(3, 2, Tile::Grass),
                    TilePosition { column: 2, row: 1 },
                )
                .unwrap(),
                selected_building: None,
            };

            let result = session.handle_action(action);

            assert_eq!(result, expected_result, "{context}");
            assert_eq!(session.state(), &expected_state, "{context}");
        }
    }

    #[test]
    fn placing_requires_a_selected_building() {
        use crate::world::{BuildingKind, Tower, TowerType};

        let first = TilePosition { column: 0, row: 0 };
        let second = TilePosition { column: 1, row: 0 };
        let mut grid = TerrainGrid::new(3, 1, Tile::Rock);
        grid[TilePosition { column: 2, row: 0 }] = Tile::Grass;
        let world = World::with_flag(grid, TilePosition { column: 2, row: 0 }).unwrap();
        let mut session = GameSession::new(world);
        let tower_count =
            |session: &GameSession| session.world().entities().iter::<Tower>().count();

        session.handle_action(Action::Select(BuildingKind::Tower(TowerType::Archer)));
        assert_eq!(
            session.handle_action(Action::Place(first)),
            SessionActionResult::Handled
        );
        assert_eq!(tower_count(&session), 1);

        session.handle_action(Action::Deselect);
        assert_eq!(session.selected_building(), None);
        assert_eq!(
            session.handle_action(Action::Place(second)),
            SessionActionResult::Ignored
        );
        assert_eq!(tower_count(&session), 1);
    }
}
