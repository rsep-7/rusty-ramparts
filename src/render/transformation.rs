//! Coordinate transformations independent of window size and display scaling.

use crate::world::terrain::TerrainGrid;
use crate::world::{TilePosition, WorldPosition};
use macroquad::math::{Rect, Vec2, vec2};

/// Edge length of a tile in 1x scale, in pixels.
const TILE_SIZE: f32 = 16.0;

/// Finite virtual pixel coordinates, measured right and down from the canvas's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasPosition(Vec2);

impl CanvasPosition {
    /// Returns `None` if either coordinate is non-finite.
    pub fn new(x: f32, y: f32) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Self(Vec2 { x, y }))
    }

    /// Returns the raw pixel coordinates.
    pub fn as_vec2(&self) -> Vec2 {
        self.0
    }
}

/// Maps between world, tile and canvas coordinates for a grid scaled and centered in the canvas area.
pub struct WorldTransform {
    origin: CanvasPosition,
    pixels_per_tile: f32,
    columns: usize,
    rows: usize,
}

impl WorldTransform {
    /// Returns `None` unless the scale is finite and strictly positive.
    /// `columns` and `rows` are the grid size used for bounds checks.
    fn new(
        origin: CanvasPosition,
        pixels_per_tile: f32,
        columns: usize,
        rows: usize,
    ) -> Option<Self> {
        if !pixels_per_tile.is_finite() || pixels_per_tile <= 0.0 {
            return None;
        }
        Some(Self {
            origin,
            pixels_per_tile,
            columns,
            rows,
        })
    }

    /// Creates a [`WorldTransform`] that scales `grid` to the largest multiple of
    /// [`TILE_SIZE`] fitting into `area` and centers it there.
    ///
    /// # Panics
    ///
    /// Panics if the grid has zero columns and zero rows.
    pub fn fit(grid: &TerrainGrid, area: Rect) -> Self {
        let pixels_per_tile = pixels_per_tile(grid, area);
        let origin = grid_origin(grid, area, pixels_per_tile);
        let origin = CanvasPosition::new(origin.x, origin.y)
            .expect("grid origin has to be finite for a finite area");
        Self::new(origin, pixels_per_tile, grid.width(), grid.height())
            .expect("pixels_per_tile has to be finite and > 0.0")
    }

    /// Converts world units to virtual pixels, returning `None` for non-finite results.
    pub fn world_to_canvas(&self, position: WorldPosition) -> Option<CanvasPosition> {
        let result = self.origin.0 + (position.as_vec2() * self.pixels_per_tile);
        CanvasPosition::new(result.x, result.y)
    }

    /// Converts virtual pixels to world units, returning `None` for non-finite results.
    pub fn canvas_to_world(&self, position: CanvasPosition) -> Option<WorldPosition> {
        let result = (position.as_vec2() - self.origin.0) / self.pixels_per_tile;
        WorldPosition::new(result.x, result.y)
    }

    /// Returns the canvas position of the tile's top-left corner.
    pub fn tile_to_canvas(&self, tile: TilePosition) -> Option<CanvasPosition> {
        self.world_to_canvas(tile.top_left())
    }

    /// Returns the tile under the canvas position, or `None` if it lies outside the grid.
    pub fn canvas_to_tile(&self, position: CanvasPosition) -> Option<TilePosition> {
        let tile = self.canvas_to_world(position)?.to_tile_position()?;
        if tile.column < self.columns && tile.row < self.rows {
            Some(tile)
        } else {
            None
        }
    }

    /// Returns the edge length of a tile in canvas pixels.
    pub fn pixels_per_tile(&self) -> f32 {
        self.pixels_per_tile
    }

    /// Returns the tile beneath the cursor, or `None` if the cursor is outside the map.
    pub fn cursor_tile(&self, cursor: Vec2) -> Option<TilePosition> {
        let canvas_position = CanvasPosition::new(cursor.x, cursor.y)?;
        self.canvas_to_tile(canvas_position)
    }
}

/// Returns the largest tile size at which the grid fits into `area`.
/// The result is always a whole multiple of [`TILE_SIZE`], and never smaller than [`TILE_SIZE`],
/// even if the grid doesn't fit at 1x.
fn pixels_per_tile(grid: &TerrainGrid, area: Rect) -> f32 {
    let scale_x = area.w / (grid.width() as f32 * TILE_SIZE);
    let scale_y = area.h / (grid.height() as f32 * TILE_SIZE);
    let scale = scale_x.min(scale_y).floor().max(1.0);
    scale * TILE_SIZE
}

/// Returns the position of the grid's top-left corner,
/// so that the grid is centered in `area`.
fn grid_origin(grid: &TerrainGrid, area: Rect, pixels_per_tile: f32) -> Vec2 {
    let grid_size = vec2(
        grid.width() as f32 * pixels_per_tile,
        grid.height() as f32 * pixels_per_tile,
    );
    area.center() - grid_size / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::terrain::Tile;

    const MAP_AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1280.0,
        h: 576.0,
    };

    fn transform(x: f32, y: f32, scale: f32) -> WorldTransform {
        WorldTransform::new(CanvasPosition::new(x, y).unwrap(), scale, 32, 18).unwrap()
    }

    #[test]
    fn canvas_position_rejects_non_finite_coordinates() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(CanvasPosition::new(value, 0.0).is_none());
            assert!(CanvasPosition::new(0.0, value).is_none());
        }
    }

    #[test]
    fn transform_rejects_invalid_scales() {
        let origin = CanvasPosition::new(0.0, 0.0).unwrap();
        for scale in [0.0, -0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(WorldTransform::new(origin, scale, 32, 18).is_none());
        }
    }

    #[test]
    fn world_to_canvas_applies_scale_and_translation() {
        let transform = transform(100.0, 50.0, 32.0);
        for (x, y, cx, cy) in [
            (0.0, 0.0, 100.0, 50.0),
            (2.5, 3.0, 180.0, 146.0),
            (-1.0, -1.0, 68.0, 18.0),
        ] {
            let world = WorldPosition::new(x, y).unwrap();
            assert_eq!(
                transform.world_to_canvas(world),
                CanvasPosition::new(cx, cy)
            );
        }
    }

    #[test]
    fn canvas_to_world_reverses_scale_and_translation() {
        let transform = transform(100.0, 50.0, 32.0);
        for (cx, cy, x, y) in [
            (100.0, 50.0, 0.0, 0.0),
            (180.0, 146.0, 2.5, 3.0),
            (68.0, 18.0, -1.0, -1.0),
        ] {
            let canvas = CanvasPosition::new(cx, cy).unwrap();
            assert_eq!(
                transform.canvas_to_world(canvas).unwrap().as_vec2(),
                Vec2::new(x, y)
            );
        }
    }

    #[test]
    fn world_positions_round_trip_within_float_tolerance() {
        let transform = transform(127.3, 63.7, 23.5);
        for (x, y) in [(0.0, 0.0), (2.3, 1.7), (31.8, 17.1), (-0.3, 2.7)] {
            let world = WorldPosition::new(x, y).unwrap();
            let canvas = transform.world_to_canvas(world).unwrap();
            let restored = transform.canvas_to_world(canvas).unwrap();
            assert!(restored.as_vec2().abs_diff_eq(world.as_vec2(), 1e-5));
        }
    }

    #[test]
    fn transformations_reject_overflow() {
        let world = WorldPosition::new(f32::MAX, 0.0).unwrap();
        let canvas = CanvasPosition::new(0.0, f32::MAX).unwrap();

        assert!(transform(0.0, 0.0, 2.0).world_to_canvas(world).is_none());
        assert!(transform(0.0, 0.0, 0.5).canvas_to_world(canvas).is_none());
    }

    #[test]
    fn pixels_per_tile_picks_largest_fitting_scale() {
        assert_eq!(
            pixels_per_tile(&TerrainGrid::new(80, 36, Tile::Grass), MAP_AREA),
            16.0
        );
        assert_eq!(
            pixels_per_tile(&TerrainGrid::new(40, 18, Tile::Grass), MAP_AREA),
            32.0
        );
        assert_eq!(
            pixels_per_tile(&TerrainGrid::new(26, 12, Tile::Grass), MAP_AREA),
            48.0
        );
    }

    #[test]
    fn pixels_per_tile_never_drops_below_1x() {
        let grid = TerrainGrid::new(200, 100, Tile::Grass);
        assert_eq!(pixels_per_tile(&grid, MAP_AREA), TILE_SIZE);
    }

    #[test]
    fn grid_origin_centers_grid_in_area() {
        let grid = TerrainGrid::new(32, 18, Tile::Grass);
        assert_eq!(grid_origin(&grid, MAP_AREA, 32.0), vec2(128.0, 0.0));
    }

    #[test]
    fn fit_scales_and_centers_grid_in_area() {
        for (columns, rows, area_x, area_y, origin_x, origin_y, scale) in [
            (40, 18, 0.0, 0.0, 0.0, 0.0, 32.0),
            (30, 18, 0.0, 0.0, 160.0, 0.0, 32.0),
            (30, 36, 100.0, 0.0, 500.0, 0.0, 16.0),
            (30, 36, 0.0, 100.0, 400.0, 100.0, 16.0),
        ] {
            let grid = TerrainGrid::new(columns, rows, Tile::Grass);
            let area = Rect::new(area_x, area_y, MAP_AREA.w, MAP_AREA.h);
            let transform = WorldTransform::fit(&grid, area);
            assert_eq!(transform.origin.0, vec2(origin_x, origin_y));
            assert_eq!(transform.pixels_per_tile, scale);
        }
    }

    #[test]
    fn tile_to_canvas_returns_top_left_corner() {
        let transform = transform(128.0, 0.0, 32.0);
        for (column, row, cx, cy) in [
            (0, 0, 128.0, 0.0),
            (3, 2, 224.0, 64.0),
            (31, 17, 1120.0, 544.0),
        ] {
            assert_eq!(
                transform.tile_to_canvas(TilePosition { column, row }),
                CanvasPosition::new(cx, cy)
            );
        }
    }

    #[test]
    fn canvas_to_tile_maps_positions_inside_grid() {
        let transform = transform(128.0, 0.0, 32.0);
        for (column, row, cx, cy) in [
            (3, 2, 240.0, 80.0),
            (3, 2, 224.0, 64.0),
            (0, 0, 128.0, 0.0),
            (31, 17, 1151.0, 575.0),
        ] {
            let canvas = CanvasPosition::new(cx, cy).unwrap();
            assert_eq!(
                transform.canvas_to_tile(canvas),
                Some(TilePosition { column, row })
            );
        }
    }

    #[test]
    fn canvas_to_tile_rejects_positions_outside_grid() {
        let transform = transform(128.0, 0.0, 32.0);
        for (cx, cy) in [(127.0, 10.0), (200.0, -1.0), (1152.0, 10.0), (200.0, 576.0)] {
            let canvas = CanvasPosition::new(cx, cy).unwrap();
            assert_eq!(transform.canvas_to_tile(canvas), None);
        }
    }
}
