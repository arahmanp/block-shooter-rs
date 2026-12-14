use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect, style::Style, widgets::WidgetRef};

use crate::{
    bullet::Bullet,
    setting::{BOARD_HEIGHT, BOARD_WIDTH, FIRE_INTERVAL, PLAYER_WIDTH, TIMESTEP},
};

pub struct Player {
    position: u16,
    fire_timer: Duration,
    score: u16,
}

impl Player {
    pub fn new() -> Self {
        Player {
            position: BOARD_WIDTH / 2,
            fire_timer: Duration::ZERO,
            score: 0,
        }
    }

    pub fn score(&self) -> u16 {
        self.score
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

    pub fn shoot(&mut self) -> Option<Bullet> {
        self.fire_timer += Duration::from_secs_f64(TIMESTEP);

        if self.fire_timer >= Duration::from_secs_f64(FIRE_INTERVAL) {
            let bullet = Bullet::new((self.position as f64, BOARD_HEIGHT as f64 - 2.0));

            self.fire_timer -= Duration::from_secs_f64(FIRE_INTERVAL);

            return Some(bullet);
        }

        None
    }

    pub fn update_score(&mut self) {
        self.score += 1;
    }
}

impl WidgetRef for Player {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let mut start_col = self.position - PLAYER_WIDTH / 2;
        let style = Style::new().white();

        for x in start_col..(start_col + PLAYER_WIDTH) {
            buf.set_string(area.x + x, area.y + BOARD_HEIGHT - 1, "█", style);
        }

        start_col += 1;

        for x in start_col..(start_col + PLAYER_WIDTH - 2) {
            buf.set_string(area.x + x, area.y + BOARD_HEIGHT - 2, "▄", style);
        }
    }
}
