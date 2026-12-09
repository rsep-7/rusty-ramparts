//! Debug overlay with developer information.
//!
//! Toggled via `Action::ToggleDebugOverlay` (see the global keybindings).
//! Draws on top of the game without modifying the game state.

use crate::{
    app::AppState,
    world::{Enemy, Tower},
};
use macroquad::prelude::*;

/// Font size of the overlay text in pixels.
const FONT_SIZE: f32 = 20.0;
/// Vertical distance between two lines in pixels.
const LINE_HEIGHT: f32 = 22.0;
/// Distance from the window edge and inner padding in pixels.
const MARGIN: f32 = 10.0;
/// Semi-transparent background behind the text.
const BACKGROUND: Color = Color::new(0.0, 0.0, 0.0, 0.6);
/// How often the displayed frame statistics are refreshed, in seconds.
const STATS_REFRESH_INTERVAL: f32 = 0.5;

/// Frame time averaged over a short interval so the displayed values are readable.
pub struct FrameStats {
    elapsed: f32,
    frames: u32,
    average_frame_time: f32,
}

impl FrameStats {
    pub fn new() -> Self {
        FrameStats {
            elapsed: 0.0,
            frames: 0,
            average_frame_time: 0.0,
        }
    }

    /// Records one frame's duration in seconds and refreshes the average once per interval.
    pub fn record(&mut self, frame_time: f32) {
        self.elapsed += frame_time;
        self.frames += 1;
        if self.elapsed >= STATS_REFRESH_INTERVAL {
            self.average_frame_time = self.elapsed / self.frames as f32;
            self.elapsed = 0.0;
            self.frames = 0;
        }
    }

    /// Average frame time in seconds, or 0 before the first refresh.
    pub fn average_frame_time(&self) -> f32 {
        self.average_frame_time
    }

    /// Frames per second derived from the average frame time, or 0 before the first refresh.
    pub fn fps(&self) -> f32 {
        if self.average_frame_time > 0.0 {
            1.0 / self.average_frame_time
        } else {
            0.0
        }
    }
}

/// Draws the overlay in the bottom left corner.
pub fn draw(state: &AppState, frame_stats: &FrameStats) {
    let (mouse_x, mouse_y) = mouse_position();
    let mut lines = vec![
        format!("FPS: {:.0}", frame_stats.fps()),
        format!(
            "Frame time: {:.1} ms",
            frame_stats.average_frame_time() * 1000.0
        ),
        format!("Mouse: {:.0}, {:.0}", mouse_x, mouse_y),
        format!("Screen: {:.0} x {:.0}", screen_width(), screen_height()),
        format!("DPI scale: {:.2}", screen_dpi_scale()),
    ];

    match state {
        AppState::MainMenu => lines.push(String::from("State: MainMenu")),
        AppState::InGame(session) => {
            let world = session.world();
            let grid = world.terrain_grid();
            lines.push(format!("State: InGame ({:?})", session.state()));
            lines.push(format!("Map: {} x {} tiles", grid.width(), grid.height()));
            lines.push(format!(
                "Enemies: {}",
                world.entities().iter::<Enemy>().len()
            ));
            lines.push(format!(
                "Towers: {}",
                world.entities().iter::<Tower>().len()
            ));
        }
        AppState::Exiting => return,
    }

    let text_width = lines
        .iter()
        .map(|line| measure_text(line, None, FONT_SIZE as u16, 1.0).width)
        .fold(0.0, f32::max);
    let box_width = text_width + 2.0 * MARGIN;
    let box_height = lines.len() as f32 * LINE_HEIGHT + MARGIN;
    let box_y = screen_height() - box_height - MARGIN;

    draw_rectangle(MARGIN, box_y, box_width, box_height, BACKGROUND);
    for (i, line) in lines.iter().enumerate() {
        let y = box_y + (i + 1) as f32 * LINE_HEIGHT;
        draw_text(line, MARGIN * 2.0, y, FONT_SIZE, YELLOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_is_zero_before_first_refresh() {
        let stats = FrameStats::new();
        assert_eq!(stats.fps(), 0.0);
        assert_eq!(stats.average_frame_time(), 0.0);
    }

    #[test]
    fn averages_frame_time_once_per_interval() {
        let mut stats = FrameStats::new();
        for _ in 0..3 {
            stats.record(0.125);
        }
        // 0.375 s recorded: not refreshed yet.
        assert_eq!(stats.average_frame_time(), 0.0);

        stats.record(0.125);
        // 0.5 s reached: average of 4 frames.
        assert_eq!(stats.average_frame_time(), 0.125);
        assert_eq!(stats.fps(), 8.0);
    }
}
