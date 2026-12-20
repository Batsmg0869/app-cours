use crate::app::{ActiveTab, HomeworkApp};
use crate::date_utils::{parse_date, today_french_weekday, today_str};
use crate::models::{compute_weighted_average, Priority};
use crate::theme::{font_bold, font_extrabold, font_semibold, subject_accent_color, ThemePalette};
use crate::widgets;
use chrono::{Local, Timelike};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Stroke};
use egui_phosphor::regular as ic;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let hour = Local::now().hour();
    let (greeting_text, greeting_icon) = if (5..12).contains(&hour) {
        ("Bonjour", ic::SUN)
    } else if (12..18).contains(&hour) {
        ("Bon après-midi", ic::CLOUD_SUN)
    } else {
        ("Bonsoir", ic::MOON_STARS)
    };

    let today = Local::now().date_naive();
    let today_s = today_str();
    let pending_tasks: Vec<_> = app.data.tasks.iter().filter(|t| !t.completed).cloned().collect();
    let urgent_tasks: Vec<_> = pending_tasks
        .iter()
        .filter(|t| {
            if t.priority == Priority::High {
                return true;
            }
            parse_date(&t.due_date)
                .map(|d| (d - today).num_days() <= 1)
                .unwrap_or(false)
        })
        .cloned()
        .collect();

    let grade_refs: Vec<_> = app.data.grades.iter().collect();
    let overall_avg = compute_weighted_average(&grade_refs);
    let total_courses: usize = app.data.courses_list.iter().map(|s| s.courses.len()).sum();

    let tasks_due_today: Vec<_> = app
        .data
        .tasks
        .iter()
        .filter(|t| t.due_date == today_s)
        .cloned()
        .collect();
    let today_done = tasks_due_today.iter().filter(|t| t.completed).count();
    let completion_pct = if tasks_due_today.is_empty() {
        100
    } else {
        ((today_done as f32 / tasks_due_today.len() as f32) * 100.0).round() as u32
    };

    // HERO BANNER
    let hero_resp = widgets::card_frame(palette, Some(palette.border_active)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                widgets::badge_pill(
                    ui,
                    palette,
                    &format!("{greeting_icon} {greeting_text}"),
                    palette.primary_soft,
                    palette.primary,
                );
                ui.add_space(10.0);
                ui.label(widgets::heading_rich(
                    &format!("{greeting_text}, {} !", app.data.display_user_name()),
                    26.0,
                    palette,
                ));
                ui.add_space(5.0);
                if pending_tasks.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(widgets::icon_rich(ic::SPARKLE, 15.0, palette.primary));
                        ui.label(
                            RichText::new(
                                "Aucun devoir en attente pour le moment ! Profite de ta journée ou révise tes fiches.",
                            )
                            .size(13.5)
                            .color(palette.text_dim),
                        );
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let s = if pending_tasks.len() > 1 { "s" } else { "" };
                        let su = if urgent_tasks.len() > 1 { "s" } else { "" };
                        ui.label(
                            RichText::new(format!(
                                "Tu as {} devoir{s} à faire, dont ",
                                pending_tasks.len()
                            ))
                            .size(13.5)
                            .color(palette.text_dim),
                        );
                        ui.label(
                            RichText::new(format!("{} urgent{su}", urgent_tasks.len()))
                                .font(FontId::new(13.5, font_bold()))
                                .color(if urgent_tasks.is_empty() {
                                    palette.success
                                } else {
                                    palette.urgent
                                }),
                        );
                        ui.label(
                            RichText::new(". Organise ton temps pour rester serein.")
                                .size(13.5)
                                .color(palette.text_dim),
                        );
                    });
                }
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
    widgets::paint_glass_top_highlight(ui, hero_resp.response.rect, palette);

    ui.add_space(16.0);

    let avg_str = overall_avg
        .map(|a| format!("{a:.2}/20"))
        .unwrap_or_else(|| "--/20".to_string());
    let metrics = [
        (
            "stat_pending",
            ic::CHECK_SQUARE,
            palette.primary_soft,
            palette.primary,
            pending_tasks.len().to_string(),
            "Devoirs en cours",
            palette.text,
            ActiveTab::Tasks,
        ),
        (
            "stat_urgent",
            ic::WARNING_CIRCLE,
            palette.urgent_soft,
            palette.urgent,
            urgent_tasks.len().to_string(),
            "Devoirs urgents",
            if urgent_tasks.is_empty() {
                palette.text
            } else {
                palette.urgent
            },
            ActiveTab::Tasks,
        ),
        (
            "stat_avg",
            ic::EXAM,
            palette.accent_soft,
            palette.accent,
            avg_str,
            "Moyenne générale",
            palette.text,
            ActiveTab::Grades,
        ),
        (
            "stat_courses",
            ic::BOOKS,
            palette.success_soft,
            palette.success,
            total_courses.to_string(),
            "Fiches de cours",
            palette.text,
            ActiveTab::Courses,
        ),
    ];
    let stat_columns = if ui.available_width() < 520.0 {
        1
    } else if ui.available_width() < 760.0 {
        2
    } else {
        4
    };
    for (row_index, row) in metrics.chunks(stat_columns).enumerate() {
        if row_index > 0 {
            ui.add_space(10.0);
        }
        ui.columns(stat_columns, |cols| {
            for (column, metric) in row.iter().enumerate() {
                let (id, icon, icon_bg, icon_fg, value, label, value_color, tab) = metric;
                if stat_card(
                    &mut cols[column],
                    palette,
                    id,
                    icon,
                    *icon_bg,
                    *icon_fg,
                    value,
                    label,
                    *value_color,
                ) {
                    app.set_tab(*tab);
                }
            }
        });
    }

    ui.add_space(16.0);

    // PROGRAMME DU JOUR
    let prog_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let rounding = if palette.is_minecraft {
                CornerRadius::ZERO
            } else {
                CornerRadius::same(10)
            };
            egui::Frame::NONE
                .fill(palette.primary_soft)
                .corner_radius(rounding)
                .inner_margin(Margin::same(9))
                .show(ui, |ui| {
                    ui.label(widgets::icon_rich(
                        ic::CALENDAR_CHECK,
                        18.0,
                        palette.primary,
                    ));
                });
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(widgets::title_rich(
                    &format!("Programme du Jour • {}", today_french_weekday()),
                    16.0,
                    palette,
                ));
                let s = if tasks_due_today.len() > 1 { "s" } else { "" };
                ui.label(
                    RichText::new(format!(
                        "{} devoir{s} prévu{s} aujourd'hui",
                        tasks_due_today.len()
                    ))
                    .size(12.5)
                    .color(palette.text_muted),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        RichText::new(format!("{completion_pct}%"))
                            .font(FontId::new(19.0, font_extrabold()))
                            .color(palette.primary),
                    );
                    ui.label(RichText::new("complété").size(11.0).color(palette.text_muted));
                });
            });
        });

        ui.add_space(12.0);
        widgets::animated_progress_bar(
            ui,
            palette,
            "home_today_prog",
            completion_pct as f32 / 100.0,
            palette.primary,
        );
        ui.add_space(14.0);

        if tasks_due_today.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(widgets::icon_rich(ic::SUN, 15.0, palette.warning));
                    ui.label(
                        RichText::new(
                            "Aucun devoir prévu pour aujourd'hui ! Profite de ton temps libre ou prends de l'avance.",
                        )
                        .size(13.0)
                        .color(palette.text_dim),
                    );
                });
                ui.add_space(6.0);
            });
        } else {
            for task in &tasks_due_today {
                widgets::sub_card_frame(palette, None).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut checked = task.completed;
                        if widgets::styled_checkbox(ui, palette, &mut checked) {
                            app.toggle_task(&task.id);
                        }
                        ui.add_space(4.0);
                        let mut title_rt = RichText::new(&task.title)
                            .font(FontId::new(14.0, font_semibold()));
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
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let p_col = if task.priority == Priority::High {
                                palette.urgent
                            } else {
                                palette.text_muted
                            };
                            ui.label(
                                RichText::new(task.priority.short_label_fr())
                                    .font(FontId::new(12.5, font_bold()))
                                    .color(p_col),
                            );
                        });
                    });
                });
                ui.add_space(6.0);
            }
        }
    });
    widgets::paint_glass_top_highlight(ui, prog_resp.response.rect, palette);

    ui.add_space(16.0);

    // SPLIT: URGENT TASKS & SUBJECT SHORTCUTS
    ui.columns(2, |cols| {
        let left_resp = widgets::card_frame(palette, None).show(&mut cols[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(widgets::title_rich(
                    &format!("{} Devoirs urgents & à venir", ic::CLOCK_COUNTDOWN),
                    15.5,
                    palette,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::secondary_button(
                        ui,
                        palette,
                        &format!("Voir tout ({})", pending_tasks.len()),
                    )
                    .clicked()
                    {
                        app.set_tab(ActiveTab::Tasks);
                    }
                });
            });
            ui.add_space(12.0);

            if urgent_tasks.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.label(
                        widgets::icon_rich(ic::CHECK_CIRCLE, 36.0, palette.success),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Tous les devoirs urgents sont terminés !")
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    ui.add_space(24.0);
                });
            } else {
                for task in urgent_tasks.iter().take(4) {
                    widgets::sub_card_frame(palette, None).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut checked = task.completed;
                            if widgets::styled_checkbox(ui, palette, &mut checked) {
                                app.toggle_task(&task.id);
                            }
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(widgets::semibold_rich(&task.title, 13.5, palette.text));
                                let due_txt = if task.due_date.is_empty() {
                                    "Non définie"
                                } else {
                                    &task.due_date
                                };
                                ui.label(
                                    RichText::new(format!(
                                        "{} • Échéance : {due_txt}",
                                        task.subject
                                    ))
                                    .size(11.5)
                                    .color(palette.text_muted),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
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
                                },
                            );
                        });
                    });
                    ui.add_space(6.0);
                }
            }
        });
        widgets::paint_glass_top_highlight(&cols[0], left_resp.response.rect, palette);

        let right_resp = widgets::card_frame(palette, None).show(&mut cols[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(widgets::title_rich(
                    &format!("{} Matières & Fiches de Révision", ic::BOOK_OPEN),
                    15.5,
                    palette,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::secondary_button(ui, palette, "Toutes les matières").clicked() {
                        app.courses_subject_filter = "all".to_string();
                        app.set_tab(ActiveTab::Courses);
                    }
                });
            });
            ui.add_space(12.0);

            let subjects: Vec<_> = app.data.courses_list.iter().take(6).cloned().collect();
            if subjects.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new("Aucune matière enregistrée.")
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    ui.add_space(24.0);
                });
            } else {
                for chunk in subjects.chunks(2) {
                    ui.columns(2, |sub_cols| {
                        for (idx, sub) in chunk.iter().enumerate() {
                            let subj_col = subject_accent_color(&sub.subject, palette);
                            let resp = egui::Frame::NONE
                                .fill(palette.bg_input)
                                .stroke(Stroke::new(1.0_f32, palette.border))
                                .corner_radius(if palette.is_minecraft {
                                    CornerRadius::ZERO
                                } else {
                                    CornerRadius::same(12)
                                })
                                .inner_margin(Margin::same(13))
                                .show(&mut sub_cols[idx], |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            widgets::icon_rich(ic::FOLDER, 22.0, subj_col),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(widgets::semibold_rich(
                                            &sub.subject,
                                            13.5,
                                            palette.text,
                                        ));
                                        let s = if sub.courses.len() > 1 { "s" } else { "" };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} document{s}",
                                                sub.courses.len()
                                            ))
                                            .size(11.5)
                                            .color(palette.text_muted),
                                        );
                                    });
                                })
                                .response
                                .interact(egui::Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand);

                            if resp.clicked() {
                                app.courses_subject_filter = sub.subject.clone();
                                app.set_tab(ActiveTab::Courses);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
            }
        });
        widgets::paint_glass_top_highlight(&cols[1], right_resp.response.rect, palette);
    });
}

#[allow(clippy::too_many_arguments)]
fn stat_card(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    id_salt: &str,
    icon: &str,
    icon_bg: Color32,
    icon_fg: Color32,
    value: &str,
    label: &str,
    value_color: Color32,
) -> bool {
    let (resp, _) = widgets::animated_card(ui, palette, id_salt, true, None, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let rounding = if palette.is_minecraft {
                CornerRadius::ZERO
            } else {
                CornerRadius::same(13)
            };
            egui::Frame::NONE
                .fill(icon_bg)
                .corner_radius(rounding)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.label(widgets::icon_rich(icon, 21.0, icon_fg));
                });
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new(value)
                        .font(FontId::new(22.0, font_extrabold()))
                        .color(value_color),
                );
                ui.label(RichText::new(label).size(12.0).color(palette.text_muted));
            });
        });
    });
    resp.clicked()
}
