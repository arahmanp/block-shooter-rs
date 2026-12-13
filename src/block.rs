use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::WidgetRef,
};

use crate::config::BULLET_DAMAGE;

pub struct GameBlock {
    start: (u16, u16),
    end: (u16, u16),
    difficulty: u16,
}

impl GameBlock {
    pub fn new(start: (u16, u16), end: (u16, u16)) -> Self {
        let difficulty = fastrand::u16(1..=5);

        GameBlock {
            start,
            end,
            difficulty,
        }
    }

    pub fn start(&self) -> (u16, u16) {
        self.start
    }

    pub fn end(&self) -> (u16, u16) {
        self.end
    }

    pub fn difficulty(self) -> u16 {
        self.difficulty
    }

    pub fn hit(&mut self) {
        if self.difficulty >= BULLET_DAMAGE {
            self.difficulty -= BULLET_DAMAGE;
        } else {
            self.difficulty = 0;
        }
    }
}

impl WidgetRef for GameBlock {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let (start_x, start_y) = self.start;
        let (end_x, end_y) = self.end;

        let color = match self.difficulty {
            1 => Color::Rgb(34, 197, 94),
            2 => Color::Rgb(163, 214, 53),
            3 => Color::Rgb(250, 204, 21),
            4 => Color::Rgb(249, 115, 22),
            5 => Color::Rgb(239, 68, 68),
            _ => Color::White,
        };

        let style = Style::new().fg(color);

        for x in start_x..=end_x {
            for y in start_y..=end_y {
                buf.set_string(area.x + x, area.y + y, "█", style);
            }
        }
    }
}
