use std::{io, time::Duration};

use crossterm::{ExecutableCommand, event::{self, Event, KeyEventKind}, terminal};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::Paragraph};

use crate::game_config::RENDER_TIME;

mod game_config;

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut stdout = io::stdout();
    stdout.execute(terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|frame| {
            let area = frame.area();

            let widget = Paragraph::new("Hello, world!");

            frame.render_widget(widget, area);
        })?;

        if event::poll(Duration::from_secs_f64(RENDER_TIME))? {
            if let Event::Key(k) = event::read()? && k.kind == KeyEventKind::Press {
                break;
            }
        }
    }
    
    terminal::disable_raw_mode()?;

    terminal.backend_mut().execute(terminal::LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    
    Ok(())
}