use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect, widgets::WidgetRef};

use crate::{
    block::GameBlock,
    bullet::Bullet,
    player::Player,
    setting::{
        BLOCK_GENERATION_INTERVAL, BLOCK_HEIGHT, BLOCK_WIDTH, BOARD_HEIGHT, BOARD_WIDTH, TIMESTEP,
    },
};

pub struct Board {
    player: Player,
    bullets: Vec<Bullet>,
    blocks: Vec<GameBlock>,
    block_timer: Duration,
}

impl Board {
    pub fn new() -> Self {
        Board {
            player: Player::new(),
            bullets: Vec::new(),
            blocks: Vec::new(),
            block_timer: Duration::ZERO,
        }
    }

    pub fn move_player_left(&mut self) {
        self.player.move_left();
    }

    pub fn move_player_right(&mut self) {
        self.player.move_right();
    }

    pub fn player_score(&self) -> u16 {
        self.player.score()
    }

    pub fn create_new_bullet(&mut self) {
        if let Some(bullet) = self.player.shoot() {
            self.bullets.push(bullet);
        }
    }

    pub fn update_bullet_position(&mut self) {
        let mut i: usize = 0;
        let mut n_bullet = self.bullets.len();

        while i < n_bullet {
            self.bullets[i].update_position();

            if self.bullets[i].position().1 < 0.0 {
                if i != n_bullet - 1 {
                    self.bullets.swap(i, n_bullet - 1);
                }

                self.bullets.pop().unwrap();

                n_bullet -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn create_new_block(&mut self) {
        self.block_timer += Duration::from_secs_f64(TIMESTEP);

        if self.block_timer >= Duration::from_secs_f64(BLOCK_GENERATION_INTERVAL) {
            let start_x = fastrand::u16(0..=(BOARD_WIDTH - BLOCK_WIDTH)) as f64;
            let start_y = 0.0;
            let end_x = start_x + BLOCK_WIDTH as f64 - 1.0;
            let end_y = start_y + BLOCK_HEIGHT as f64 - 1.0;

            let new_block = GameBlock::new((start_x, start_y), (end_x, end_y));

            self.blocks.push(new_block);

            self.block_timer -= Duration::from_secs_f64(BLOCK_GENERATION_INTERVAL)
        }
    }

    pub fn update_block_position(&mut self, game_status: &mut bool) {
        for block in self.blocks.iter_mut() {
            block.update_position();

            if block.end().1 >= BOARD_HEIGHT as f64 - 1.0 {
                *game_status = false;
                return;
            }
        }
    }

    pub fn check_collision(&mut self) {
        let mut i: usize = 0;
        let mut n_bullet = self.bullets.len();

        while i < n_bullet {
            let (bullet_x, bullet_y) = self.bullets[i].position();

            let mut j: usize = 0;
            let mut n_block = self.blocks.len();

            let mut is_collide = false;

            while j < n_block && !is_collide {
                let (block_start_x, block_start_y) = self.blocks[j].start();
                let (block_end_x, block_end_y) = self.blocks[j].end();

                if bullet_x >= block_start_x
                    && bullet_x <= block_end_x
                    && bullet_y >= block_start_y
                    && bullet_y <= block_end_y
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
}

impl WidgetRef for Board {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        self.player.render_ref(area, buf);

        for bullet in self.bullets.iter() {
            bullet.render_ref(area, buf);
        }

        for block in self.blocks.iter() {
            block.render_ref(area, buf);
        }
    }
}
