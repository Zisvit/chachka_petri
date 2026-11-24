use crossterm::event::{self, Event, KeyCode};
use ratatui::{backend::CrosstermBackend, text::Line, Terminal};
use ratatui::widgets::{Block, Paragraph};
use std::io;

pub fn run() -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        terminal.draw(|f| {
            let text = Line::from("chachka_petri terminal mode");
            f.render_widget(
                Paragraph::new(text).block(Block::bordered().title("chachka_petri")),
                f.area(),
            );
        })?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break;
            }
        }
    }
    Ok(())
}
