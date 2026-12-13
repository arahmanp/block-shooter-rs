use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    widgets::{Block, BorderType, Paragraph, WidgetRef, Wrap},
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
    is_window_size_ok: bool,
}

impl Game {
    pub fn init(window_size: (u16, u16)) -> Self {
        let mut is_window_size_ok = true;
        if window_size.0 < BOARD_WIDTH + 2 || window_size.1 < BOARD_HEIGHT + 2 {
            is_window_size_ok = false;
        }

        Game {
            player: Player::new(),
            bullets: Vec::new(),
            is_running: true,
            is_window_size_ok,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    fn shoot(&mut self) {
        let new_bullet = self.player.shoot();

        if let Some(bullet) = new_bullet {
            self.bullets.push(bullet);
        }
    }

    fn check_collision(&mut self) {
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

    pub fn update_state(&mut self) {
        if !self.is_window_size_ok {
            return;
        }

        self.shoot();

        self.check_collision();
    }

    pub fn handle_event(&mut self, event: Event) {
        if let Event::Key(k) = event
            && k.kind == KeyEventKind::Press
        {
            match k.code {
                KeyCode::Char('a') => {
                    if self.is_window_size_ok {
                        self.player.move_left();
                    }
                }
                KeyCode::Char('d') => {
                    if self.is_window_size_ok {
                        self.player.move_right();
                    }
                }
                KeyCode::Char('q') => self.is_running = false,
                _ => {}
            }
        }

        if let Event::Resize(new_width, new_height) = event {
            self.is_window_size_ok =
                !(new_width < BOARD_WIDTH + 2 || new_height < BOARD_HEIGHT + 2);
        }
    }

    pub fn ui(&self, frame: &mut Frame) {
        let mut area = frame.area();

        if self.is_window_size_ok {
            area = area
                .centered_horizontally(Constraint::Length(BOARD_WIDTH + 2))
                .centered_vertically(Constraint::Length(BOARD_HEIGHT + 3));

            let layout =
                Layout::vertical([Constraint::Length(1), Constraint::Length(BOARD_HEIGHT + 2)])
                    .split(area);

            let score_area = layout[0];
            let game_area = layout[1];

            let score_text = format!("Score: {}", self.player.score());
            let score_text = Paragraph::new(score_text);

            let block = Block::bordered().border_type(BorderType::Rounded);
            let inner_area = block.inner(game_area);

            frame.render_widget(score_text, score_area);

            frame.render_widget(block, game_area);
            self.player.render_ref(inner_area, frame.buffer_mut());

            for bullet in self.bullets.iter() {
                bullet.render_ref(inner_area, frame.buffer_mut());
            }
        } else {
            let error_msg = Paragraph::new(
                "Your terminal size is too small. Try resize the terminal or font size.",
            )
            .style(Style::new().red().bold())
            .wrap(Wrap { trim: true });

            frame.render_widget(error_msg, area);
        }
    }
}
