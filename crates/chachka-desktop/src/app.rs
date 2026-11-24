use crate::ui;
use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Layout {
    #[default]
    Laboratory,
    Microscope,
}

impl Layout {
    fn storage_key(self) -> &'static str {
        match self {
            Layout::Laboratory => "laboratory",
            Layout::Microscope => "microscope",
        }
    }
}

fn layout_from_key(key: &str) -> Option<Layout> {
    match key {
        "laboratory" => Some(Layout::Laboratory),
        "microscope" => Some(Layout::Microscope),
        _ => None,
    }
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
    pub show_ui: bool,
    pub selected: Option<u64>,
    pub commands: Vec<Command>,
    pub params: ParamsState,
    pub species_name: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // `eframe::get_value` is gated behind the `persistence` feature, which is
        // not enabled here (enabling it would add `ron`/`home` to the pinned
        // Cargo.lock). Use the plain Storage string API instead.
        let layout = cc.storage
            .and_then(|s| s.get_string("layout"))
            .and_then(|v| layout_from_key(&v))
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

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("layout", self.layout.storage_key().to_string());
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
    fn layout_storage_keys_round_trip() {
        for layout in [Layout::Laboratory, Layout::Microscope] {
            assert_eq!(layout_from_key(layout.storage_key()), Some(layout));
        }
        assert_eq!(layout_from_key("nonsense"), None);
    }
}
