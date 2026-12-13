use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::Constraint,
    widgets::{Block, BorderType, WidgetRef},
};

use crate::{
    bullet::Bullet,
    config::{BOARD_HEIGHT, BOARD_WIDTH},
    player::Player,
};

pub struct Game {
    player: Player,
    bullets: Vec<Bullet>,
    is_running: bool,
}

impl Game {
    pub fn init() -> Self {
        Game {
            player: Player::new(),
            bullets: Vec::new(),
            is_running: true,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn update_state(&mut self) {
        let new_bullet = self.player.shoot();

        if let Some(bullet) = new_bullet {
            self.bullets.push(bullet);
        }

        let mut i = 0_usize;
        let mut bullets_len = self.bullets.len();

        while i < bullets_len {
            self.bullets[i].update_position();

            if self.bullets[i].position().1 < 0.0 {
                if i != bullets_len - 1 {
                    self.bullets.swap(i, bullets_len - 1);
                }

                self.bullets.pop().unwrap();

                bullets_len -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn handle_event(&mut self, event: Event) {
        if let Event::Key(k) = event
            && k.kind == KeyEventKind::Press
        {
            match k.code {
                KeyCode::Char('a') => self.player.move_left(),
                KeyCode::Char('d') => self.player.move_right(),
                KeyCode::Char('q') => self.is_running = false,
                _ => {}
            }
        }
    }

    pub fn ui(&self, frame: &mut Frame) {
        let area = frame
            .area()
            .centered_vertically(Constraint::Length(BOARD_HEIGHT + 2))
            .centered_horizontally(Constraint::Length(BOARD_WIDTH + 2));

        let block = Block::bordered().border_type(BorderType::Rounded);
        let inner_area = block.inner(area);

        frame.render_widget(block, area);
        self.player.render_ref(inner_area, frame.buffer_mut());

        for bullet in self.bullets.iter() {
            bullet.render_ref(inner_area, frame.buffer_mut());
        }
    }
}
