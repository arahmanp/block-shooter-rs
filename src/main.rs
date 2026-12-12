use std::{io, time::Duration};

use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyEventKind},
    terminal,
};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::Paragraph};

use crate::{game::Game, game_config::RENDER_TIME};

mod game;
mod game_config;
mod player;

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut stdout = io::stdout();
    stdout.execute(terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut game = Game::init();

    while game.is_running() {
        terminal.draw(|frame| game.ui(frame))?;

        if event::poll(Duration::from_secs_f64(RENDER_TIME))? {
            let event = event::read()?;
            game.handle_event(event);
        }
    }

    terminal::disable_raw_mode()?;

    terminal
        .backend_mut()
        .execute(terminal::LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
