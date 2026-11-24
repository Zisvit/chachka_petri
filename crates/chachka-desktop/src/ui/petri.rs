use crate::App;
use egui::{Color32, Painter, Pos2};

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let (rect, response) = ui.allocate_exact_size(
        ui.available_size_before_wrap(),
        egui::Sense::click_and_drag(),
    );
    let painter = Painter::new(ui.ctx().clone(), ui.layer_id(), rect);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.46;
    painter.circle_filled(center, radius, Color32::from_rgb(12, 28, 18));
    painter.circle_stroke(
        center, radius,
        egui::Stroke::new(2.0, Color32::from_rgb(90, 127, 106)),
    );

    let view = app.world.view();
    let w = view.field_width as f32;
    let h = view.field_height as f32;

    // Nutrient heatmap layer.
    for (i, value) in view.substrate.iter().enumerate() {
        if *value < 0.05 { continue; }
        let x = (i % view.field_width) as f32;
        let y = (i / view.field_width) as f32;
        let p = Pos2::new(
            center.x + (x / w - 0.5) * radius * 2.0,
            center.y + (y / h - 0.5) * radius * 2.0,
        );
        let intensity = (*value / 2.0).clamp(0.0, 1.0);
        painter.circle_filled(
            p, 2.0,
            Color32::from_rgba_unmultiplied(80, 160, 90, (intensity * 60.0) as u8),
        );
    }

    // Colonies, one dot per organism (sampled for performance).
    let step = (view.organisms.len() / 3000).max(1);
    for o in view.organisms.iter().step_by(step) {
        let color = view.species.iter()
            .find(|s| s.id == o.species_id)
            .map(|s| Color32::from_rgb(s.color[0], s.color[1], s.color[2]))
            .unwrap_or(Color32::LIGHT_GREEN);
        let p = Pos2::new(
            center.x + (o.x / w - 0.5) * radius * 2.0,
            center.y + (o.y / h - 0.5) * radius * 2.0,
        );
        painter.circle_filled(p, 1.5, color);
    }

    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let nx = (pos.x - center.x) / (radius * 2.0) + 0.5;
            let ny = (pos.y - center.y) / (radius * 2.0) + 0.5;
            if (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny) {
                let tx = nx * w;
                let ty = ny * h;
                app.selected = app.world.organisms.iter()
                    .min_by(|a, b| {
                        let da = (a.x - tx).powi(2) + (a.y - ty).powi(2);
                        let db = (b.x - tx).powi(2) + (b.y - ty).powi(2);
                        da.partial_cmp(&db).unwrap()
                    })
                    .map(|o| o.id);
            }
        }
    }

    // Zoom with scroll wheel.
    let zoom = ui.ctx().input(|i| i.smooth_scroll_delta.y);
    if zoom.abs() > 0.0 {
        ui.ctx().set_zoom_factor(ui.ctx().zoom_factor() + zoom * 0.001);
    }
}
