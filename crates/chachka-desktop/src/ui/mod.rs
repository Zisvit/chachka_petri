pub mod panels;
pub mod petri;

use crate::App;
use egui::{CentralPanel, Context, SidePanel, TopBottomPanel};

pub fn laboratory(ctx: &Context, app: &mut App) {
    if app.show_ui {
        SidePanel::left("left").show(ctx, |ui| {
            panels::environment(ui, &mut app.params, &mut app.commands);
            panels::chemistry(ui, &mut app.params, &mut app.commands);
            panels::genetics(ui, app);
        });
    }
    CentralPanel::default().show(ctx, |ui| {
        petri::show(ui, app);
        if app.show_ui {
            TopBottomPanel::bottom("time").show_inside(ui, |ui| panels::time(ui, app));
        }
    });
    if app.show_ui {
        SidePanel::right("right").show(ctx, |ui| panels::analytics(ui, app));
    }
}

pub fn microscope(ctx: &Context, app: &mut App) {
    CentralPanel::default().show(ctx, |ui| {
        petri::show(ui, app);
    });
    if app.show_ui {
        SidePanel::right("drawer").show(ctx, |ui| {
            panels::environment(ui, &mut app.params, &mut app.commands);
            panels::chemistry(ui, &mut app.params, &mut app.commands);
            panels::genetics(ui, app);
            panels::analytics(ui, app);
            panels::time(ui, app);
        });
    }
}
