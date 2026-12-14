use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    widgets::{Block, BorderType, Paragraph, WidgetRef, Wrap},
};

use crate::{
    board::Board,
    setting::{BOARD_HEIGHT, GAME_AREA_HEIGHT, GAME_AREA_WIDTH},
};

pub struct Game {
    board: Board,
    is_running: bool,
    is_window_size_ok: bool,
}

impl Game {
    pub fn init(window_size: (u16, u16)) -> Self {
        let mut is_window_size_ok = true;
        if window_size.0 < GAME_AREA_WIDTH || window_size.1 < GAME_AREA_HEIGHT {
            is_window_size_ok = false;
        }

        Game {
            board: Board::new(),
            is_running: true,
            is_window_size_ok,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn update_state(&mut self) {
        if !self.is_window_size_ok {
            return;
        }

        self.board.create_new_bullet();

        self.board.create_new_block();

        self.board.update_bullet_position();

        self.board.update_block_position(&mut self.is_running);

        self.board.check_collision();
    }

    pub fn handle_event(&mut self, event: Event) {
        if let Event::Key(k) = event
            && k.kind == KeyEventKind::Press
        {
            match k.code {
                KeyCode::Char('a') => {
                    if self.is_window_size_ok {
                        self.board.move_player_left();
                    }
                }
                KeyCode::Char('d') => {
                    if self.is_window_size_ok {
                        self.board.move_player_right();
                    }
                }
                KeyCode::Char('q') => self.is_running = false,
                _ => {}
            }
        }

        if let Event::Resize(new_width, new_height) = event {
            self.is_window_size_ok =
                !(new_width < GAME_AREA_WIDTH || new_height < GAME_AREA_HEIGHT);
        }
    }

    pub fn ui(&self, frame: &mut Frame) {
        let mut area = frame.area();

        if self.is_window_size_ok {
            area = area
                .centered_horizontally(Constraint::Length(GAME_AREA_WIDTH))
                .centered_vertically(Constraint::Length(GAME_AREA_HEIGHT));

            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(BOARD_HEIGHT + 2),
                Constraint::Length(1),
            ])
            .split(area);

            let score_area = layout[0];
            let game_area = layout[1];
            let control_area = layout[2];

            let score = self.board.player_score();
            let score_text = format!("Score: {}", score);
            let score_text = Paragraph::new(score_text).centered();

            let control_text = Paragraph::new("[A] Move left  [D] Move Right  [Q] Quit").centered();

            let block = Block::bordered().border_type(BorderType::Rounded);
            let inner_area = block.inner(game_area);

            frame.render_widget(score_text, score_area);

            frame.render_widget(block, game_area);

            self.board.render_ref(inner_area, frame.buffer_mut());

            frame.render_widget(control_text, control_area);
        } else {
            let error_msg = Paragraph::new(
                "Your terminal size is too small. Try resize the terminal window or font size.",
            )
            .style(Style::new().red().bold())
            .centered()
            .wrap(Wrap { trim: true });

            frame.render_widget(error_msg, area);
        }
    }
}
