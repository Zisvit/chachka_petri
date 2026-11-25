use crate::{App, ParamsState};
use chachka_core::{Command, Param, SpeciesSeed, Substrate, Trait};
use egui::Ui;

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.add(egui::Slider::new(value, range).text(label))
        .changed()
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
    let view = app.world.view();
    ui.label(format!("Уровень: {}", view.level.as_str()));
    ui.label(format!("Стиль: {}", view.visual_style.as_str()));
    ui.label(format!("Сложность: {:.2}", view.complexity));
    ui.label(format!("Поколения: {}", view.generations));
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
    ui.separator();
    for s in view.species {
        ui.horizontal(|ui| {
            ui.colored_label(
                egui::Color32::from_rgb(s.color[0], s.color[1], s.color[2]),
                "●",
            );
            ui.label(format!("{} — {} ({})", s.name, s.population, s.id));
        });
    }
}
