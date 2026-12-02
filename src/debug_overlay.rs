//! Debug overlay with developer information.
//!
//! Toggled with F3. Draws on top of the game
//! without modifying the game state.

use crate::game::GameState;
use macroquad::prelude::*;

/// Font size of the debug overlay text in pixels.
const FONT_SIZE: f32 = 20.0;
/// Vertical distance between two lines in pixels.
const LINE_HEIGHT: f32 = 22.0;
/// Distance from the window edge in pixels.
const MARGIN: f32 = 10.0;

/// Shows debug information on top of the game.
pub struct DebugOverlay {
    visible: bool,
}

impl DebugOverlay {
    /// Creates a new, hidden debug overlay.
    pub fn new() -> Self {
        DebugOverlay { visible: false }
    }

    /// Shows or hides the debug overlay.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Draws the debug overlay in the bottom left corner if it is visible.
    pub fn draw(&self, state: GameState) {
        if !self.visible {
            return;
        }
        let (mouse_x, mouse_y) = mouse_position();
        let lines = [
            format!("Mouse: {:.0}, {:.0}", mouse_x, mouse_y),
            format!("State: {:?}", state),
            format!("Frame time: {:.1} ms", get_frame_time() * 1000.0),
            format!("Time: {:.1} s", get_time()),
        ];

        let box_height = lines.len() as f32 * LINE_HEIGHT + MARGIN;
        let box_y = screen_height() - box_height - MARGIN;
        draw_rectangle(
            MARGIN,
            box_y,
            260.0,
            box_height,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );

        for (i, line) in lines.iter().enumerate() {
            let y = box_y + (i + 1) as f32 * LINE_HEIGHT;
            draw_text(line, MARGIN * 2.0, y, FONT_SIZE, YELLOW);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_hidden() {
        let overlay = DebugOverlay::new();
        assert!(!overlay.visible);
    }

    #[test]
    fn toggle_switches_visibility() {
        let mut overlay = DebugOverlay::new();

        overlay.toggle();
        assert!(overlay.visible);

        overlay.toggle();
        assert!(!overlay.visible);
    }
}
