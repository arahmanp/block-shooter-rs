use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::Constraint,
    widgets::{Block, BorderType, WidgetRef},
};

use crate::{
    game_config::{BOARD_HEIGHT, BOARD_WIDTH},
    player::Player,
};

pub struct Game {
    player: Player,
    is_running: bool,
}

impl Game {
    pub fn init() -> Self {
        Game {
            player: Player::new(),
            is_running: true,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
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
    }
}
