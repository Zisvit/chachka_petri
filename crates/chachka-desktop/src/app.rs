use crate::ui;
use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Layout {
    #[default]
    Laboratory,
    Microscope,
}

impl Layout {
    fn as_str(&self) -> &'static str {
        match self {
            Layout::Laboratory => "laboratory",
            Layout::Microscope => "microscope",
        }
    }

    // Deliberately total: anything unknown falls back to the default layout.
    #[allow(clippy::should_implement_trait)]
    fn from_str(value: &str) -> Self {
        match value.trim() {
            "microscope" => Layout::Microscope,
            _ => Layout::Laboratory,
        }
    }
}

fn layout_path() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".chachka_petri_layout")
}

fn persist_layout(layout: Layout) {
    if let Some(parent) = layout_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(layout_path(), layout.as_str());
}

pub struct ParamsState {
    pub temperature: f32, pub ph: f32, pub oxygen: f32, pub moisture: f32,
    pub salinity: f32, pub uv: f32, pub light: f32, pub viscosity: f32,
    pub agar: f32, pub toxin: f32,
    pub glucose: f32, pub lactose: f32, pub amino: f32,
    pub phosphate: f32, pub sulfate: f32, pub trace: f32,
    pub mutagen: f32, pub speed: f32,
}

impl Default for ParamsState {
    fn default() -> Self {
        Self {
            temperature: 37.0, ph: 7.2, oxygen: 80.0, moisture: 90.0,
            salinity: 5.0, uv: 0.0, light: 10.0, viscosity: 1.0, agar: 1.5,
            toxin: 0.0, glucose: 1.0, lactose: 0.2, amino: 0.3,
            phosphate: 0.5, sulfate: 0.2, trace: 0.1, mutagen: 0.1, speed: 1.0,
        }
    }
}

pub struct App {
    pub world: World,
    pub layout: Layout,
    saved_layout: Layout,
    pub show_ui: bool,
    pub selected: Option<u64>,
    pub commands: Vec<Command>,
    pub params: ParamsState,
    pub species_name: String,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // eframe's own persistence is feature-gated, so keep the layout in a
        // small text file using only std::fs (no dependency/lockfile changes).
        let layout = std::fs::read_to_string(layout_path())
            .map(|s| Layout::from_str(&s))
            .unwrap_or_default();
        Self {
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
            layout,
            saved_layout: layout,
            show_ui: true,
            selected: None,
            commands: Vec::new(),
            params: ParamsState::default(),
            species_name: "mutant".to_string(),
        }
    }

    fn flush_commands(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        for cmd in commands {
            if let Err(e) = self.world.apply(cmd) {
                self.world.events.push(chachka_core::StepEvent::Error(e.to_string()));
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.flush_commands();
        // AUTHORIZED FIX 4: Tab hides/shows UI, except while editing text.
        let tab_pressed = ctx.input(|i| i.key_pressed(egui::Key::Tab));
        // egui 0.29 has no `InputState::focused()`; widget focus lives in Memory.
        let text_focused = ctx.memory(|m| m.focused()).is_some();
        if tab_pressed && !text_focused {
            self.show_ui = !self.show_ui;
        }
        if self.show_ui {
            egui::TopBottomPanel::top("menu").show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("View", |ui| {
                        ui.radio_value(&mut self.layout, Layout::Laboratory, "Лаборатория");
                        ui.radio_value(&mut self.layout, Layout::Microscope, "Микроскоп");
                        ui.separator();
                        ui.checkbox(&mut self.show_ui, "Показать панели");
                    });
                    ui.menu_button("Fidelity", |ui| {
                        let mut fast = self.world.fidelity == Fidelity::Fast;
                        if ui.checkbox(&mut fast, "Fast (вся чашка)").changed() {
                            self.commands.push(Command::SetFidelity(
                                if fast { Fidelity::Fast } else { Fidelity::Full }
                            ));
                        }
                    });
                });
            });
        }

        // eframe only calls `App::save` when its `persistence` feature is on,
        // which is not enabled here, so persist the layout as soon as it changes.
        if self.layout != self.saved_layout {
            persist_layout(self.layout);
            self.saved_layout = self.layout;
        }

        match self.layout {
            Layout::Laboratory => ui::laboratory(ctx, self),
            Layout::Microscope => ui::microscope(ctx, self),
        }

        let speed = self.params.speed;
        if !self.world.paused {
            let dt = (ctx.input(|i| i.stable_dt)).min(0.05) * speed;
            let _ = self.world.step(dt);
        }
        ctx.request_repaint();
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        persist_layout(self.layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::DeserializeOwned;

    fn assert_serde<T: Serialize + DeserializeOwned>() {}

    #[test]
    fn layout_defaults_to_laboratory() {
        assert_eq!(Layout::default(), Layout::Laboratory);
        assert_serde::<Layout>();
    }

    #[test]
    fn layout_string_round_trip() {
        for layout in [Layout::Laboratory, Layout::Microscope] {
            assert_eq!(Layout::from_str(layout.as_str()), layout);
        }
    }

    #[test]
    fn unknown_layout_string_defaults_to_laboratory() {
        assert_eq!(Layout::from_str("nonsense"), Layout::Laboratory);
        assert_eq!(Layout::from_str(""), Layout::Laboratory);
    }
}
