use crate::app::HomeworkApp;
use crate::models::ToastKind;
use crate::theme::{font_semibold, subject_accent_color, ThemePalette};
use crate::widgets;
use eframe::egui::{self, Color32, FontId, RichText};
use egui_phosphor::regular as ic;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let total_completed = app.data.tasks.iter().filter(|t| t.completed).count();

    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.label(widgets::heading_rich("Archives des Devoirs", 22.0, palette));
            ui.label(
                RichText::new(format!(
                    "Historique de tous les devoirs terminés ({total_completed})"
                ))
                .size(12.5)
                .color(palette.text_muted),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if total_completed > 0
                && widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Vider les archives", ic::TRASH),
                )
                .clicked()
            {
                app.data.tasks.retain(|t| !t.completed);
                app.schedule_save();
                app.show_toast("Archives vidées", ToastKind::Info);
            }
        });
    });

    ui.add_space(12.0);

    if total_completed > 0 {
        let search_resp = widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized(
                    [280.0, 32.0],
                    egui::TextEdit::singleline(&mut app.history_search).hint_text(format!(
                        "{} Filtrer les devoirs archivés...",
                        ic::MAGNIFYING_GLASS
                    )),
                );
                if !app.history_search.is_empty()
                    && widgets::icon_action_button(
                        ui,
                        palette,
                        ic::X,
                        palette.text_muted,
                        "Effacer",
                    )
                    .clicked()
                {
                    app.history_search.clear();
                }
            });
        });
        widgets::paint_glass_top_highlight(ui, search_resp.response.rect, palette);
        ui.add_space(12.0);
    }

    let q = app.history_search.trim().to_lowercase();
    let completed: Vec<_> = app
        .data
        .tasks
        .iter()
        .filter(|t| {
            if !t.completed {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            t.title.to_lowercase().contains(&q) || t.subject.to_lowercase().contains(&q)
        })
        .cloned()
        .collect();

    if completed.is_empty() {
        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label(widgets::icon_rich(ic::ARCHIVE, 44.0, palette.text_muted));
                ui.add_space(8.0);
                ui.label(widgets::title_rich("Aucun devoir archivé", 17.0, palette));
                ui.label(
                    RichText::new("Les devoirs que tu coches comme terminés apparaîtront ici.")
                        .size(13.0)
                        .color(palette.text_muted),
                );
                ui.add_space(40.0);
            });
        });
        return;
    }

    for task in &completed {
        let resp = widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let mut checked = task.completed;
                if widgets::styled_checkbox(ui, palette, &mut checked) {
                    app.toggle_task(&task.id);
                }
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&task.title)
                                .font(FontId::new(14.5, font_semibold()))
                                .strikethrough()
                                .color(palette.text_dim),
                        );
                        let subj_col = subject_accent_color(&task.subject, palette);
                        let subj_bg = Color32::from_rgba_unmultiplied(
                            subj_col.r(),
                            subj_col.g(),
                            subj_col.b(),
                            30,
                        );
                        widgets::badge_pill(ui, palette, &task.subject, subj_bg, subj_col);
                    });
                    let due = if task.due_date.is_empty() {
                        "Non définie"
                    } else {
                        &task.due_date
                    };
                    ui.label(
                        RichText::new(format!("Échéance : {due}"))
                            .size(12.0)
                            .color(palette.text_muted),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::TRASH,
                        palette.urgent,
                        "Supprimer définitivement",
                    )
                    .clicked()
                    {
                        app.delete_task(&task.id);
                    }
                });
            });
        });
        widgets::paint_glass_top_highlight(ui, resp.response.rect, palette);
        ui.add_space(8.0);
    }
}
