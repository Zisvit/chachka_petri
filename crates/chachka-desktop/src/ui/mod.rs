pub mod panels;
pub mod petri;

use crate::App;
use egui::{Context, TopBottomPanel};

pub fn studio(ctx: &Context, app: &mut App) {
    if app.show_ui {
        egui::SidePanel::left("left_dock")
            .resizable(true)
            .default_width(280.0)
            .show(ctx, |ui| {
                ui.heading("Панели");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    panels::left_docks(ui, app);
                });
            });

        egui::SidePanel::right("right_dock")
            .resizable(true)
            .default_width(320.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    panels::right_docks(ui, app);
                });
            });
    }

    egui::CentralPanel::default().show(ctx, |ui| {
        petri::show(ui, app);
        if app.show_ui {
            TopBottomPanel::bottom("bottom_dock")
                .resizable(true)
                .default_height(160.0)
                .show_inside(ui, |ui| {
                    panels::bottom_dock(ui, app);
                });
        }
    });
}
