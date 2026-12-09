//! Coordinate transformations independent of window size and display scaling.

use crate::world::WorldPosition;
use crate::world::terrain::TerrainGrid;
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

    pub fn as_vec2(&self) -> Vec2 {
        self.0
    }
}

/// Maps world coordinates to canvas coordinates using a uniform scale in pixels
/// per tile and a canvas-space origin. Does not check map or canvas bounds.
pub struct WorldTransform {
    origin: CanvasPosition,
    pixels_per_tile: f32,
}

impl WorldTransform {
    /// Returns `None` unless the scale is finite and strictly positive.
    pub fn new(origin: CanvasPosition, pixels_per_tile: f32) -> Option<Self> {
        if !pixels_per_tile.is_finite() || pixels_per_tile <= 0.0 {
            return None;
        }
        Some(Self {
            origin,
            pixels_per_tile,
        })
    }

    /// Creates a [`WorldTransform`] that scales `grid` to the largest multiple of
    /// [`TILE_SIZE`] fitting into `area` and centers it there.
    pub fn fit(grid: &TerrainGrid, area: Rect) -> Self {
        let pixels_per_tile = pixels_per_tile(grid, area);
        let origin = grid_origin(grid, area, pixels_per_tile);
        let origin = CanvasPosition::new(origin.x, origin.y)
            .expect("grid origin has to be finite for a finite area");
        Self::new(origin, pixels_per_tile).expect("pixels_per_tile has to be finite and > 0.0")
    }

    /// Converts world units to virtual pixels, returning `None` for non-finite results.
    pub fn world_to_canvas_position(&self, position: WorldPosition) -> Option<CanvasPosition> {
        let result = self.origin.0 + (position.as_vec2() * self.pixels_per_tile);
        CanvasPosition::new(result.x, result.y)
    }

    /// Converts virtual pixels to world units, returning `None` for non-finite results.
    pub fn canvas_to_world_position(&self, position: CanvasPosition) -> Option<WorldPosition> {
        let result = (position.as_vec2() - self.origin.0) / self.pixels_per_tile;
        WorldPosition::new(result.x, result.y)
    }
}

/// Returns the largest tile size at which the grid fits into `area`.
/// The result is always a whole multiple of [`TILE_SIZE`], and never smaller than [`TILE_SIZE`],
/// even if the grid doesn't fit at 1x.
pub(super) fn pixels_per_tile(grid: &TerrainGrid, area: Rect) -> f32 {
    let scale_x = area.w / (grid.width() as f32 * TILE_SIZE);
    let scale_y = area.h / (grid.height() as f32 * TILE_SIZE);
    let scale = scale_x.min(scale_y).floor().max(1.0);
    scale * TILE_SIZE
}

/// Returns the position of the grid's top left corner,
/// so that the grid is centered in `area`.
pub(super) fn grid_origin(grid: &TerrainGrid, area: Rect, tile_size: f32) -> Vec2 {
    let grid_size = vec2(
        grid.width() as f32 * tile_size,
        grid.height() as f32 * tile_size,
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
        WorldTransform::new(CanvasPosition::new(x, y).unwrap(), scale).unwrap()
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
            assert!(WorldTransform::new(origin, scale).is_none());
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
                transform.world_to_canvas_position(world),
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
                transform
                    .canvas_to_world_position(canvas)
                    .unwrap()
                    .as_vec2(),
                Vec2::new(x, y)
            );
        }
    }

    #[test]
    fn world_positions_round_trip_within_float_tolerance() {
        let transform = transform(127.3, 63.7, 23.5);
        for (x, y) in [(0.0, 0.0), (2.3, 1.7), (31.8, 17.1), (-0.3, 2.7)] {
            let world = WorldPosition::new(x, y).unwrap();
            let canvas = transform.world_to_canvas_position(world).unwrap();
            let restored = transform.canvas_to_world_position(canvas).unwrap();
            assert!(restored.as_vec2().abs_diff_eq(world.as_vec2(), 1e-5));
        }
    }

    #[test]
    fn transformations_reject_overflow() {
        let world = WorldPosition::new(f32::MAX, 0.0).unwrap();
        let canvas = CanvasPosition::new(0.0, f32::MAX).unwrap();

        assert!(
            transform(0.0, 0.0, 2.0)
                .world_to_canvas_position(world)
                .is_none()
        );
        assert!(
            transform(0.0, 0.0, 0.5)
                .canvas_to_world_position(canvas)
                .is_none()
        );
    }

    #[test]
    fn tile_size_picks_largest_fitting_scale() {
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
    fn tile_size_never_drops_below_1x() {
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
        let grid = TerrainGrid::new(40, 18, Tile::Grass);
        let area = Rect::new(0.0, 0.0, 1280.0, 576.0);
        let transform = WorldTransform::fit(&grid, area);
        assert_eq!(transform.origin.0, vec2(0.0, 0.0));
        assert_eq!(transform.pixels_per_tile, 32.0);

        let grid = TerrainGrid::new(30, 18, Tile::Grass);
        let area = Rect::new(0.0, 0.0, 1280.0, 576.0);
        let transform = WorldTransform::fit(&grid, area);
        assert_eq!(transform.origin.0, vec2(160.0, 0.0));
        assert_eq!(transform.pixels_per_tile, 32.0);

        let grid = TerrainGrid::new(30, 36, Tile::Grass);
        let area = Rect::new(100.0, 0.0, 1280.0, 576.0);
        let transform = WorldTransform::fit(&grid, area);
        assert_eq!(transform.origin.0, vec2(500.0, 0.0));
        assert_eq!(transform.pixels_per_tile, 16.0);

        let grid = TerrainGrid::new(30, 36, Tile::Grass);
        let area = Rect::new(0.0, 100.0, 1280.0, 576.0);
        let transform = WorldTransform::fit(&grid, area);
        assert_eq!(transform.origin.0, vec2(400.0, 100.0));
        assert_eq!(transform.pixels_per_tile, 16.0);
    }
}
