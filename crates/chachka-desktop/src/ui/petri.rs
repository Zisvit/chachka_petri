use crate::App;
use chachka_core::life::{CellBody, Colony, ColonyKind};
use chachka_core::{LifeLevel, UiTheme, VisualStyle};
use egui::{Color32, Painter, Pos2, Stroke, Vec2};

fn palette(theme: UiTheme) -> (Color32, Color32, Color32) {
    match theme {
        UiTheme::DarkMicroscope => (
            Color32::from_rgb(12, 28, 18),
            Color32::from_rgb(90, 127, 106),
            Color32::from_rgb(127, 224, 160),
        ),
        UiTheme::LabConsole => (
            Color32::from_rgb(20, 26, 34),
            Color32::from_rgb(150, 160, 175),
            Color32::from_rgb(230, 180, 90),
        ),
        UiTheme::BioNeon => (
            Color32::from_rgb(14, 10, 28),
            Color32::from_rgb(120, 90, 200),
            Color32::from_rgb(80, 230, 255),
        ),
    }
}

pub fn style_label(level: LifeLevel, style: VisualStyle) -> &'static str {
    use chachka_core::{LifeLevel, VisualStyle};
    match (level, style) {
        (LifeLevel::Molecular, VisualStyle::A) => "Молекулы",
        (LifeLevel::Molecular, VisualStyle::B) => "Везикулы",
        (LifeLevel::Molecular, VisualStyle::C) => "Оба слоя",
        (LifeLevel::Unicellular, VisualStyle::A) => "Кокки",
        (LifeLevel::Unicellular, VisualStyle::B) => "Органеллы",
        (LifeLevel::Unicellular, VisualStyle::C) => "Микроскоп",
        (LifeLevel::Multicellular, VisualStyle::A) => "Кластеры",
        (LifeLevel::Multicellular, VisualStyle::B) => "Филаменты",
        (LifeLevel::Multicellular, VisualStyle::C) => "Ткани",
    }
}

pub fn indicator_text(level: LifeLevel, style: VisualStyle) -> String {
    format!("{} · Стиль: {}", level.as_str(), style_label(level, style))
}

pub fn granule_positions(center: Pos2, radius: f32, count: u8) -> Vec<Pos2> {
    if count == 0 {
        return Vec::new();
    }
    (0..count)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / count as f32;
            let r = radius * 0.45;
            Pos2::new(center.x + angle.cos() * r, center.y + angle.sin() * r)
        })
        .collect()
}

fn shade(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (color.r() as f32 * factor) as u8,
        (color.g() as f32 * factor) as u8,
        (color.b() as f32 * factor) as u8,
        color.a(),
    )
}

fn map(center: Pos2, radius: f32, x: f32, y: f32, w: f32, h: f32) -> Pos2 {
    if w <= 0.0 || h <= 0.0 || radius <= 0.0 {
        return center;
    }
    Pos2::new(
        center.x + (x / w - 0.5) * radius * 2.0,
        center.y + (y / h - 0.5) * radius * 2.0,
    )
}

fn animation_phase(time: f32, speed: f32) -> f32 {
    if !time.is_finite() || !speed.is_finite() {
        return 0.0;
    }
    (time * (2.0 + speed.clamp(0.0, 10.0))) % std::f32::consts::TAU
}

fn draw_reaction_link(painter: &Painter, from: Pos2, to: Pos2, color: Color32) {
    let dim = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90);
    painter.line_segment([from, to], Stroke::new(1.0, dim));
    let angle = (to.y - from.y).atan2(to.x - from.x);
    for delta in [-0.4_f32, 0.4_f32] {
        let a = angle + delta;
        let tip = Pos2::new(to.x - 6.0 * a.cos(), to.y - 6.0 * a.sin());
        painter.line_segment([tip, to], Stroke::new(1.0, dim));
    }
}

fn draw_body(
    painter: &Painter,
    p: Pos2,
    cell: &CellBody,
    color: Color32,
    style: VisualStyle,
    phase: f32,
) {
    let r = cell.radius * (1.0 + phase.sin() * 0.03);
    match style {
        VisualStyle::A => {
            painter.circle_filled(p, r * 0.7, shade(color, 0.9));
            painter.circle_stroke(p, r * 0.7, Stroke::new(1.0 + phase.cos().abs() * 0.15, shade(color, 1.2)));
        }
        VisualStyle::B => {
            painter.circle_filled(p, r, shade(color, 0.35));
            painter.circle_stroke(p, r, Stroke::new(1.5, color));
            for g in granule_positions(p, r, cell.granules) {
                painter.circle_filled(g, 1.2, shade(color, 1.4));
            }
            let tail = Vec2::new(-4.0 - cell.flagellum * 3.0, cell.flagellum * 2.0);
            painter.line_segment(
                [p + Vec2::new(r, 0.0), p + Vec2::new(r, 0.0) + tail],
                Stroke::new(1.0, shade(color, 0.8)),
            );
        }
        VisualStyle::C => {
            painter.circle_filled(p, r * 1.4, shade(color, 0.12));
            painter.circle_filled(p, r, shade(color, 0.30));
            painter.circle_stroke(p, r, Stroke::new(2.0, color));
            for g in granule_positions(p, r, cell.granules.max(2)) {
                painter.circle_filled(g, 1.5, shade(color, 1.5));
            }
        }
    }
}

fn draw_colony(
    painter: &Painter,
    colony: &Colony,
    color: Color32,
    w: f32,
    h: f32,
    center: Pos2,
    radius: f32,
    phase: f32,
) {
    let p = map(center, radius, colony.x, colony.y, w, h);
    let pulse = 1.0 + phase.sin() * 0.02;
    match colony.kind {
        ColonyKind::Cluster => {
            let r = (4.0 + colony.members.len() as f32 * 0.7) * pulse;
            painter.circle_filled(p, r, shade(color, 0.25));
            painter.circle_stroke(p, r, Stroke::new(1.5, color));
            for g in granule_positions(p, r * 0.7, (colony.members.len().min(8)) as u8) {
                painter.circle_filled(g, 2.0, shade(color, 1.3));
            }
        }
        ColonyKind::Filament => {
            let count = colony.members.len().min(8) as f32;
            for i in 0..colony.members.len().min(8) {
                let q = Pos2::new(p.x - count * 2.5 + i as f32 * 5.0, p.y);
                painter.circle_filled(q, 3.0, shade(color, 0.5));
                painter.circle_stroke(q, 3.0, Stroke::new(1.0, color));
                if i > 0 {
                    painter.line_segment(
                        [Pos2::new(q.x - 5.0, q.y), q],
                        Stroke::new(1.0, shade(color, 0.8)),
                    );
                }
            }
        }
        ColonyKind::Tissue => {
            let r = 6.0 + colony.members.len() as f32;
            painter.circle_filled(p, r, shade(color, 0.18));
            painter.circle_stroke(p, r, Stroke::new(2.0, shade(color, 1.2)));
            for g in granule_positions(p, r * 0.6, (colony.members.len().min(10)) as u8) {
                painter.circle_filled(g, 2.5, shade(color, 1.4));
            }
        }
    }
}

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let (bg, border, accent) = palette(app.theme);
    let (rect, response) = ui.allocate_exact_size(
        ui.available_size_before_wrap(),
        egui::Sense::click_and_drag(),
    );
    let painter = Painter::new(ui.ctx().clone(), ui.layer_id(), rect);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.46;
    painter.circle_filled(center, radius, bg);
    painter.circle_stroke(center, radius, Stroke::new(2.0, border));

    let view = app.world.view();
    let phase = animation_phase(view.time as f32, app.params.speed);
    let colors: std::collections::HashMap<chachka_core::SpeciesId, Color32> = view
        .species
        .iter()
        .map(|s| (s.id, Color32::from_rgb(s.color[0], s.color[1], s.color[2])))
        .collect();
    let organisms: std::collections::HashMap<u64, &chachka_core::OrganismView> =
        view.organisms.iter().map(|o| (o.id, o)).collect();
    let w = view.field_width as f32;
    let h = view.field_height as f32;

    // Nutrient gradient: each substrate field cell is tinted with the theme
    // accent and an alpha proportional to the local substrate value, so rich
    // patches glow brighter than depleted ones. Drawn beneath all organisms.
    for (i, value) in view.substrate.iter().enumerate() {
        if *value < 0.05 {
            continue;
        }
        let x = (i % view.field_width) as f32;
        let y = (i / view.field_width) as f32;
        let p = map(center, radius, x, y, w, h);
        let intensity = (*value / 2.0).clamp(0.0, 1.0);
        let nutrient = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            (intensity * 60.0) as u8,
        );
        painter.circle_filled(p, 2.0 + intensity, nutrient);
    }

    // BioNeon gets an under/over-glow: a larger translucent halo is painted
    // behind and around every organism using the theme accent.
    if app.theme == UiTheme::BioNeon {
        let under = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 32);
        let over = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 70);
        for organism in &view.organisms {
            let p = map(center, radius, organism.x, organism.y, w, h);
            painter.circle_filled(p, 12.0, under);
        }
        for organism in &view.organisms {
            let p = map(center, radius, organism.x, organism.y, w, h);
            painter.circle_stroke(p, 9.0, Stroke::new(1.5, over));
        }
    }

    let style = view.visual_style;
    if view.level == LifeLevel::Molecular && (style == VisualStyle::A || style == VisualStyle::C) {
        for molecule in view.molecules {
            let p = map(center, radius, molecule.x, molecule.y, w, h);
            let size = (molecule.count as f32).sqrt().min(6.0);
            let tint = match molecule.substrate {
                0 => Color32::from_rgb(127, 224, 160),
                1 => Color32::from_rgb(224, 208, 127),
                2 => Color32::from_rgb(127, 184, 224),
                _ => Color32::from_rgb(200, 160, 220),
            };
            let mut nearest: Option<(f32, Pos2)> = None;
            for cell in view.cells {
                if let Some(organism) = organisms.get(&cell.organism_id) {
                    let target = map(center, radius, organism.x, organism.y, w, h);
                    let distance = p.distance(target);
                    if distance > 0.0
                        && distance <= 60.0
                        && nearest.is_none_or(|(best, _)| distance < best)
                    {
                        nearest = Some((distance, target));
                    }
                }
            }
            if let Some((_, target)) = nearest {
                draw_reaction_link(&painter, p, target, tint);
            }
            painter.circle_filled(p, size, shade(tint, 0.7));
            painter.circle_stroke(p, size, Stroke::new(1.0, tint));
        }
    }

    if view.level == LifeLevel::Molecular && style == VisualStyle::A {
        // Style A is chemistry-only: molecules and reactions, no cell bodies.
    } else if view.level == LifeLevel::Multicellular {
        for colony in view.colonies {
            let color = colony
                .members
                .first()
                .copied()
                .and_then(|id| organisms.get(&id))
                .and_then(|o| colors.get(&o.species_id).copied())
                .unwrap_or(accent);
            draw_colony(&painter, colony, color, w, h, center, radius, phase);
        }
    } else {
        let step = (view.cells.len() / 1500).max(1);
        for cell in view.cells.iter().step_by(step) {
            let Some(organism) = organisms.get(&cell.organism_id) else {
                continue;
            };
            let color = colors.get(&organism.species_id).copied().unwrap_or(accent);
            let p = map(center, radius, organism.x, organism.y, w, h);
            draw_body(&painter, p, cell, color, style, phase);
        }
    }

    // Highlight the organism selected by the previous frame's click. The
    // click below updates app.selected for the next frame, so the ring always
    // marks the currently displayed selection.
    if let Some(organism) = app
        .selected
        .and_then(|id| view.organisms.iter().find(|o| o.id == id))
    {
        let p = map(center, radius, organism.x, organism.y, w, h);
        painter.circle_stroke(p, 7.0, Stroke::new(2.5, Color32::WHITE));
    }

    if app.show_ui {
        painter.text(
            rect.left_top() + Vec2::new(8.0, 8.0),
            egui::Align2::LEFT_TOP,
            indicator_text(view.level, view.visual_style),
            egui::FontId::proportional(11.0),
            Color32::from_rgb(159, 216, 176),
        );
    }

    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let nx = (pos.x - center.x) / (radius * 2.0) + 0.5;
            let ny = (pos.y - center.y) / (radius * 2.0) + 0.5;
            if (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny) {
                let tx = nx * w;
                let ty = ny * h;
                app.selected = app
                    .world
                    .organisms
                    .iter()
                    .min_by(|a, b| {
                        let da = (a.x - tx).powi(2) + (a.y - ty).powi(2);
                        let db = (b.x - tx).powi(2) + (b.y - ty).powi(2);
                        da.partial_cmp(&db).unwrap()
                    })
                    .map(|o| o.id);
            }
        }
    }

    let zoom = ui.ctx().input(|i| i.smooth_scroll_delta.y);
    if zoom.abs() > 0.0 {
        ui.ctx()
            .set_zoom_factor(ui.ctx().zoom_factor() + zoom * 0.001);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn granules_are_evenly_spaced_and_inside_cell() {
        let center = Pos2::new(50.0, 50.0);
        let points = granule_positions(center, 8.0, 4);
        assert_eq!(points.len(), 4);
        for p in points {
            assert!(p.distance(center) <= 8.0);
        }
    }

    #[test]
    fn style_label_contains_level_and_style() {
        let label = indicator_text(
            chachka_core::LifeLevel::Unicellular,
            chachka_core::VisualStyle::B,
        );
        assert!(label.contains("ОДНОКЛЕТОЧНЫЙ"));
        assert!(label.contains("Органеллы"));
    }

    #[test]
    fn all_level_style_pairs_have_labels() {
        use chachka_core::{LifeLevel, VisualStyle};
        for level in [
            LifeLevel::Molecular,
            LifeLevel::Unicellular,
            LifeLevel::Multicellular,
        ] {
            for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
                assert!(!super::style_label(level, style).is_empty());
            }
        }
        assert_eq!(
            super::style_label(LifeLevel::Molecular, VisualStyle::B),
            "Везикулы"
        );
        assert_eq!(
            super::style_label(LifeLevel::Multicellular, VisualStyle::C),
            "Ткани"
        );
    }

    #[test]
    fn map_handles_zero_dimensions() {
        let center = egui::Pos2::new(50.0, 50.0);
        let p = super::map(center, 20.0, 3.0, 4.0, 0.0, 0.0);
        assert_eq!(p, center);
    }

    #[test]
    fn animation_phase_is_bounded() {
        let phase = super::animation_phase(37.0, 1.0);
        assert!(phase >= 0.0 && phase < std::f32::consts::TAU);
    }
}
