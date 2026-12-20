use crate::app::{HomeworkApp, TaskFilterStatus, TaskSortBy, TaskViewMode};
use crate::date_utils::{get_relative_date_info, parse_date, today_str};
use crate::models::{Task, ToastKind};
use crate::storage;
use crate::theme::{font_bold, font_semibold, subject_accent_color, ThemePalette};
use crate::widgets;
use chrono::{Duration, Local};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Stroke};
use egui_phosphor::regular as ic;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let today = Local::now().date_naive();
    let today_s = today_str();
    let week_later = today + Duration::days(7);

    let all_count = app.data.tasks.len();
    let completed_count = app.data.tasks.iter().filter(|t| t.completed).count();
    let today_count = app
        .data
        .tasks
        .iter()
        .filter(|t| !t.completed && t.due_date == today_s)
        .count();
    let week_count = app
        .data
        .tasks
        .iter()
        .filter(|t| {
            !t.completed
                && parse_date(&t.due_date)
                    .map(|d| d >= today && d <= week_later)
                    .unwrap_or(false)
        })
        .count();
    let overdue_count = app
        .data
        .tasks
        .iter()
        .filter(|t| {
            !t.completed
                && parse_date(&t.due_date)
                    .map(|d| d < today)
                    .unwrap_or(false)
        })
        .count();

    let subjects = app.available_subjects();

    // ACTION & FILTER BAR
    let bar_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            widgets::search_box(
                ui,
                palette,
                &mut app.tasks_search,
                "Rechercher par titre, matière, consigne...",
                260.0,
            );

            let subj_label = if app.tasks_subject_filter == "all" {
                "Toutes les matières"
            } else {
                &app.tasks_subject_filter
            };
            egui::ComboBox::from_id_salt("tasks_subj_filter")
                .selected_text(subj_label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut app.tasks_subject_filter,
                        "all".to_string(),
                        "Toutes les matières",
                    );
                    for s in &subjects {
                        ui.selectable_value(&mut app.tasks_subject_filter, s.clone(), s);
                    }
                });

            let sort_label = match app.tasks_sort {
                TaskSortBy::DateAsc => "Échéance la plus proche",
                TaskSortBy::DateDesc => "Échéance la plus éloignée",
                TaskSortBy::Priority => "Priorité haute d'abord",
                TaskSortBy::Subject => "Matière (A - Z)",
            };
            egui::ComboBox::from_id_salt("tasks_sort_by")
                .selected_text(sort_label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut app.tasks_sort,
                        TaskSortBy::DateAsc,
                        "Échéance la plus proche",
                    );
                    ui.selectable_value(
                        &mut app.tasks_sort,
                        TaskSortBy::DateDesc,
                        "Échéance la plus éloignée",
                    );
                    ui.selectable_value(
                        &mut app.tasks_sort,
                        TaskSortBy::Priority,
                        "Priorité haute d'abord",
                    );
                    ui.selectable_value(&mut app.tasks_sort, TaskSortBy::Subject, "Matière (A - Z)");
                });

            // Segmented View Mode Toggle
            egui::Frame::NONE
                .fill(palette.bg_input)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .corner_radius(if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(10)
                })
                .inner_margin(Margin::same(3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (mode, icon, tip) in [
                            (TaskViewMode::Grid, ic::SQUARES_FOUR, "Vue en grille"),
                            (TaskViewMode::List, ic::LIST_DASHES, "Vue en liste compacte"),
                        ] {
                            let active = app.tasks_view_mode == mode;
                            if ui
                                .add(
                                    egui::Button::new(widgets::icon_rich(
                                        icon,
                                        15.0,
                                        if active {
                                            palette.primary
                                        } else {
                                            palette.text_muted
                                        },
                                    ))
                                    .fill(if active {
                                        palette.bg_card
                                    } else {
                                        Color32::TRANSPARENT
                                    })
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(7)),
                                )
                                .on_hover_text(tip)
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                app.tasks_view_mode = mode;
                            }
                        }
                    });
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(ui, palette, &format!("{} Nouveau devoir", ic::PLUS))
                    .clicked()
                {
                    app.open_new_task_modal();
                }
            });
        });
    });
    widgets::paint_glass_top_highlight(ui, bar_resp.response.rect, palette);

    ui.add_space(12.0);

    // FILTER CHIPS WITH EMBEDDED COUNTS
    ui.horizontal_wrapped(|ui| {
        let chips = [
            (TaskFilterStatus::All, "Tous", all_count, false),
            (TaskFilterStatus::Today, "Aujourd'hui", today_count, false),
            (TaskFilterStatus::Week, "Cette semaine", week_count, false),
            (
                TaskFilterStatus::Overdue,
                "En retard",
                overdue_count,
                overdue_count > 0,
            ),
            (TaskFilterStatus::Completed, "Terminés", completed_count, false),
        ];

        for (status, label, count, urgent_hint) in chips {
            let active = app.tasks_filter == status;
            if widgets::chip_with_count(ui, palette, label, count, active, urgent_hint).clicked() {
                app.tasks_filter = status;
            }
        }
    });

    ui.add_space(16.0);

    // FILTER & SORT TASKS
    let query = app.tasks_search.trim().to_lowercase();
    let mut filtered: Vec<Task> = app
        .data
        .tasks
        .iter()
        .filter(|t| {
            if !query.is_empty() {
                let m_title = t.title.to_lowercase().contains(&query);
                let m_subj = t.subject.to_lowercase().contains(&query);
                let m_desc = t
                    .description
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query);
                if !m_title && !m_subj && !m_desc {
                    return false;
                }
            }
            if app.tasks_subject_filter != "all" && t.subject != app.tasks_subject_filter {
                return false;
            }
            match app.tasks_filter {
                TaskFilterStatus::Completed => t.completed,
                TaskFilterStatus::All => true,
                TaskFilterStatus::Today => !t.completed && t.due_date == today_s,
                TaskFilterStatus::Week => {
                    !t.completed
                        && parse_date(&t.due_date)
                            .map(|d| d >= today && d <= week_later)
                            .unwrap_or(false)
                }
                TaskFilterStatus::Overdue => {
                    !t.completed
                        && parse_date(&t.due_date)
                            .map(|d| d < today)
                            .unwrap_or(false)
                }
            }
        })
        .cloned()
        .collect();

    filtered.sort_by(|a, b| match app.tasks_sort {
        TaskSortBy::DateAsc => {
            let da = parse_date(&a.due_date).unwrap_or(chrono::NaiveDate::MAX);
            let db = parse_date(&b.due_date).unwrap_or(chrono::NaiveDate::MAX);
            da.cmp(&db)
        }
        TaskSortBy::DateDesc => {
            let da = parse_date(&a.due_date).unwrap_or(chrono::NaiveDate::MIN);
            let db = parse_date(&b.due_date).unwrap_or(chrono::NaiveDate::MIN);
            db.cmp(&da)
        }
        TaskSortBy::Priority => b.priority.sort_rank().cmp(&a.priority.sort_rank()),
        TaskSortBy::Subject => a.subject.to_lowercase().cmp(&b.subject.to_lowercase()),
    });

    if filtered.is_empty() {
        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(38.0);
                ui.label(widgets::icon_rich(ic::CLIPBOARD_TEXT, 46.0, palette.primary));
                ui.add_space(10.0);
                ui.label(widgets::title_rich("Aucun devoir trouvé", 18.0, palette));
                ui.label(
                    RichText::new("Aucun devoir ne correspond à tes filtres de recherche.")
                        .size(13.0)
                        .color(palette.text_muted),
                );
                ui.add_space(14.0);
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Créer un nouveau devoir", ic::PLUS),
                )
                .clicked()
                {
                    app.open_new_task_modal();
                }
                ui.add_space(38.0);
            });
        });
        return;
    }

    match app.tasks_view_mode {
        TaskViewMode::Grid => {
            let cols_count = if ui.available_width() > 960.0 {
                3
            } else if ui.available_width() > 620.0 {
                2
            } else {
                1
            };
            for row in filtered.chunks(cols_count) {
                ui.columns(cols_count, |cols| {
                    for (idx, task) in row.iter().enumerate() {
                        render_task_card(app, &mut cols[idx], palette, task);
                    }
                });
                ui.add_space(12.0);
            }
        }
        TaskViewMode::List => {
            for task in &filtered {
                render_task_list_row(app, ui, palette, task);
                ui.add_space(8.0);
            }
        }
    }
}

fn render_task_card(
    app: &mut HomeworkApp,
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    task: &Task,
) {
    let rel = get_relative_date_info(&task.due_date);
    let border_override = if rel.is_overdue && !task.completed {
        Some(palette.urgent)
    } else {
        None
    };

    widgets::animated_card(
        ui,
        palette,
        format!("task_card_{}", task.id),
        false,
        border_override,
        |ui| {
            ui.set_min_width(ui.available_width());

            ui.horizontal(|ui| {
                let mut checked = task.completed;
                if widgets::styled_checkbox(ui, palette, &mut checked) {
                    app.toggle_task(&task.id);
                }
                let subj_col = subject_accent_color(&task.subject, palette);
                let subj_bg =
                    Color32::from_rgba_unmultiplied(subj_col.r(), subj_col.g(), subj_col.b(), 34);
                widgets::badge_pill(ui, palette, &task.subject, subj_bg, subj_col);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    widgets::priority_pill(ui, palette, task.priority);
                });
            });

            ui.add_space(8.0);

            let mut title_rt = RichText::new(&task.title).font(FontId::new(15.5, font_bold()));
            if task.completed {
                title_rt = title_rt.strikethrough().color(palette.text_muted);
            } else {
                title_rt = title_rt.color(palette.text);
            }
            ui.label(title_rt);

            if let Some(ref desc) = task.description {
                if !desc.trim().is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(desc).size(12.5).color(palette.text_dim));
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                let date_col = if rel.is_overdue && !task.completed {
                    palette.urgent
                } else if rel.is_today && !task.completed {
                    palette.warning
                } else {
                    palette.text_muted
                };
                let date_display = if task.due_date.is_empty() {
                    "Sans date"
                } else {
                    &task.due_date
                };
                ui.label(widgets::text_with_icons(
                    &format!("{} {} ({date_display})", ic::CALENDAR, rel.text),
                    FontId::new(12.0, font_semibold()),
                    date_col,
                ));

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
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::PENCIL_SIMPLE,
                        palette.text_dim,
                        "Modifier le devoir",
                    )
                    .clicked()
                    {
                        app.open_edit_task_modal(task);
                    }
                    if let Some(ref att) = task.attachment {
                        if widgets::icon_action_button(
                            ui,
                            palette,
                            ic::PAPERCLIP,
                            palette.accent,
                            "Ouvrir le fichier joint",
                        )
                        .clicked()
                        {
                            if let Err(e) = storage::open_path_with_os(att) {
                                app.show_toast(e, ToastKind::Error);
                            }
                        }
                    }
                });
            });
        },
    );
}

fn render_task_list_row(
    app: &mut HomeworkApp,
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    task: &Task,
) {
    let rel = get_relative_date_info(&task.due_date);
    let border_col = if rel.is_overdue && !task.completed {
        Some(palette.urgent)
    } else {
        None
    };

    let resp = widgets::card_frame(palette, border_col).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let mut checked = task.completed;
            if widgets::styled_checkbox(ui, palette, &mut checked) {
                app.toggle_task(&task.id);
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let mut title_rt =
                        RichText::new(&task.title).font(FontId::new(14.5, font_bold()));
                    if task.completed {
                        title_rt = title_rt.strikethrough().color(palette.text_muted);
                    } else {
                        title_rt = title_rt.color(palette.text);
                    }
                    ui.label(title_rt);
                    let subj_col = subject_accent_color(&task.subject, palette);
                    let subj_bg = Color32::from_rgba_unmultiplied(
                        subj_col.r(),
                        subj_col.g(),
                        subj_col.b(),
                        34,
                    );
                    widgets::badge_pill(ui, palette, &task.subject, subj_bg, subj_col);
                });
                if let Some(ref desc) = task.description {
                    if !desc.trim().is_empty() {
                        ui.label(RichText::new(desc).size(12.0).color(palette.text_muted));
                    }
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_action_button(
                    ui,
                    palette,
                    ic::TRASH,
                    palette.urgent,
                    "Supprimer",
                )
                .clicked()
                {
                    app.delete_task(&task.id);
                }
                if widgets::icon_action_button(
                    ui,
                    palette,
                    ic::PENCIL_SIMPLE,
                    palette.text_dim,
                    "Modifier",
                )
                .clicked()
                {
                    app.open_edit_task_modal(task);
                }
                let date_col = if rel.is_overdue && !task.completed {
                    palette.urgent
                } else {
                    palette.text_muted
                };
                ui.label(
                    RichText::new(&rel.text)
                        .font(FontId::new(12.5, font_semibold()))
                        .color(date_col),
                );
            });
        });
    });
    widgets::paint_glass_top_highlight(ui, resp.response.rect, palette);
}
