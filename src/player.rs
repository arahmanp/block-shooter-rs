use ratatui::{buffer::Buffer, layout::Rect, style::Style, widgets::WidgetRef};

use crate::game_config::BOARD_WIDTH;

const PLAYER_WIDTH: u16 = 5;

pub struct Player {
    position: u16,
}

impl Player {
    pub fn new() -> Self {
        Player {
            position: BOARD_WIDTH / 2,
        }
    }

    pub fn move_left(&mut self) {
        if self.position > PLAYER_WIDTH / 2 {
            self.position -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.position < BOARD_WIDTH - PLAYER_WIDTH / 2 - 1 {
            self.position += 1;
        }
    }
}

impl WidgetRef for Player {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let mut start_col = self.position - PLAYER_WIDTH / 2;
        let style = Style::new().white();

        for x in start_col..(start_col + PLAYER_WIDTH) {
            buf.set_string(area.x + x, area.y + area.height - 1, "█", style);
        }

        start_col += 1;

        for x in start_col..(start_col + PLAYER_WIDTH - 2) {
            buf.set_string(area.x + x, area.y + area.height - 2, "▄", style);
        }
    }
}
