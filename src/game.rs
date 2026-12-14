use std::time::Duration;

use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::Style,
    widgets::{Block, BorderType, Paragraph, WidgetRef, Wrap},
};

use crate::{
    block::GameBlock,
    bullet::Bullet,
    config::{
        BLOCK_GENERATION_INTERVAL, BLOCK_HEIGHT, BLOCK_WIDTH, BOARD_HEIGHT, BOARD_WIDTH, TIMESTEP,
    },
    player::Player,
};

pub struct Game {
    player: Player,
    bullets: Vec<Bullet>,
    blocks: Vec<GameBlock>,
    block_timer: Duration,
    is_running: bool,
    is_window_size_ok: bool,
}

impl Game {
    pub fn init(window_size: (u16, u16)) -> Self {
        let mut is_window_size_ok = true;
        if window_size.0 < BOARD_WIDTH + 2 || window_size.1 < BOARD_HEIGHT + 4 {
            is_window_size_ok = false;
        }

        Game {
            player: Player::new(),
            bullets: Vec::new(),
            blocks: Vec::new(),
            block_timer: Duration::ZERO,
            is_running: true,
            is_window_size_ok,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    fn shoot_bullet(&mut self) {
        let new_bullet = self.player.shoot();

        if let Some(bullet) = new_bullet {
            self.bullets.push(bullet);
        }
    }

    fn update_bullet_position(&mut self) {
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

    fn generate_block(&mut self) {
        self.block_timer += Duration::from_secs_f64(TIMESTEP);

        if self.block_timer >= Duration::from_secs_f64(BLOCK_GENERATION_INTERVAL) {
            let start_x = fastrand::u16(0..=(BOARD_WIDTH - BLOCK_WIDTH)) as f64;
            let start_y = 0.0;
            let end_x = start_x + BLOCK_WIDTH as f64 - 1.0;
            let end_y = start_y + BLOCK_HEIGHT as f64 - 1.0;

            let first_block = GameBlock::new((start_x, start_y), (end_x, end_y));

            self.blocks.push(first_block);

            self.block_timer -= Duration::from_secs_f64(BLOCK_GENERATION_INTERVAL)
        }
    }

    fn update_block_position(&mut self) {
        let mut i = 0_usize;
        let blocks_len = self.blocks.len();

        while i < blocks_len {
            self.blocks[i].update_position();

            if self.blocks[i].end().1 >= BOARD_HEIGHT as f64 - 1.0 {
                self.is_running = false;

                return;
            } else {
                i += 1;
            }
        }
    }

    pub fn check_collision(&mut self) {
        let mut i = 0_usize;
        let mut n_bullet = self.bullets.len();

        while i < n_bullet {
            let (bullet_x, bullet_y) = self.bullets[i].position();

            let mut j = 0_usize;
            let mut n_block = self.blocks.len();

            let mut is_collide = false;

            while j < n_block && !is_collide {
                let (start_x, start_y) = self.blocks[j].start();
                let (end_x, end_y) = self.blocks[j].end();

                if bullet_x >= start_x
                    && bullet_x <= end_x
                    && bullet_y >= start_y
                    && bullet_y <= end_y
                {
                    is_collide = true;

                    self.player.update_score();
                    self.blocks[j].hit();

                    if i != n_bullet - 1 {
                        self.bullets.swap(i, n_bullet - 1);
                    }

                    self.bullets.pop().unwrap();

                    n_bullet -= 1;

                    if self.blocks[j].difficulty() == 0 {
                        if j != n_block - 1 {
                            self.blocks.swap(j, n_block - 1);
                        }

                        self.blocks.pop().unwrap();

                        n_block -= 1;
                    }
                }

                j += 1;
            }

            if !is_collide {
                i += 1;
            }
        }
    }

    pub fn update_state(&mut self) {
        if !self.is_window_size_ok {
            return;
        }

        self.shoot_bullet();

        self.generate_block();

        self.update_bullet_position();

        self.update_block_position();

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
                !(new_width < BOARD_WIDTH + 2 || new_height < BOARD_HEIGHT + 4);
        }
    }

    pub fn ui(&self, frame: &mut Frame) {
        let mut area = frame.area();

        if self.is_window_size_ok {
            area = area
                .centered_horizontally(Constraint::Length(BOARD_WIDTH + 2))
                .centered_vertically(Constraint::Length(BOARD_HEIGHT + 4));

            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(BOARD_HEIGHT + 2),
                Constraint::Length(1),
            ])
            .split(area);

            let score_area = layout[0];
            let game_area = layout[1];
            let control_area = layout[2];

            let score_text = format!("Score: {}", self.player.score());
            let score_text = Paragraph::new(score_text).alignment(Alignment::Center);

            let control_text = Paragraph::new("[A] Move left  [D] Move Right  [Q] Quit")
                .alignment(Alignment::Center);

            let block = Block::bordered().border_type(BorderType::Rounded);
            let inner_area = block.inner(game_area);

            frame.render_widget(score_text, score_area);

            frame.render_widget(block, game_area);
            self.player.render_ref(inner_area, frame.buffer_mut());

            for bullet in self.bullets.iter() {
                bullet.render_ref(inner_area, frame.buffer_mut());
            }

            for block in self.blocks.iter() {
                block.render_ref(inner_area, frame.buffer_mut());
            }

            frame.render_widget(control_text, control_area);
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
