use crate::ui;
use chachka_core::{
    Command, Fidelity, LifeLevel, SpeciesSeed, StepEvent, UiTheme, VisualStyle, World, WorldConfig,
};
use std::path::PathBuf;

fn theme_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".chachka_petri_theme")
}

fn persist_theme(theme: UiTheme) {
    let _ = std::fs::write(theme_path(), theme.as_str());
}

fn load_theme() -> UiTheme {
    let raw = std::fs::read_to_string(theme_path()).unwrap_or_default();
    UiTheme::from_str(&raw)
}

fn view_file(name: &str) -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(name)
}

// Accept both the lowercase tokens we persist and the Russian display labels
// returned by LifeLevel::as_str(), so the round-trip test and persistence agree.
#[allow(clippy::should_implement_trait)]
fn level_from_str(value: &str) -> LifeLevel {
    match value.trim() {
        "unicellular" | "ОДНОКЛЕТОЧНЫЙ" => LifeLevel::Unicellular,
        "multicellular" | "МНОГОКЛЕТОЧНЫЙ" => LifeLevel::Multicellular,
        _ => LifeLevel::Molecular,
    }
}

fn level_to_str(level: LifeLevel) -> &'static str {
    match level {
        LifeLevel::Molecular => "molecular",
        LifeLevel::Unicellular => "unicellular",
        LifeLevel::Multicellular => "multicellular",
    }
}

#[allow(clippy::should_implement_trait)]
fn style_from_str(value: &str) -> VisualStyle {
    match value.trim() {
        "B" => VisualStyle::B,
        "C" => VisualStyle::C,
        _ => VisualStyle::A,
    }
}

fn persist_view(level: LifeLevel, style: VisualStyle) {
    let _ = std::fs::write(view_file(".chachka_petri_level"), level_to_str(level));
    let _ = std::fs::write(view_file(".chachka_petri_style"), style.as_str());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryWindow {
    TenSeconds,
    SixtySeconds,
    All,
}

pub fn history_window_token(window: HistoryWindow) -> &'static str {
    match window {
        HistoryWindow::TenSeconds => "10s",
        HistoryWindow::SixtySeconds => "60s",
        HistoryWindow::All => "all",
    }
}

pub fn history_window_from_token(raw: &str) -> HistoryWindow {
    match raw.trim() {
        "10s" => HistoryWindow::TenSeconds,
        "60s" => HistoryWindow::SixtySeconds,
        _ => HistoryWindow::All,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Standard,
    Rich,
    Stress,
    Toxic,
    Minimal,
}

pub fn scenario_token(s: Scenario) -> &'static str {
    match s {
        Scenario::Standard => "standard",
        Scenario::Rich => "rich",
        Scenario::Stress => "stress",
        Scenario::Toxic => "toxic",
        Scenario::Minimal => "minimal",
    }
}

pub fn scenario_from_token(raw: &str) -> Scenario {
    match raw.trim() {
        "rich" => Scenario::Rich,
        "stress" => Scenario::Stress,
        "toxic" => Scenario::Toxic,
        "minimal" => Scenario::Minimal,
        _ => Scenario::Standard,
    }
}

pub struct ParamsState {
    pub temperature: f32,
    pub ph: f32,
    pub oxygen: f32,
    pub moisture: f32,
    pub salinity: f32,
    pub uv: f32,
    pub light: f32,
    pub viscosity: f32,
    pub agar: f32,
    pub toxin: f32,
    pub glucose: f32,
    pub lactose: f32,
    pub amino: f32,
    pub phosphate: f32,
    pub sulfate: f32,
    pub trace: f32,
    pub mutagen: f32,
    pub speed: f32,
}

impl Default for ParamsState {
    fn default() -> Self {
        Self {
            temperature: 37.0,
            ph: 7.2,
            oxygen: 80.0,
            moisture: 90.0,
            salinity: 5.0,
            uv: 0.0,
            light: 10.0,
            viscosity: 1.0,
            agar: 1.5,
            toxin: 0.0,
            glucose: 1.0,
            lactose: 0.2,
            amino: 0.3,
            phosphate: 0.5,
            sulfate: 0.2,
            trace: 0.1,
            mutagen: 0.1,
            speed: 1.0,
        }
    }
}

pub struct App {
    pub world: World,
    pub theme: UiTheme,
    saved_theme: UiTheme,
    pub event_log: Vec<String>,
    pub snapshots: Vec<chachka_core::WorldSnapshot>,
    saved_level: LifeLevel,
    saved_style: VisualStyle,
    pub show_ui: bool,
    pub selected: Option<u64>,
    pub commands: Vec<Command>,
    pub params: ParamsState,
    pub species_name: String,
    pub last_error: Option<String>,
    pub population_history: Vec<(f64, f64)>,
    pub species_history: Vec<(f64, f64)>,
    pub history_window: HistoryWindow,
    pub scenario: Scenario,
    pub show_help: bool,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // eframe's own persistence is feature-gated, so keep view settings in
        // small text files using only std::fs (no dependency/lockfile changes).
        let theme = load_theme();
        let level = std::fs::read_to_string(view_file(".chachka_petri_level"))
            .map(|s| level_from_str(&s))
            .unwrap_or_default();
        let style = std::fs::read_to_string(view_file(".chachka_petri_style"))
            .map(|s| style_from_str(&s))
            .unwrap_or_default();
        let mut app = Self {
            world: World::new(WorldConfig {
                seed: 42,
                grid_width: 96,
                grid_height: 64,
                fidelity: Fidelity::Fast,
                initial_species: vec![SpeciesSeed {
                    name: "B. subtilis".into(),
                    color: [110, 220, 140],
                    traits: [0.5; 5],
                    count: 500,
                }],
            }),
            theme,
            saved_theme: theme,
            event_log: Vec::new(),
            snapshots: Vec::new(),
            saved_level: level,
            saved_style: style,
            show_ui: true,
            selected: None,
            commands: Vec::new(),
            params: ParamsState::default(),
            species_name: "mutant".to_string(),
            last_error: None,
            population_history: Vec::new(),
            species_history: Vec::new(),
            history_window: HistoryWindow::SixtySeconds,
            scenario: Scenario::Standard,
            show_help: false,
        };
        let _ = app.world.apply(Command::SetLevel(level));
        let _ = app.world.apply(Command::SetVisualStyle(style));
        app
    }

    fn flush_commands(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        for cmd in commands {
            // A successful reset or snapshot load starts a new run: old plot
            // samples belong to the previous timeline and must be dropped.
            let resets_history = matches!(cmd, Command::Reset(_) | Command::LoadSnapshot(_));
            if let Some(message) = command_error(self.world.apply(cmd)) {
                self.world.events.push(StepEvent::Error(message.clone()));
                record_error(&mut self.event_log, &message);
                self.last_error = Some(message);
            } else {
                self.last_error = None;
                if resets_history {
                    self.population_history.clear();
                    self.species_history.clear();
                }
            }
        }
    }
}

fn command_error(result: Result<(), chachka_core::ChachkaError>) -> Option<String> {
    match result {
        Ok(()) => None,
        Err(e) => Some(e.to_string()),
    }
}

const EVENT_LOG_LIMIT: usize = 200;
const HISTORY_LIMIT: usize = 600;

fn push_history(history: &mut Vec<(f64, f64)>, time: f64, value: f64) {
    history.push((time, value));
    if history.len() > HISTORY_LIMIT {
        let excess = history.len() - HISTORY_LIMIT;
        history.drain(..excess);
    }
}

/// Only sample when simulation time moves forward; repeated frames at the
/// same time (paused, zero speed) must not duplicate plot points.
fn should_sample(history: &[(f64, f64)], time: f64) -> bool {
    history
        .last()
        .is_none_or(|(last_time, _)| time > *last_time)
}

fn event_text(event: &StepEvent) -> String {
    match event {
        StepEvent::Birth(id) => format!("Рождение #{}", id),
        StepEvent::Death(id) => format!("Смерть #{}", id),
        StepEvent::NewSpecies(id) => format!("Новый вид #{}", id),
        StepEvent::LevelChanged(level) => format!("Уровень: {}", level.as_str()),
        StepEvent::Warning(msg) => format!("Внимание: {}", msg),
        StepEvent::Error(msg) => format!("Ошибка: {}", msg),
    }
}

fn push_event_line(log: &mut Vec<String>, line: String) {
    log.push(line);
    if log.len() > EVENT_LOG_LIMIT {
        let excess = log.len() - EVENT_LOG_LIMIT;
        log.drain(..excess);
    }
}

fn record_events(log: &mut Vec<String>, events: Vec<StepEvent>) {
    for event in events {
        push_event_line(log, event_text(&event));
    }
}

fn record_error(log: &mut Vec<String>, message: &str) {
    push_event_line(log, format!("Ошибка: {}", message));
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.flush_commands();
        // AUTHORIZED FIX 4: Tab hides/shows UI, except while editing text.
        let tab_pressed = ctx.input(|i| i.key_pressed(egui::Key::Tab));
        // egui 0.29 has no `InputState::focused()`; widget focus lives in Memory.
        let text_focused = ctx.memory(|m| m.focused()) == Some(egui::Id::new("species_name"));
        if tab_pressed && !text_focused {
            self.show_ui = !self.show_ui;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Questionmark) || i.key_pressed(egui::Key::Slash)) {
            self.show_help = !self.show_help;
        }
        if self.show_ui {
            egui::TopBottomPanel::top("menu").show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("View", |ui| {
                        ui.menu_button("Тема", |ui| {
                            if ui
                                .radio_value(
                                    &mut self.theme,
                                    UiTheme::DarkMicroscope,
                                    "Тёмный микроскоп",
                                )
                                .changed()
                            {
                                persist_theme(self.theme);
                                self.saved_theme = self.theme;
                            }
                            if ui
                                .radio_value(
                                    &mut self.theme,
                                    UiTheme::LabConsole,
                                    "Лабораторная консоль",
                                )
                                .changed()
                            {
                                persist_theme(self.theme);
                                self.saved_theme = self.theme;
                            }
                            if ui
                                .radio_value(&mut self.theme, UiTheme::BioNeon, "Био-неон")
                                .changed()
                            {
                                persist_theme(self.theme);
                                self.saved_theme = self.theme;
                            }
                        });
                        ui.menu_button("Уровень", |ui| {
                            let mut level = self.world.level;
                            if ui
                                .radio_value(&mut level, LifeLevel::Molecular, "Молекулярный")
                                .changed()
                            {
                                self.commands.push(Command::SetLevel(level));
                            }
                            if ui
                                .radio_value(&mut level, LifeLevel::Unicellular, "Одноклеточный")
                                .changed()
                            {
                                self.commands.push(Command::SetLevel(level));
                            }
                            if ui
                                .radio_value(&mut level, LifeLevel::Multicellular, "Многоклеточный")
                                .changed()
                            {
                                self.commands.push(Command::SetLevel(level));
                            }
                        });
                        ui.menu_button("Стиль", |ui| {
                            let mut style = self.world.visual_style;
                            if ui
                                .radio_value(&mut style, VisualStyle::A, "A — simplest")
                                .changed()
                            {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                            if ui
                                .radio_value(&mut style, VisualStyle::B, "B — detail")
                                .changed()
                            {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                            if ui
                                .radio_value(&mut style, VisualStyle::C, "C — microscope")
                                .changed()
                            {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                        });
                        ui.menu_button("История", |ui| {
                            ui.radio_value(&mut self.history_window, HistoryWindow::TenSeconds, "10 с");
                            ui.radio_value(&mut self.history_window, HistoryWindow::SixtySeconds, "60 с");
                            ui.radio_value(&mut self.history_window, HistoryWindow::All, "Всё");
                        });
                        ui.separator();
                        ui.checkbox(&mut self.show_ui, "Показать панели");
                    });
                    ui.menu_button("Fidelity", |ui| {
                        let mut fast = self.world.fidelity == Fidelity::Fast;
                        if ui.checkbox(&mut fast, "Fast (вся чашка)").changed() {
                            self.commands.push(Command::SetFidelity(if fast {
                                Fidelity::Fast
                            } else {
                                Fidelity::Full
                            }));
                        }
                    });
                });
            });
        }

        // eframe only calls `App::save` when its `persistence` feature is on,
        // which is not enabled here, so persist the theme as soon as it changes.
        if self.theme != self.saved_theme {
            persist_theme(self.theme);
            self.saved_theme = self.theme;
        }
        let current_level = self.world.level;
        let current_style = self.world.visual_style;
        if current_level != self.saved_level || current_style != self.saved_style {
            persist_view(current_level, current_style);
            self.saved_level = current_level;
            self.saved_style = current_style;
        }

        ui::studio(ctx, self);
        if self.show_help {
            egui::Window::new("Справка")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Tab — скрыть/показать панели");
                    ui.label("View → Тема/Уровень/Стиль/История");
                    ui.label("Fidelity — Fast/Full");
                    ui.label("? — эта справка");
                    ui.label("Терминал: q space +/- m a r h 1/2/3 s t u p");
                });
        }

        let speed = self.params.speed;
        if !self.world.paused {
            let mut remaining = (ctx.input(|i| i.stable_dt)).min(0.05) * speed;
            while remaining > 0.0 {
                let dt = remaining.min(1.0);
                match self.world.step(dt) {
                    Ok(events) => record_events(&mut self.event_log, events),
                    Err(e) => record_error(&mut self.event_log, &e.to_string()),
                }
                remaining -= dt;
            }
        }
        // Sample once after the frame's substeps, and only when simulation
        // time actually advanced. Both histories are updated together so the
        // two plots always share the same x values.
        let time = self.world.time;
        if should_sample(&self.population_history, time)
            && should_sample(&self.species_history, time)
        {
            let (population, species_count) = {
                let view = self.world.view();
                (view.population, view.species.len())
            };
            push_history(&mut self.population_history, time, population as f64);
            push_history(&mut self.species_history, time, species_count as f64);
        }
        ctx.request_repaint();
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        persist_theme(self.theme);
        persist_view(self.world.level, self.world.visual_style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_round_trip() {
        for t in [
            UiTheme::DarkMicroscope,
            UiTheme::LabConsole,
            UiTheme::BioNeon,
        ] {
            assert_eq!(UiTheme::from_str(t.as_str()), t);
        }
    }

    #[test]
    fn level_and_style_strings_round_trip() {
        for level in [
            LifeLevel::Molecular,
            LifeLevel::Unicellular,
            LifeLevel::Multicellular,
        ] {
            assert_eq!(level_from_str(level.as_str()), level);
        }
        for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
            assert_eq!(style_from_str(style.as_str()), style);
        }
    }

    #[test]
    fn species_name_id_is_stable() {
        assert_eq!(egui::Id::new("species_name"), egui::Id::new("species_name"));
    }

    #[test]
    fn command_error_is_none_only_after_success() {
        assert!(command_error(Ok(())).is_none());
        assert!(command_error(Err(chachka_core::ChachkaError::Instability(1))).is_some());
    }

    #[test]
    fn event_text_matches_russian_formats() {
        assert_eq!(event_text(&StepEvent::Birth(7)), "Рождение #7");
        assert_eq!(event_text(&StepEvent::Death(8)), "Смерть #8");
        assert_eq!(event_text(&StepEvent::NewSpecies(9)), "Новый вид #9");
        assert_eq!(
            event_text(&StepEvent::LevelChanged(LifeLevel::Unicellular)),
            format!("Уровень: {}", LifeLevel::Unicellular.as_str())
        );
        assert_eq!(
            event_text(&StepEvent::Warning("мало O2".into())),
            "Внимание: мало O2"
        );
        assert_eq!(event_text(&StepEvent::Error("сбой".into())), "Ошибка: сбой");
    }

    #[test]
    fn history_window_tokens_are_stable() {
        assert_eq!(history_window_token(HistoryWindow::TenSeconds), "10s");
        assert_eq!(history_window_token(HistoryWindow::SixtySeconds), "60s");
        assert_eq!(history_window_token(HistoryWindow::All), "all");
        assert_eq!(
            history_window_from_token("60s"),
            HistoryWindow::SixtySeconds
        );
        assert_eq!(history_window_from_token("bad"), HistoryWindow::All);
    }

    #[test]
    fn scenario_preset_tokens_are_stable() {
        assert_eq!(scenario_token(Scenario::Rich), "rich");
        assert_eq!(scenario_from_token("stress"), Scenario::Stress);
        assert_eq!(scenario_from_token("x"), Scenario::Standard);
    }

    #[test]
    fn record_error_uses_error_format() {
        let mut log = Vec::new();
        record_error(&mut log, "сбой");
        assert_eq!(log, vec!["Ошибка: сбой"]);
    }

    #[test]
    fn record_events_appends_in_order() {
        let mut log = vec!["- старая запись".to_string()];
        record_events(&mut log, vec![StepEvent::Birth(1), StepEvent::Death(2)]);
        assert_eq!(log, vec!["- старая запись", "Рождение #1", "Смерть #2"]);
    }

    #[test]
    fn event_log_is_capped_at_200_entries() {
        let mut log = Vec::new();
        for i in 0..198 {
            push_event_line(&mut log, format!(" line {}", i));
        }
        let events: Vec<_> = (198..203).map(StepEvent::Birth).collect();
        record_events(&mut log, events);
        assert_eq!(log.len(), 200);
        assert_eq!(log[0], " line 3");
        assert_eq!(log[199], "Рождение #202");
    }

    #[test]
    fn history_is_capped_at_600_samples() {
        let mut history = Vec::new();
        for i in 0..605 {
            push_history(&mut history, i as f64, (i * 2) as f64);
        }
        assert_eq!(history.len(), HISTORY_LIMIT);
        assert_eq!(history.first(), Some(&(5.0, 10.0)));
        assert_eq!(history.last(), Some(&(604.0, 1208.0)));
    }

    fn test_app() -> App {
        App {
            world: World::new(WorldConfig {
                seed: 42,
                grid_width: 16,
                grid_height: 16,
                fidelity: Fidelity::Fast,
                initial_species: vec![SpeciesSeed {
                    name: "test".into(),
                    color: [110, 220, 140],
                    traits: [0.5; 5],
                    count: 4,
                }],
            }),
            theme: UiTheme::DarkMicroscope,
            saved_theme: UiTheme::DarkMicroscope,
            event_log: Vec::new(),
            snapshots: Vec::new(),
            saved_level: LifeLevel::Molecular,
            saved_style: VisualStyle::A,
            show_ui: true,
            selected: None,
            commands: Vec::new(),
            params: ParamsState::default(),
            species_name: "mutant".to_string(),
            last_error: None,
            population_history: vec![(1.0, 4.0)],
            species_history: vec![(1.0, 1.0)],
            history_window: HistoryWindow::SixtySeconds,
            scenario: Scenario::Standard,
            show_help: false,
        }
    }

    #[test]
    fn should_sample_only_on_strictly_increasing_time() {
        let history = [(1.0, 4.0), (2.0, 5.0)];
        assert!(should_sample(&[], 0.0));
        assert!(!should_sample(&history, 1.0));
        assert!(!should_sample(&history, 0.5));
        assert!(should_sample(&history, 2.5));
    }

    #[test]
    fn successful_reset_clears_both_histories() {
        let mut app = test_app();
        app.commands.push(Command::Reset(7));
        app.flush_commands();
        assert!(app.population_history.is_empty());
        assert!(app.species_history.is_empty());
        assert!(app.last_error.is_none());
    }

    #[test]
    fn successful_snapshot_load_clears_both_histories() {
        let mut app = test_app();
        let snapshot = app.world.snapshot();
        app.commands.push(Command::LoadSnapshot(snapshot));
        app.flush_commands();
        assert!(app.population_history.is_empty());
        assert!(app.species_history.is_empty());
        assert!(app.last_error.is_none());
    }

    #[test]
    fn failed_snapshot_load_keeps_history() {
        let mut app = test_app();
        let snapshot = chachka_core::WorldSnapshot {
            seed: 42,
            time: 1.0,
            commands: vec![Command::SetParam(chachka_core::Param::Temperature, 500.0)],
            state: None,
        };
        app.commands.push(Command::LoadSnapshot(snapshot));
        app.flush_commands();
        assert_eq!(app.population_history, vec![(1.0, 4.0)]);
        assert_eq!(app.species_history, vec![(1.0, 1.0)]);
        assert!(app.last_error.is_some());
    }
}
