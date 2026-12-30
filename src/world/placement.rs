use crate::world::{
    Enemy, TilePosition, Tower, TowerKey, TowerType, World,
    entities::{BarricadeKey, BuildingId, barricade::Barricade},
    navigation::FlowField,
};
use macroquad::math::{Circle, Rect};

/// Why a building could not be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementError {
    OutOfBounds,
    AlreadyOccupied,
    InvalidTerrain,
    ReservedTile,
    PathBlocked,
    EnemyOverlap,
    InsufficientFunds,
}

/// Building types that can be selected and placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    Tower(TowerType),
    Barricade,
}

impl World {
    /// Checks placement rules and affordability without modifying the world or validating paths.
    pub(super) fn validate_tile_and_affordability(
        &self,
        position: TilePosition,
        building: BuildingKind,
    ) -> Result<(), PlacementError> {
        let tile = self
            .map
            .grid()
            .get(position)
            .ok_or(PlacementError::OutOfBounds)?;

        if position == self.map.flag() || position == self.map.portal() {
            return Err(PlacementError::ReservedTile);
        }

        if self.occupancy.get(position).is_some() {
            return Err(PlacementError::AlreadyOccupied);
        }

        let buildable = match building {
            BuildingKind::Tower(_) => tile.can_build_tower(),
            BuildingKind::Barricade => tile.can_build_barricade(),
        };

        if !buildable {
            return Err(PlacementError::InvalidTerrain);
        }

        if building == BuildingKind::Barricade
            && self
                .entities
                .iter::<Enemy>()
                .any(|(_, enemy)| enemy_overlaps_tile(enemy, position))
        {
            return Err(PlacementError::EnemyOverlap);
        }

        let cost = self.building_cost(building);
        if !self.gold_stash.can_afford(cost) {
            return Err(PlacementError::InsufficientFunds);
        }

        Ok(())
    }

    /// Computes the hypothetical flow field, rejecting placements that disconnect the portal or enemies.
    fn validate_barricade_path(
        &self,
        barricade: TilePosition,
    ) -> Result<FlowField, PlacementError> {
        let flow_field = self
            .navigation
            .compute_flow_field(Some(barricade))
            .ok_or(PlacementError::PathBlocked)?;

        if !flow_field.is_reachable(self.portal()) {
            return Err(PlacementError::PathBlocked);
        }

        for (_, enemy) in self.entities.iter::<Enemy>() {
            let enemy_position = enemy
                .position()
                .to_tile_position()
                .expect("Enemy position must be convertible to a tile position");
            if !flow_field.is_reachable(enemy_position) {
                return Err(PlacementError::PathBlocked);
            }
        }
        Ok(flow_field)
    }

    /// Checks whether the building can be placed on the given tile.
    ///
    /// Unlike `validate_tile_and_affordability`, this also checks that a barricade keeps the required path passable.
    pub fn check_placement(
        &self,
        tile_position: TilePosition,
        building_kind: BuildingKind,
    ) -> Result<(), PlacementError> {
        self.validate_tile_and_affordability(tile_position, building_kind)?;
        if building_kind == BuildingKind::Barricade {
            self.validate_barricade_path(tile_position)?;
        }
        Ok(())
    }

    /// Places an affordable barricade if all required paths remain reachable, pays its cost and returns its key.
    pub fn place_barricade(
        &mut self,
        position: TilePosition,
    ) -> Result<BarricadeKey, PlacementError> {
        let cost = self.building_cost(BuildingKind::Barricade);
        self.validate_tile_and_affordability(position, BuildingKind::Barricade)?;
        let new_flow_field = self.validate_barricade_path(position)?;

        let barricade_key = self.entities.insert(Barricade::new(position));
        self.occupancy
            .occupy(position, barricade_key.into())
            .expect("Validated barricade position must be available");

        self.rebuild_obstacles();
        self.navigation.set_flow_field(new_flow_field);

        self.gold_stash
            .spend(cost)
            .expect("Validated barricade placement must be affordable");
        Ok(barricade_key)
    }

    /// Removes a barricade and updates navigation, or returns `None` if the key is invalid.
    pub fn remove_barricade(&mut self, key: BarricadeKey) -> Option<Barricade> {
        let barricade = self.entities.remove(key)?;
        assert_eq!(
            self.occupancy
                .release(barricade.position())
                .expect("Removed barricade must occupy its recorded tile"),
            key.into(),
            "Occupancy entry must match the removed barricade key"
        );
        self.rebuild_obstacles();
        let new_flow_field = self
            .navigation
            .compute_flow_field(None)
            .expect("Removing a barricade must preserve a valid flow field");
        self.navigation.set_flow_field(new_flow_field);
        Some(barricade)
    }

    /// Places a tower on a valid, unoccupied, affordable tile, pays its cost and returns its key.
    pub fn place_tower(
        &mut self,
        tile_position: TilePosition,
        tower_type: TowerType,
    ) -> Result<TowerKey, PlacementError> {
        self.validate_tile_and_affordability(tile_position, BuildingKind::Tower(tower_type))?;
        let tower_key = self.entities.insert(Tower::new(tile_position, tower_type));
        self.occupancy
            .occupy(tile_position, tower_key.into())
            .expect("Validated tower position must be available");
        self.gold_stash
            .spend(self.building_cost(BuildingKind::Tower(tower_type)))
            .expect("Validated tower placement must be affordable");
        Ok(tower_key)
    }

    /// Removes a tower and releases its tile, or returns `None` if the key is invalid.
    pub fn remove_tower(&mut self, key: TowerKey) -> Option<Tower> {
        let tower = self.entities.remove(key)?;
        assert_eq!(
            self.occupancy
                .release(tower.position())
                .expect("Removed tower must occupy its recorded tile"),
            key.into(),
            "Occupancy entry must match the removed tower key"
        );
        Some(tower)
    }

    /// Removes the building on the given `tile_position` and returns its kind, or `None` if it's empty or out of bounds.
    pub fn remove_building(&mut self, tile_position: TilePosition) -> Option<BuildingKind> {
        match self.occupancy.get(tile_position) {
            Some(BuildingId::Tower(tower_key)) => {
                let tower = self.remove_tower(tower_key)?;
                Some(BuildingKind::Tower(tower.tower_type()))
            }
            Some(BuildingId::Barricade(barricade_key)) => {
                self.remove_barricade(barricade_key)?;
                Some(BuildingKind::Barricade)
            }
            None => None,
        }
    }
}

fn enemy_overlaps_tile(enemy: &Enemy, tile: TilePosition) -> bool {
    let enemy_vec = enemy.position().as_vec2();
    let enemy_circle = Circle::new(enemy_vec.x, enemy_vec.y, enemy.radius());
    let tile_rect = Rect::new(tile.column as f32, tile.row as f32, 1.0, 1.0);
    enemy_circle.overlaps_rect(&tile_rect)
}
