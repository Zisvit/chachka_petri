use crate::{App, ParamsState};
use chachka_core::{Command, Param, SpeciesSeed, Substrate, Trait};
use egui::Ui;

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.add(egui::Slider::new(value, range).text(label))
        .changed()
}

// Snapshot of the species data used by the analytics and inspector panels.
// Cloning it ends the immutable WorldView borrow before commands are queued.
type SpeciesRow = (u32, String, [u8; 3], usize, [f32; 5]);

fn species_rows(app: &App) -> Vec<SpeciesRow> {
    app.world
        .view()
        .species
        .iter()
        .map(|s| (s.id, s.name.clone(), s.color, s.population, s.traits))
        .collect()
}

pub fn environment(ui: &mut Ui, p: &mut ParamsState, commands: &mut Vec<Command>) {
    ui.heading("Среда");
    if slider(ui, "Температура, C", &mut p.temperature, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Temperature, p.temperature));
    }
    if slider(ui, "pH", &mut p.ph, 0.0..=14.0) {
        commands.push(Command::SetParam(Param::Ph, p.ph));
    }
    if slider(ui, "O2, %", &mut p.oxygen, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Oxygen, p.oxygen));
    }
    if slider(ui, "Влажность, %", &mut p.moisture, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Moisture, p.moisture));
    }
    if slider(ui, "Соль, %", &mut p.salinity, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Salinity, p.salinity));
    }
    if slider(ui, "УФ", &mut p.uv, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Uv, p.uv));
    }
    if slider(ui, "Свет", &mut p.light, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Light, p.light));
    }
    if slider(ui, "Вязкость", &mut p.viscosity, 0.0..=10.0) {
        commands.push(Command::SetParam(Param::Viscosity, p.viscosity));
    }
    if slider(ui, "Агар", &mut p.agar, 0.0..=10.0) {
        commands.push(Command::SetParam(Param::Agar, p.agar));
    }
    if slider(ui, "Токсин", &mut p.toxin, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Toxin, p.toxin));
    }
    ui.separator();
}

pub fn chemistry(ui: &mut Ui, p: &mut ParamsState, commands: &mut Vec<Command>) {
    ui.heading("Химия");
    let rows = [
        ("Глюкоза", Substrate::Glucose, &mut p.glucose),
        ("Лактоза", Substrate::Lactose, &mut p.lactose),
        ("Аминокислоты", Substrate::AminoAcids, &mut p.amino),
        ("Фосфаты", Substrate::Phosphate, &mut p.phosphate),
        ("Сульфаты", Substrate::Sulfate, &mut p.sulfate),
        ("Микроэлементы", Substrate::TraceElements, &mut p.trace),
    ];
    for (label, substrate, value) in rows {
        if slider(ui, label, value, 0.0..=10.0) {
            commands.push(Command::SetSubstrate(substrate, *value));
        }
    }
    ui.separator();
}

pub fn genetics(ui: &mut Ui, app: &mut App) {
    ui.heading("Генетика и эволюция");
    let mut auto_level = app.world.auto_level;
    if ui.checkbox(&mut auto_level, "Автоуровень").changed() {
        app.commands.push(Command::SetAutoLevel(auto_level));
    }
    ui.add(egui::Slider::new(&mut app.params.mutagen, 0.0..=0.5).text("Сила мутагена"));
    if ui.button("Ввести мутаген").clicked() {
        app.commands.push(Command::InjectMutagen {
            strength: app.params.mutagen,
            region: None,
        });
    }
    if ui.button("Добавить штамм").clicked() {
        app.commands.push(Command::AddSpecies(SpeciesSeed {
            name: app.species_name.clone(),
            color: [200, 120, 220],
            traits: [0.4, 0.6, 0.3, 0.7, 0.2],
            count: 50,
        }));
    }
    egui::TextEdit::singleline(&mut app.species_name)
        .id(egui::Id::new("species_name"))
        .show(ui);
    if ui.button("Скрестить выбранных").clicked() {
        if let Some(id) = app.selected {
            if let Some(other) = app
                .world
                .organisms
                .iter()
                .find(|o| o.id != id)
                .map(|o| o.id)
            {
                app.commands.push(Command::Cross { a: id, b: other });
            }
        }
    }
    for (label, trait_) in [
        ("Отбор: рост", Trait::GrowthRate),
        ("Отбор: стресс", Trait::StressResistance),
        ("Отбор: подвижность", Trait::Motility),
        ("Отбор:усвоение", Trait::SubstrateAffinity),
        ("Отбор: токсин", Trait::ToxinResistance),
    ] {
        if ui.button(label).clicked() {
            app.commands.push(Command::SelectFor {
                r#trait: trait_,
                intensity: 0.05,
            });
        }
    }
    ui.separator();
}

pub fn time(ui: &mut Ui, app: &mut App) {
    ui.horizontal(|ui| {
        if ui
            .button(if app.world.paused { "▶" } else { "⏸" })
            .clicked()
        {
            app.commands.push(if app.world.paused {
                Command::Resume
            } else {
                Command::Pause
            });
        }
        if ui.button("Шаг").clicked() {
            let _ = app.world.step_once(0.05);
        }
        // AUTHORIZED FIX 3: send the speed change to the core.
        if ui
            .add(egui::Slider::new(&mut app.params.speed, 0.1..=100.0).text("Скорость"))
            .changed()
        {
            app.commands.push(Command::SetSpeed(app.params.speed));
        }
        ui.label(format!("t = {:.1}", app.world.time));
        if ui.button("Сброс").clicked() {
            app.params = ParamsState::default();
            app.commands.push(Command::Reset(42));
        }
    });
}

pub fn analytics(ui: &mut Ui, app: &mut App) {
    ui.heading("Аналитика");
    if let Some(error) = &app.last_error {
        ui.colored_label(egui::Color32::RED, format!("Ошибка: {}", error));
    }
    {
        let view = app.world.view();
        ui.label(format!("Уровень: {}", view.level.as_str()));
        ui.label(format!("Стиль: {}", view.visual_style.as_str()));
        ui.label(format!("Сложность: {:.2}", view.complexity));
        ui.label(format!("Поколения: {}", view.generations));
        ui.label(format!("Лимитирующий фактор: {}", view.limiting_factor));
        ui.label(format!(
            "Автоуровень: {}",
            if view.auto_level { "вкл" } else { "выкл" }
        ));
        match view.level {
            chachka_core::LifeLevel::Molecular => {
                ui.label(format!("Молекул: {}", view.molecules.len()));
            }
            chachka_core::LifeLevel::Unicellular => {
                ui.label(format!("Клеток: {}", view.cells.len()));
            }
            chachka_core::LifeLevel::Multicellular => {
                ui.label(format!("Колоний: {}", view.colonies.len()));
            }
        }
        ui.label(format!("Особей: {}", view.population));
        ui.label(format!("Видов: {}", view.species.len()));
        ui.label(format!(
            "t = {:.1}  T = {:.1}  pH = {:.1}",
            view.time, view.temperature, view.ph
        ));
    }
    ui.separator();
    // Snapshot the species before rendering the list: the view borrow ends
    // here, so the rename buttons can queue commands without a borrow clash.
    let species = species_rows(app);
    let max_points = match app.history_window {
        crate::app::HistoryWindow::TenSeconds => 600,
        crate::app::HistoryWindow::SixtySeconds => 3600,
        crate::app::HistoryWindow::All => usize::MAX,
    };
    let pop_points: Vec<[f64; 2]> = app
        .population_history
        .iter()
        .rev()
        .take(max_points)
        .rev()
        .map(|(t, p)| [*t, *p])
        .collect();
    let species_points: Vec<[f64; 2]> = app
        .species_history
        .iter()
        .rev()
        .take(max_points)
        .rev()
        .map(|(t, p)| [*t, *p])
        .collect();
    ui.label("Популяция");
    egui_plot::Plot::new("population")
        .height(140.0)
        .show(ui, |plot_ui| {
            plot_ui.line(egui_plot::Line::new(pop_points).name("population"));
        });
    ui.label("Виды");
    egui_plot::Plot::new("species")
        .height(140.0)
        .show(ui, |plot_ui| {
            plot_ui.line(egui_plot::Line::new(species_points).name("species"));
        });
    ui.separator();
    for (id, name, color, population, _) in &species {
        let new_name = if app.species_name.is_empty() {
            format!("strain-{}", id)
        } else {
            app.species_name.clone()
        };
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::from_rgb(color[0], color[1], color[2]), "●");
            ui.label(format!("{} — {} ({})", name, population, id));
            if ui.small_button("переименовать").clicked() {
                app.commands.push(Command::NameSpecies {
                    id: *id,
                    name: new_name,
                });
            }
        });
    }
}

pub fn left_docks(ui: &mut Ui, app: &mut App) {
    egui::CollapsingHeader::new("Среда")
        .default_open(true)
        .show(ui, |ui| environment(ui, &mut app.params, &mut app.commands));
    egui::CollapsingHeader::new("Химия")
        .default_open(false)
        .show(ui, |ui| chemistry(ui, &mut app.params, &mut app.commands));
    egui::CollapsingHeader::new("Генетика")
        .default_open(false)
        .show(ui, |ui| genetics(ui, app));
    egui::CollapsingHeader::new("Пресеты")
        .default_open(false)
        .show(ui, |ui| presets(ui, app));
    egui::CollapsingHeader::new("История")
        .default_open(false)
        .show(ui, |ui| history(ui, app));
}

pub fn right_docks(ui: &mut Ui, app: &mut App) {
    egui::CollapsingHeader::new("Аналитика")
        .default_open(true)
        .show(ui, |ui| analytics(ui, app));
    egui::CollapsingHeader::new("Инспектор")
        .default_open(false)
        .show(ui, |ui| inspector(ui, app));
}

pub fn bottom_dock(ui: &mut Ui, app: &mut App) {
    time(ui, app);
    ui.separator();
    ui.label("События");
    egui::ScrollArea::vertical()
        .max_height(90.0)
        .show(ui, |ui| {
            for line in app.event_log.iter().rev() {
                ui.label(line);
            }
        });
}

fn apply_scenario(app: &mut App, scenario: crate::app::Scenario) {
    let (temp, ph, oxygen, toxin) = match scenario {
        crate::app::Scenario::Standard => (37.0, 7.2, 80.0, 0.0),
        crate::app::Scenario::Rich => (37.0, 7.0, 90.0, 0.0),
        crate::app::Scenario::Stress => (45.0, 5.5, 30.0, 20.0),
        crate::app::Scenario::Toxic => (37.0, 6.5, 40.0, 70.0),
        crate::app::Scenario::Minimal => (30.0, 7.5, 20.0, 0.0),
    };
    app.params.temperature = temp;
    app.params.ph = ph;
    app.params.oxygen = oxygen;
    app.params.toxin = toxin;
    app.commands
        .push(Command::SetParam(Param::Temperature, temp));
    app.commands.push(Command::SetParam(Param::Ph, ph));
    app.commands.push(Command::SetParam(Param::Oxygen, oxygen));
    app.commands.push(Command::SetParam(Param::Toxin, toxin));
}

fn presets(ui: &mut Ui, app: &mut App) {
    egui::ComboBox::from_label("Сценарий")
        .selected_text(match app.scenario {
            crate::app::Scenario::Standard => "Стандарт",
            crate::app::Scenario::Rich => "Богатая",
            crate::app::Scenario::Stress => "Стресс",
            crate::app::Scenario::Toxic => "Токсичная",
            crate::app::Scenario::Minimal => "Минимальная",
        })
        .show_ui(ui, |ui| {
            for (label, scenario) in [
                ("Стандарт", crate::app::Scenario::Standard),
                ("Богатая", crate::app::Scenario::Rich),
                ("Стресс", crate::app::Scenario::Stress),
                ("Токсичная", crate::app::Scenario::Toxic),
                ("Минимальная", crate::app::Scenario::Minimal),
            ] {
                if ui
                    .selectable_value(&mut app.scenario, scenario, label)
                    .changed()
                {
                    apply_scenario(app, scenario);
                }
            }
        });
    let presets: [(&str, crate::app::Scenario); 5] = [
        ("Стандарт", crate::app::Scenario::Standard),
        ("Богатая", crate::app::Scenario::Rich),
        ("Стресс", crate::app::Scenario::Stress),
        ("Токсичная", crate::app::Scenario::Toxic),
        ("Минимальная", crate::app::Scenario::Minimal),
    ];
    for (name, scenario) in presets {
        if ui.button(name).clicked() {
            app.scenario = scenario;
            apply_scenario(app, scenario);
        }
    }
}

fn history(ui: &mut Ui, app: &mut App) {
    if ui.button("Снимок").clicked() && app.snapshots.len() < 3 {
        app.snapshots.push(app.world.snapshot());
    }
    let mut load: Option<usize> = None;
    for (i, _) in app.snapshots.iter().enumerate() {
        if ui.button(format!("Загрузить #{}", i + 1)).clicked() {
            load = Some(i);
        }
    }
    if let Some(i) = load {
        if let Some(snapshot) = app.snapshots.get(i).cloned() {
            app.commands.push(Command::LoadSnapshot(snapshot));
        }
    }
    if ui.button("Записать replay").clicked() {
        let journal = app.world.snapshot().commands;
        let _ = std::fs::write(
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".chachka_petri_replay.txt"),
            format!("{:?}", journal),
        );
    }
}

fn inspector(ui: &mut Ui, app: &mut App) {
    if let Some(id) = app.selected {
        if let Some(o) = app.world.organisms.iter().find(|o| o.id == id) {
            ui.label(format!(
                "Агент #{}: вид {}, масса {:.2}, энергия {:.2}, возраст {:.1}",
                o.id, o.species_id, o.mass, o.energy, o.age
            ));
            ui.label(format!("Геном: {:?}", o.genome.traits));
        }
    } else {
        ui.label("Кликни организм в чашке");
    }
    ui.separator();
    let (molecules, cells, colonies) = {
        let view = app.world.view();
        (view.molecules.len(), view.cells.len(), view.colonies.len())
    };
    ui.label(format!("Молекул: {}", molecules));
    ui.label(format!("Клеток: {}", cells));
    ui.label(format!("Колоний: {}", colonies));
    ui.separator();
    ui.label("Сравнение штаммов");
    egui::Grid::new("strain_comparison")
        .striped(true)
        .show(ui, |ui| {
            ui.label("Штамм");
            ui.label("Число");
            for heading in ["Рост", "Стресс", "Подвижн.", "Усвоение", "Токсин"]
            {
                ui.label(heading);
            }
            ui.end_row();
            for (_, name, color, population, traits) in species_rows(app) {
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(color[0], color[1], color[2]), "●");
                    ui.label(name);
                });
                ui.label(population.to_string());
                for value in traits {
                    ui.label(format!("{:.2}", value));
                }
                ui.end_row();
            }
        });
}
