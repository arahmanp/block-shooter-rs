use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::WidgetRef,
};

use crate::setting::{BLOCK_VELOCITY, BULLET_DAMAGE, TIMESTEP};

pub struct GameBlock {
    start: (f64, f64),
    end: (f64, f64),
    difficulty: u16,
}

impl GameBlock {
    pub fn new(start: (f64, f64), end: (f64, f64)) -> Self {
        let difficulty = fastrand::u16(1..=5);

        GameBlock {
            start,
            end,
            difficulty,
        }
    }

    pub fn start(&self) -> (f64, f64) {
        self.start
    }

    pub fn end(&self) -> (f64, f64) {
        self.end
    }

    pub fn difficulty(&self) -> u16 {
        self.difficulty
    }

    pub fn hit(&mut self) {
        if self.difficulty >= BULLET_DAMAGE {
            self.difficulty -= BULLET_DAMAGE;
        } else {
            self.difficulty = 0;
        }
    }

    pub fn update_position(&mut self) {
        self.start.1 += BLOCK_VELOCITY * TIMESTEP;
        self.end.1 += BLOCK_VELOCITY * TIMESTEP;
    }
}

impl WidgetRef for GameBlock {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let (screen_start_x, screen_start_y) =
            (self.start.0.round() as u16, self.start.1.round() as u16);
        let (screen_end_x, screen_end_y) = (self.end.0.round() as u16, self.end.1.round() as u16);

        let color = match self.difficulty {
            1 => Color::Rgb(34, 197, 94),
            2 => Color::Rgb(163, 214, 53),
            3 => Color::Rgb(250, 204, 21),
            4 => Color::Rgb(249, 115, 22),
            5 => Color::Rgb(239, 68, 68),
            _ => Color::White,
        };

        let style = Style::new().fg(color);

        for x in screen_start_x..=screen_end_x {
            for y in screen_start_y..=screen_end_y {
                buf.set_string(area.x + x, area.y + y, "█", style);
            }
        }
    }
}
