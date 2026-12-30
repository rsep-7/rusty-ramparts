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
    fn simulation_advances_only_while_playing() {
        let start = TilePosition { column: 0, row: 0 };
        let flag = TilePosition { column: 4, row: 0 };
        let mut world = World::with_flag(TerrainGrid::new(5, 1, Tile::Grass), flag).unwrap();
        let speed = MovementSpeed::new(2.0).unwrap();
        let enemy = world.spawn_enemy(start, Health::new(100), speed).unwrap();
        let mut session = GameSession::new(world);

        // Returns how far the enemy moves within half a second.
        let distance_moved = |session: &mut GameSession| {
            let x = |session: &GameSession| {
                let enemy = session.world().entities().get(enemy).unwrap();
                enemy.position().as_vec2().x
            };
            let before = x(session);
            for _ in 0..30 {
                session.update(1.0 / 60.0);
            }
            x(session) - before
        };

        assert!(distance_moved(&mut session) > 0.0);
        session.handle_action(Action::Pause);
        assert_eq!(distance_moved(&mut session), 0.0);
        session.handle_action(Action::Resume);
        assert!(distance_moved(&mut session) > 0.0);
        session.handle_action(Action::GameOver);
        assert_eq!(distance_moved(&mut session), 0.0);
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
