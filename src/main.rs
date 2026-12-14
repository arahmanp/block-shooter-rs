use std::{
    io,
    thread::sleep,
    time::{Duration, Instant},
};

use crossterm::{ExecutableCommand, event, terminal};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{
    game::Game,
    setting::{RENDER_TIME, TIMESTEP},
};

mod block;
mod board;
mod bullet;
mod game;
mod player;
mod setting;

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut stdout = io::stdout();
    stdout.execute(terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut game = Game::init(terminal::size()?);

    let mut previous = Instant::now();
    let mut accumulator = Duration::ZERO;

    while game.is_running() {
        terminal.draw(|frame| game.ui(frame))?;

        let now = Instant::now();
        let frame_time = now - previous;
        previous = now;

        accumulator += frame_time;

        while accumulator >= Duration::from_secs_f64(TIMESTEP) {
            game.update_state();

            accumulator -= Duration::from_secs_f64(TIMESTEP);
        }

        if event::poll(Duration::from_secs_f64(RENDER_TIME))? {
            let event = event::read()?;
            game.handle_event(event);
        }
    }

    sleep(Duration::from_secs(5));

    terminal::disable_raw_mode()?;

    terminal
        .backend_mut()
        .execute(terminal::LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
