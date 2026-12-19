use crate::world::{
    Enemy, FlowField, TilePosition, Tower, TowerKey, TowerType, World,
    economy::{barricade_cost, tower_cost},
    entities::{barricade::Barricade, id::BarricadeKey},
};

/// Why a building could not be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementError {
    OutOfBounds,
    AlreadyOccupied,
    InvalidTerrain,
    ReservedTile,
    PathBlocked,
    InsufficientFunds,
}

/// Building type used for placement validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    Tower(TowerType),
    Barricade,
}

impl World {
    /// Checks placement rules and affordability without modifying the world or validating paths.
    pub fn validate_placement(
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

        let cost = match building {
            BuildingKind::Tower(tower_type) => tower_cost(tower_type),
            BuildingKind::Barricade => barricade_cost(self.entities.iter::<Barricade>().len()),
        };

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

    /// Places an affordable barricade if all required paths remain reachable, pays its cost and returns its key.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn place_barricade(
        &mut self,
        position: TilePosition,
    ) -> Result<BarricadeKey, PlacementError> {
        let cost = barricade_cost(self.entities.iter::<Barricade>().len());
        self.validate_placement(position, BuildingKind::Barricade)?;
        let new_flow_field = self.validate_barricade_path(position)?;

        let barricade_key = self.entities.insert(Barricade::new(position));
        self.occupancy
            .occupy(position, barricade_key.into())
            .expect("Validated barricade position must be available");

        self.replace_flow_field(new_flow_field);
        self.gold_stash
            .spend(cost)
            .expect("Validated barricade placement must be affordable");
        Ok(barricade_key)
    }

    /// Removes a barricade and updates navigation, or returns `None` if the key is invalid.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn remove_barricade(&mut self, key: BarricadeKey) -> Option<Barricade> {
        let barricade = self.entities.remove(key)?;
        assert_eq!(
            self.occupancy
                .release(barricade.position())
                .expect("Removed barricade must occupy its recorded tile"),
            key.into(),
            "Occupancy entry must match the removed barricade key"
        );
        let new_flow_field = self
            .compute_flow_field(None)
            .expect("Removing a barricade must preserve a valid flow field");
        self.replace_flow_field(new_flow_field);
        Some(barricade)
    }

    /// Places a tower on a valid, unoccupied, affordable tile, pays its cost and returns its key.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn place_tower(
        &mut self,
        tile_position: TilePosition,
        tower_type: TowerType,
    ) -> Result<TowerKey, PlacementError> {
        self.validate_placement(tile_position, BuildingKind::Tower(tower_type))?;
        let tower_key = self.entities.insert(Tower::new(tile_position, tower_type));
        self.occupancy
            .occupy(tile_position, tower_key.into())
            .expect("Validated tower position must be available");
        self.gold_stash
            .spend(tower_cost(tower_type))
            .expect("Validated tower placement must be affordable");
        Ok(tower_key)
    }

    /// Removes a tower and releases its tile, or returns `None` if the key is invalid.
    #[cfg_attr(not(test), expect(dead_code))]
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
}
