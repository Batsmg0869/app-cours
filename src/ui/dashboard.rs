use crate::app::HomeworkApp;
use crate::models::Priority;
use crate::theme::{font_extrabold, subject_accent_color, ThemePalette};
use crate::widgets::{self, PieSlice};
use eframe::egui::{self, Color32, FontId, RichText};
use std::collections::BTreeMap;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    ui.label(widgets::heading_rich(
        "Tableau de Bord & Statistiques",
        22.0,
        palette,
    ));
    ui.label(
        RichText::new("Vue analytique de ta charge de travail et de ton avancement")
            .size(12.5)
            .color(palette.text_muted),
    );
    ui.add_space(16.0);

    let total_tasks = app.data.tasks.len();
    let completed = app.data.tasks.iter().filter(|t| t.completed).count();
    let pending = total_tasks.saturating_sub(completed);
    let high_pending = app
        .data
        .tasks
        .iter()
        .filter(|t| !t.completed && t.priority == Priority::High)
        .count();
    let completion_rate = if total_tasks > 0 {
        ((completed as f32 / total_tasks as f32) * 100.0).round() as usize
    } else {
        100
    };

    let mut subject_counts: BTreeMap<String, usize> = BTreeMap::new();
    for t in &app.data.tasks {
        let key = if t.subject.trim().is_empty() {
            "Autre".to_string()
        } else {
            t.subject.clone()
        };
        *subject_counts.entry(key).or_insert(0) += 1;
    }

    let top_subject = subject_counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(s, _)| s.as_str())
        .unwrap_or("--");

    let metrics = [
        (total_tasks.to_string(), "Total devoirs", palette.primary),
        (
            format!("{completion_rate}%"),
            "Taux de complétion",
            palette.success,
        ),
        (
            high_pending.to_string(),
            "Priorité haute en attente",
            if high_pending > 0 {
                palette.urgent
            } else {
                palette.text
            },
        ),
        (
            top_subject.to_string(),
            "Matière la plus chargée",
            palette.accent,
        ),
    ];
    let metric_columns = if ui.available_width() < 520.0 {
        1
    } else if ui.available_width() < 760.0 {
        2
    } else {
        4
    };
    for (row_index, row) in metrics.chunks(metric_columns).enumerate() {
        if row_index > 0 {
            ui.add_space(10.0);
        }
        ui.columns(metric_columns, |cols| {
            for (column, (value, label, color)) in row.iter().enumerate() {
                kpi_box(&mut cols[column], palette, value, label, *color);
            }
        });
    }

    ui.add_space(16.0);

    let fallback_palette = [
        Color32::from_rgb(129, 140, 248),
        Color32::from_rgb(192, 132, 252),
        Color32::from_rgb(52, 211, 153),
        Color32::from_rgb(251, 191, 36),
        Color32::from_rgb(251, 113, 133),
        Color32::from_rgb(56, 189, 248),
        Color32::from_rgb(167, 139, 250),
    ];

    let subject_slices: Vec<PieSlice> = subject_counts
        .into_iter()
        .enumerate()
        .map(|(idx, (subj, count))| {
            let color = if subj == "Autre" {
                fallback_palette[idx % fallback_palette.len()]
            } else {
                subject_accent_color(&subj, palette)
            };
            PieSlice {
                label: subj,
                value: count as f32,
                color,
            }
        })
        .collect();

    let completion_slices = if app.data.tasks.is_empty() {
        Vec::new()
    } else {
        vec![
            PieSlice {
                label: "Terminés".to_string(),
                value: completed as f32,
                color: palette.success,
            },
            PieSlice {
                label: "En attente".to_string(),
                value: pending as f32,
                color: palette.urgent,
            },
        ]
    };

    let total_str = total_tasks.to_string();

    ui.columns(2, |cols| {
        let c0 = widgets::card_frame(palette, None).show(&mut cols[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(widgets::title_rich(
                    "Répartition des devoirs par matière",
                    15.5,
                    palette,
                ));
            });
            ui.add_space(12.0);
            widgets::draw_pie_chart(
                ui,
                palette,
                &subject_slices,
                true,
                Some((&total_str, "devoirs")),
                290.0,
            );
        });
        widgets::paint_glass_top_highlight(&cols[0], c0.response.rect, palette);

        let c1 = widgets::card_frame(palette, None).show(&mut cols[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(widgets::title_rich(
                    "Taux de complétion des devoirs",
                    15.5,
                    palette,
                ));
            });
            ui.add_space(12.0);
            widgets::draw_pie_chart(ui, palette, &completion_slices, false, None, 290.0);
        });
        widgets::paint_glass_top_highlight(&cols[1], c1.response.rect, palette);
    });
}

fn kpi_box(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    val: &str,
    label: &str,
    color: Color32,
) {
    let r = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new(val)
                    .font(FontId::new(22.0, font_extrabold()))
                    .color(color),
            );
            ui.label(RichText::new(label).size(12.0).color(palette.text_muted));
        });
    });
    widgets::paint_glass_top_highlight(ui, r.response.rect, palette);
}
