use crate::world::{
    Enemy, TilePosition,
    navigation::steering::{fallback_waypoint, preferred_velocity},
    terrain::TerrainGrid,
};
#[cfg(test)]
pub(super) use flow_field::FlowCell;
pub(super) use flow_field::FlowField;

mod flow_field;
mod steering;
mod traversal;

/// Manages the shared flow field and enemy movement.
pub struct Navigation {
    flow_field: FlowField,
}

impl Navigation {
    /// Creates navigation for a shared destination, or returns `None` if it is invalid or blocked.
    pub fn new(
        terrain_grid: &TerrainGrid,
        destination: TilePosition,
        movement_cost: impl Fn(TilePosition) -> Option<u32>,
    ) -> Option<Self> {
        let flow_field = FlowField::compute(terrain_grid, destination, &movement_cost)?;
        Some(Self { flow_field })
    }

    /// Returns whether the given tile can reach the destination.
    pub fn is_reachable(&self, position: TilePosition) -> bool {
        self.flow_field.is_reachable(position)
    }

    #[cfg(test)]
    pub(super) fn flow_cell(&self, position: TilePosition) -> Option<FlowCell> {
        self.flow_field.get(position)
    }

    /// Installs a flow field for the updated walkable terrain.
    pub fn rebuild(&mut self, new_flow_field: FlowField) {
        self.flow_field = new_flow_field;
    }

    /// Advances all enemies towards their destination for one simulation tick.
    /// `tick_duration` must be positive and finite, in seconds.
    pub fn update_movement(
        &mut self,
        enemies: &mut [Enemy],
        terrain_grid: &TerrainGrid,
        movement_cost: impl Fn(TilePosition) -> Option<u32> + Sync,
        tick_duration: f32,
    ) {
        for enemy in enemies {
            let max_speed = enemy
                .max_speed(terrain_grid)
                .expect("Enemy must be on walkable terrain");
            let waypoint = fallback_waypoint(&self.flow_field, enemy.position(), &movement_cost);
            let velocity = preferred_velocity(enemy.position(), waypoint, max_speed, tick_duration);
            enemy.apply_velocity(velocity, tick_duration);
        }
    }
}
