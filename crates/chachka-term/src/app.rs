mod dish {
    use super::{Color, Line, Span, Style};

    /// Sub-cell offsets inside one Braille character, in first-occupied order.
    const OFFSETS: [(usize, usize, u16); 8] = [
        (0, 0, 0),
        (1, 0, 1),
        (0, 1, 2),
        (1, 1, 3),
        (0, 2, 4),
        (1, 2, 5),
        (0, 3, 6),
        (1, 3, 7),
    ];

    /// Render an occupancy grid as colored Braille lines.
    /// Each character holds a 2x4 block of cells; grid values are 1-based
    /// species indices (0 means empty). The color comes from the first
    /// occupied sub-cell, falling back to the theme accent when the palette
    /// has no entry for that species.
    pub fn render(
        grid: &[u8],
        width: usize,
        height: usize,
        max_w: usize,
        max_h: usize,
        palette: &[Color],
        accent: Color,
    ) -> Vec<Line<'static>> {
        let chars_w = (max_w / 2).max(1);
        let chars_h = (max_h / 4).max(1);
        let mut out = Vec::with_capacity(chars_h);
        for cy in 0..chars_h {
            let mut spans = Vec::with_capacity(chars_w);
            for cx in 0..chars_w {
                let mut bits = 0u16;
                let mut first_species = None;
                for (dx, dy, bit) in OFFSETS {
                    let x = cx * 2 + dx;
                    let y = cy * 4 + dy;
                    if x < width && y < height {
                        let sx = x * width / chars_w / 2;
                        let sy = y * height / chars_h / 4;
                        let idx = sy.clamp(0, height - 1) * width + sx.clamp(0, width - 1);
                        let value = grid.get(idx).copied().unwrap_or(0);
                        if value > 0 {
                            bits |= 1 << bit;
                            if first_species.is_none() {
                                first_species = Some(value);
                            }
                        }
                    }
                }
                let ch = char::from_u32(0x2800 + u32::from(bits)).unwrap();
                if let Some(index) = first_species {
                    let color = palette
                        .get(usize::from(index) - 1)
                        .copied()
                        .unwrap_or(accent);
                    spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
                } else {
                    spans.push(Span::raw(" "));
                }
            }
            out.push(Line::from(spans));
        }
        out
    }
}

use chachka_core::world::WorldView;
use chachka_core::{
    Command, Fidelity, LifeLevel, SpeciesSeed, UiTheme, VisualStyle, World, WorldConfig,
};
use crossterm::event::{self, Event, KeyCode};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Terminal;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn setting_path(name: &str) -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(name)
}

fn level_to_token(level: LifeLevel) -> &'static str {
    match level {
        LifeLevel::Molecular => "molecular",
        LifeLevel::Unicellular => "unicellular",
        LifeLevel::Multicellular => "multicellular",
    }
}

fn style_to_token(style: VisualStyle) -> &'static str {
    match style {
        VisualStyle::A => "A",
        VisualStyle::B => "B",
        VisualStyle::C => "C",
    }
}

fn persist_view(level: LifeLevel, style: VisualStyle) {
    let _ = std::fs::write(setting_path(".chachka_petri_level"), level_to_token(level));
    let _ = std::fs::write(setting_path(".chachka_petri_style"), style_to_token(style));
}

fn level_from_token(token: &str) -> LifeLevel {
    match token.trim() {
        "unicellular" | "ОДНОКЛЕТОЧНЫЙ" => LifeLevel::Unicellular,
        "multicellular" | "МНОГОКЛЕТОЧНЫЙ" => LifeLevel::Multicellular,
        _ => LifeLevel::Molecular,
    }
}

fn style_from_token(token: &str) -> VisualStyle {
    match token.trim() {
        "B" => VisualStyle::B,
        "C" => VisualStyle::C,
        _ => VisualStyle::A,
    }
}

fn theme_path() -> PathBuf {
    setting_path(".chachka_petri_theme")
}

fn load_theme() -> UiTheme {
    let raw = std::fs::read_to_string(theme_path()).unwrap_or_default();
    theme_from_token(&raw)
}

fn persist_theme(theme: UiTheme) {
    let _ = std::fs::write(theme_path(), theme_to_token(theme));
}

fn theme_to_token(theme: UiTheme) -> &'static str {
    theme.as_str()
}

fn theme_from_token(raw: &str) -> UiTheme {
    UiTheme::from_str(raw)
}

fn theme_accent(theme: UiTheme) -> Color {
    match theme {
        UiTheme::DarkMicroscope => Color::Rgb(127, 224, 160),
        UiTheme::LabConsole => Color::Rgb(230, 180, 90),
        UiTheme::BioNeon => Color::Rgb(80, 230, 255),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scenario {
    Standard,
    Rich,
    Stress,
    Toxic,
    Minimal,
}

fn scenario_token(s: Scenario) -> &'static str {
    match s {
        Scenario::Standard => "standard",
        Scenario::Rich => "rich",
        Scenario::Stress => "stress",
        Scenario::Toxic => "toxic",
        Scenario::Minimal => "minimal",
    }
}

fn scenario_from_token(raw: &str) -> Scenario {
    match raw.trim() {
        "rich" => Scenario::Rich,
        "stress" => Scenario::Stress,
        "toxic" => Scenario::Toxic,
        "minimal" => Scenario::Minimal,
        _ => Scenario::Standard,
    }
}

fn apply_scenario(world: &mut World, scenario: Scenario) {
    let (temp, ph, oxygen, toxin) = match scenario {
        Scenario::Standard => (37.0, 7.2, 80.0, 0.0),
        Scenario::Rich => (37.0, 7.0, 90.0, 0.0),
        Scenario::Stress => (45.0, 5.5, 30.0, 20.0),
        Scenario::Toxic => (37.0, 6.5, 40.0, 70.0),
        Scenario::Minimal => (30.0, 7.5, 20.0, 0.0),
    };
    let _ = world.apply(Command::SetParam(chachka_core::Param::Temperature, temp));
    let _ = world.apply(Command::SetParam(chachka_core::Param::Ph, ph));
    let _ = world.apply(Command::SetParam(chachka_core::Param::Oxygen, oxygen));
    let _ = world.apply(Command::SetParam(chachka_core::Param::Toxin, toxin));
}

fn next_scenario(current: Scenario) -> Scenario {
    match current {
        Scenario::Standard => Scenario::Rich,
        Scenario::Rich => Scenario::Stress,
        Scenario::Stress => Scenario::Toxic,
        Scenario::Toxic => Scenario::Minimal,
        Scenario::Minimal => Scenario::Standard,
    }
}

fn load_settings(world: &mut World) {
    if let Ok(text) = std::fs::read_to_string(setting_path(".chachka_petri_level")) {
        let _ = world.apply(Command::SetLevel(level_from_token(&text)));
    }
    if let Ok(text) = std::fs::read_to_string(setting_path(".chachka_petri_style")) {
        let _ = world.apply(Command::SetVisualStyle(style_from_token(&text)));
    }
}

/// Occupancy grid where each organism is marked with its 1-based species
/// index; 0 means empty and a shared cell is won by the last organism.
fn occupancy(view: &WorldView<'_>) -> Vec<u8> {
    let mut grid = vec![0u8; view.field_width * view.field_height];
    let species_index: std::collections::HashMap<_, _> = view
        .species
        .iter()
        .enumerate()
        .map(|(index, species)| (species.id, (index + 1) as u8))
        .collect();
    for o in &view.organisms {
        let x = (o.x as usize).min(view.field_width - 1);
        let y = (o.y as usize).min(view.field_height - 1);
        // Unknown species stay empty; every organism normally has a species.
        grid[y * view.field_width + x] = species_index.get(&o.species_id).copied().unwrap_or(0);
    }
    grid
}

pub fn run() -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut world = World::new(WorldConfig {
        seed: 42,
        grid_width: 80,
        grid_height: 48,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "B. subtilis".into(),
            color: [110, 220, 140],
            traits: [0.5; 5],
            count: 300,
        }],
    });
    load_settings(&mut world);
    let mut theme = load_theme();
    let mut last = Instant::now();
    let mut show_help = false;
    let mut scenario = Scenario::Standard;

    loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.1);
        last = now;
        if !world.paused {
            let mut remaining = dt * world.speed;
            while remaining > 0.0 {
                let step = remaining.min(1.0);
                let _ = world.step(step);
                remaining -= step;
            }
        }

        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
                .split(f.area());
            let view = world.view();
            let grid = occupancy(&view);
            let palette: Vec<Color> = view
                .species
                .iter()
                .map(|s| Color::Rgb(s.color[0], s.color[1], s.color[2]))
                .collect();
            let w = chunks[0].width.saturating_sub(2) as usize;
            let h = chunks[0].height.saturating_sub(2) as usize;
            let art = dish::render(
                &grid,
                view.field_width,
                view.field_height,
                w,
                h,
                &palette,
                theme_accent(theme),
            );
            f.render_widget(
                Paragraph::new(art).block(
                    Block::bordered()
                        .title("Чашка Петри")
                        .border_style(Style::default().fg(theme_accent(theme))),
                ),
                chunks[0],
            );

            let mut side = vec![
                Line::from(format!(
                    "Уровень: {} · Стиль: {:?}",
                    view.level.as_str(),
                    view.visual_style
                )),
                Line::from(format!("Тема: {}", theme.as_str())),
                Line::from(format!(
                    "Автоуровень: {}",
                    if view.auto_level { "вкл" } else { "выкл" }
                )),
                Line::from(format!("Сценарий: {}", scenario_token(scenario))),
                Line::from(format!(
                    "Сложность: {:.2} · Поколения: {}",
                    view.complexity, view.generations
                )),
                Line::from(format!("Видов: {}", view.species.len())),
                Line::from(format!("Особей: {}", view.population)),
                Line::from(format!("t = {:.1}", view.time)),
                Line::from(format!("T = {:.1}", view.temperature)),
                Line::from(format!("Скорость = {:.1}", world.speed)),
            ];
            for s in view.species {
                side.push(Line::from(format!("{}: {}", s.name, s.population)));
            }
            if show_help {
                side.push(Line::from("q - выход, space - пауза, +/- - скорость"));
                side.push(Line::from("m - мутаген, a - штамм, r - сброс"));
                side.push(Line::from("1/2/3 - уровень, s - стиль, h - помощь"));
                side.push(Line::from("t - тема, u - автоуровень, p - сценарий"));
                side.push(Line::from("легенда: цвет = вид, яркость = плотность"));
            }
            f.render_widget(
                Paragraph::new(side).block(Block::bordered().title("Монитор")),
                chunks[1],
            );
        })?;

        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(' ') => {
                        let _ = world.apply(if world.paused {
                            Command::Resume
                        } else {
                            Command::Pause
                        });
                    }
                    KeyCode::Char('+') => world.speed = (world.speed * 2.0).min(1000.0),
                    KeyCode::Char('-') => world.speed = (world.speed / 2.0).max(0.1),
                    KeyCode::Char('m') => {
                        let _ = world.apply(Command::InjectMutagen {
                            strength: 0.15,
                            region: None,
                        });
                    }
                    KeyCode::Char('a') => {
                        let _ = world.apply(Command::AddSpecies(SpeciesSeed {
                            name: "new-strain".into(),
                            color: [200, 120, 220],
                            traits: [0.3, 0.7, 0.2, 0.6, 0.4],
                            count: 30,
                        }));
                    }
                    KeyCode::Char('r') => {
                        let _ = world.apply(Command::Reset(42));
                        load_settings(&mut world);
                    }
                    KeyCode::Char('1') => {
                        let level = LifeLevel::Molecular;
                        let _ = world.apply(Command::SetLevel(level));
                        persist_view(level, world.view().visual_style);
                    }
                    KeyCode::Char('2') => {
                        let level = LifeLevel::Unicellular;
                        let _ = world.apply(Command::SetLevel(level));
                        persist_view(level, world.view().visual_style);
                    }
                    KeyCode::Char('3') => {
                        let level = LifeLevel::Multicellular;
                        let _ = world.apply(Command::SetLevel(level));
                        persist_view(level, world.view().visual_style);
                    }
                    KeyCode::Char('s') => {
                        let next = match world.view().visual_style {
                            VisualStyle::A => VisualStyle::B,
                            VisualStyle::B => VisualStyle::C,
                            VisualStyle::C => VisualStyle::A,
                        };
                        let _ = world.apply(Command::SetVisualStyle(next));
                        persist_view(world.view().level, next);
                    }
                    KeyCode::Char('t') => {
                        theme = match theme {
                            UiTheme::DarkMicroscope => UiTheme::LabConsole,
                            UiTheme::LabConsole => UiTheme::BioNeon,
                            UiTheme::BioNeon => UiTheme::DarkMicroscope,
                        };
                        persist_theme(theme);
                    }
                    KeyCode::Char('u') => {
                        let next = !world.auto_level;
                        let _ = world.apply(Command::SetAutoLevel(next));
                    }
                    KeyCode::Char('p') => {
                        scenario = next_scenario(scenario);
                        apply_scenario(&mut world, scenario);
                    }
                    KeyCode::Char('h') => show_help = !show_help,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_level_tokens_round_trip() {
        for level in [
            LifeLevel::Molecular,
            LifeLevel::Unicellular,
            LifeLevel::Multicellular,
        ] {
            assert_eq!(level_from_token(level_to_token(level)), level);
        }
    }

    #[test]
    fn style_tokens_round_trip() {
        for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
            assert_eq!(style_from_token(style_to_token(style)), style);
        }
    }

    #[test]
    fn theme_tokens_round_trip() {
        for theme in [
            UiTheme::DarkMicroscope,
            UiTheme::LabConsole,
            UiTheme::BioNeon,
        ] {
            assert_eq!(theme_from_token(theme_to_token(theme)), theme);
        }
    }

    #[test]
    fn terminal_scenario_tokens_are_stable() {
        assert_eq!(scenario_token(Scenario::Rich), "rich");
        assert_eq!(scenario_from_token("minimal"), Scenario::Minimal);
    }

    #[test]
    fn braille_uses_species_color() {
        let accent = Color::Rgb(80, 230, 255);
        let palette = [Color::Rgb(110, 220, 140), Color::Rgb(200, 120, 220)];
        // A known species index uses its palette entry; an out-of-range one
        // falls back to the theme accent.
        for (value, expected) in [(1u8, palette[0]), (9, accent)] {
            let grid = vec![value; 80 * 48];
            let lines = dish::render(&grid, 80, 48, 8, 4, &palette, accent);
            let colored: Vec<_> = lines[0]
                .spans
                .iter()
                .filter(|span| span.style.fg.is_some())
                .collect();
            assert!(!colored.is_empty());
            assert!(colored.iter().all(|span| span.style.fg == Some(expected)));
        }
    }
}
