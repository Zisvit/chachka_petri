mod app;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "chachka_petri",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
