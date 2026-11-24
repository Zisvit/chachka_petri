use chachka_core::{Fidelity, World, WorldConfig};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{backend::CrosstermBackend, text::Line, Terminal};
use ratatui::widgets::{Block, Paragraph};
use std::io;

pub fn run() -> io::Result<()> {
    let world = World::new(WorldConfig {
        seed: 42,
        grid_width: 96,
        grid_height: 64,
        fidelity: Fidelity::Fast,
        initial_species: Vec::new(),
    });
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        terminal.draw(|f| {
            let view = world.view();
            let side = vec![
                Line::from(format!("Уровень: {} · Стиль {}",
                    view.level.as_str(), view.visual_style.as_str())),
                Line::from("chachka_petri terminal mode"),
            ];
            f.render_widget(
                Paragraph::new(side).block(Block::bordered().title("chachka_petri")),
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
