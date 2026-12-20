use crate::app::{
    timetable_all_slots, ActiveModal, ActiveTab, DownloadState, HomeworkApp, TaskFilterStatus,
};
use crate::date_utils::{
    format_task_date_input, french_month_name, normalize_task_date_input, parse_date,
    task_date_after,
};
use crate::models::{
    compute_weighted_average, Course, Grade, Id, Priority, Task, TimetableSlot, ToastKind,
};
use crate::storage;
use crate::theme::{card_shadow, font_bold, font_semibold, parse_hex_color, ThemePalette};
use crate::widgets;
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Stroke, Vec2};
use egui_phosphor::regular as ic;
use chrono::{Datelike, Duration as ChronoDuration, NaiveDate};

pub fn render_active_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
) {
    let Some(modal) = app.active_modal else {
        render_update_notice(app, ctx, palette);
        return;
    };

    let anim_t = if palette.is_minecraft {
        1.0_f32
    } else {
        let elapsed = app
            .modal_opened_at
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(1.0);
        let raw = (elapsed / 0.16).clamp(0.0, 1.0);
        1.0 - (1.0 - raw).powi(3)
    };

    // Dark translucent backdrop with smooth fade-in
    let screen_rect = ctx.screen_rect();
    let backdrop_alpha = (165.0 * anim_t).round() as u8;
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen_rect.size(), egui::Sense::click());
            ui.painter().rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                Color32::from_black_alpha(backdrop_alpha),
            );
            if resp.clicked() && modal != ActiveModal::PdfViewer {
                app.active_modal = None;
            }
        });

    let slide_y = if palette.is_minecraft {
        0.0
    } else {
        (1.0 - anim_t) * 14.0
    };

    match modal {
        ActiveModal::Task => render_task_modal(app, ctx, palette, slide_y),
        ActiveModal::Course => render_course_modal(app, ctx, palette, slide_y),
        ActiveModal::Subject => render_subject_modal(app, ctx, palette, slide_y),
        ActiveModal::Grade => render_grade_modal(app, ctx, palette, slide_y),
        ActiveModal::Slot => render_slot_modal(app, ctx, palette, slide_y),
        ActiveModal::Simulator => render_simulator_modal(app, ctx, palette, slide_y),
        ActiveModal::PdfViewer => render_pdf_viewer_modal(app, ctx, palette),
        ActiveModal::Changelog => render_changelog_modal(app, ctx, palette, slide_y),
    }
}

fn render_update_notice(app: &mut HomeworkApp, ctx: &egui::Context, palette: &ThemePalette) {
    let Some(release) = app.update_notice.clone() else {
        return;
    };

    let download_state = app.download_state;
    let mut open = true;
    egui::Window::new("update_available_notice")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(480.0, 380.0))
        .frame(
            egui::Frame::NONE
                .fill(palette.bg_main)
                .stroke(Stroke::new(1.5_f32, palette.border_active))
                .corner_radius(CornerRadius::same(18))
                .shadow(card_shadow(palette))
                .inner_margin(Margin::same(22)),
        )
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (icon, color, title) = match download_state {
                    DownloadState::Idle => (
                        ic::SPARKLE,
                        palette.primary,
                        "Une nouvelle version est disponible",
                    ),
                    DownloadState::Downloading => (
                        ic::DOWNLOAD_SIMPLE,
                        palette.primary,
                        "Téléchargement de la mise à jour",
                    ),
                    DownloadState::Cancelling => (
                        ic::ARROWS_CLOCKWISE,
                        palette.warning,
                        "Annulation du téléchargement",
                    ),
                    DownloadState::Downloaded => (
                        ic::CHECK_CIRCLE,
                        palette.success,
                        "Téléchargement terminé",
                    ),
                    DownloadState::InstallLaunched => (
                        ic::ROCKET_LAUNCH,
                        palette.success,
                        "Mise à jour lancée",
                    ),
                    DownloadState::Error => (
                        ic::WARNING_CIRCLE,
                        palette.urgent,
                        "La mise à jour a échoué",
                    ),
                };
                ui.label(widgets::icon_rich(icon, 34.0, color));
                ui.add_space(6.0);
                ui.label(widgets::title_rich(title, 19.0, palette));
                ui.label(
                    RichText::new(format!("{} — {}", release.tag_name, release.name))
                        .size(14.0)
                        .color(palette.text_dim),
                );
            });

            match download_state {
                DownloadState::Idle => {
                    ui.add_space(12.0);
                    if !release.body.trim().is_empty() {
                        egui::ScrollArea::vertical()
                            .max_height(175.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&release.body)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                );
                            });
                    } else {
                        ui.label(
                            RichText::new(
                                "Découvre les nouveautés et améliorations de cette version.",
                            )
                            .size(12.5)
                            .color(palette.text_muted),
                        );
                    }
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if widgets::primary_button(
                            ui,
                            palette,
                            &format!("{} Télécharger", ic::DOWNLOAD_SIMPLE),
                        )
                        .clicked()
                        {
                            crate::ui::settings::start_release_download(app, &release);
                        }
                        if widgets::secondary_button(ui, palette, "Plus tard").clicked() {
                            app.update_notice = None;
                        }
                    });
                }
                DownloadState::Downloading => {
                    ui.add_space(24.0);
                    let progress = &app.download_progress;
                    if progress.total_bytes == 0 {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(format!(
                                "Connexion et téléchargement en cours… {} reçus",
                                format_download_size(progress.received_bytes)
                            ));
                        });
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "{}% — {} / {}",
                                progress.percent,
                                format_download_size(progress.received_bytes),
                                format_download_size(progress.total_bytes)
                            ))
                            .color(palette.text_dim),
                        );
                        ui.add_space(8.0);
                        widgets::progress_bar(
                            ui,
                            palette,
                            progress.percent as f32 / 100.0,
                            palette.primary,
                        );
                    }
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                            crate::ui::settings::cancel_release_download(app);
                        }
                        if widgets::secondary_button(ui, palette, "En arrière-plan").clicked() {
                            app.update_notice = None;
                        }
                    });
                }
                DownloadState::Cancelling => {
                    ui.add_space(32.0);
                    ui.spinner();
                    ui.label("Arrêt sécurisé du transfert en cours…");
                }
                DownloadState::Downloaded => {
                    ui.add_space(28.0);
                    ui.label(
                        RichText::new("Le fichier est téléchargé et prêt.")
                            .size(14.0)
                            .color(palette.text_dim),
                    );
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        if widgets::primary_button(
                            ui,
                            palette,
                            &format!(
                                "{} {}",
                                ic::ROCKET_LAUNCH,
                                crate::ui::settings::downloaded_action_label(
                                    app.download_release.as_ref(),
                                )
                            ),
                        )
                        .clicked()
                        {
                            crate::ui::settings::install_downloaded_update(app);
                        }
                        if widgets::secondary_button(ui, palette, "Plus tard").clicked() {
                            app.update_notice = None;
                        }
                    });
                }
                DownloadState::InstallLaunched => {
                    ui.add_space(28.0);
                    ui.label(
                        RichText::new(
                            "Le fichier téléchargé a été ouvert. Termine les étapes si un installateur s'est affiché.",
                        )
                            .size(14.0)
                            .color(palette.text_dim),
                    );
                    ui.add_space(18.0);
                    if widgets::secondary_button(ui, palette, "Fermer").clicked() {
                        app.update_notice = None;
                    }
                }
                DownloadState::Error => {
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new(
                            app.install_error_msg
                                .as_deref()
                                .unwrap_or("Une erreur inconnue est survenue."),
                        )
                        .size(13.0)
                        .color(palette.urgent),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if app.download_release.is_some() {
                            if widgets::primary_button(
                                ui,
                                palette,
                                &format!(
                                    "{} {}",
                                    ic::ARROWS_CLOCKWISE,
                                    if app.downloaded_file.is_some() {
                                        "Réessayer l'installation"
                                    } else {
                                        "Réessayer le téléchargement"
                                    }
                                ),
                            )
                            .clicked()
                            {
                                crate::ui::settings::retry_download_or_install(app);
                            }
                        }
                        if widgets::secondary_button(ui, palette, "Fermer").clicked() {
                            app.update_notice = None;
                        }
                    });
                }
            }
        });

    if !open {
        app.update_notice = None;
    }
}

fn format_download_size(bytes: u64) -> String {
    format!("{:.1} Mo", bytes as f64 / (1024.0 * 1024.0))
}

fn modal_window<'a>(
    title: &'a str,
    width: f32,
    palette: &ThemePalette,
    slide_y: f32,
) -> egui::Window<'a> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::new(0.0, slide_y))
        .default_width(width)
        .min_width(width)
        .max_width(width)
        .frame(
            egui::Frame::NONE
                .fill(palette.bg_main)
                .stroke(Stroke::new(1.5_f32, palette.border))
                .corner_radius(if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(18)
                })
                .shadow(card_shadow(palette))
                .inner_margin(Margin::same(24)),
        )
}

fn modal_header(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    icon: &str,
    title: &str,
) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        egui::Frame::NONE
            .fill(palette.primary_soft)
            .corner_radius(if palette.is_minecraft {
                CornerRadius::ZERO
            } else {
                CornerRadius::same(9)
            })
            .inner_margin(Margin::same(7))
            .show(ui, |ui| {
                ui.label(widgets::icon_rich(icon, 17.0, palette.primary));
            });
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .font(FontId::new(17.5, font_bold()))
                .color(palette.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_action_button(ui, palette, ic::X, palette.text_muted, "Fermer")
                .clicked()
            {
                close = true;
            }
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(10.0);
    close
}

fn render_task_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let is_editing = app.task_form.editing_id.is_some();
    let title = if is_editing {
        "Modifier le devoir"
    } else {
        "Nouveau Devoir"
    };
    let task_icon = if is_editing {
        ic::PENCIL_SIMPLE
    } else {
        ic::PLUS_CIRCLE
    };
    let subjects = app.available_subjects();

    // Drag & drop attachment support
    let dropped_path = ctx.input(|i| {
        i.raw
            .dropped_files
            .first()
            .and_then(|f| f.path.clone())
    });
    if let Some(src) = dropped_path {
        match storage::copy_to_attachments(&src) {
            Ok(saved) => {
                app.task_form.attachment = Some(saved.to_string_lossy().to_string());
                app.show_toast("Pièce jointe ajoutée !", ToastKind::Success);
            }
            Err(e) => app.show_toast(e, ToastKind::Error),
        }
    }

    modal_window("task_modal", 480.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, task_icon, title) {
            app.active_modal = None;
            return;
        }

        ui.label(RichText::new("Titre du devoir *").size(12.5).color(palette.text_muted));
        let title_response = ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut app.task_form.title)
                .hint_text("Ex. : exercices 4–5, p. 128"),
        );
        if app.task_title_focus_pending {
            title_response.request_focus();
            app.task_title_focus_pending = false;
        }
        ui.add_space(8.0);

        ui.columns(2, |cols| {
            cols[0].label(RichText::new("Matière").size(12.5).color(palette.text_muted));
            cols[0].horizontal(|ui| {
                ui.add_sized(
                    [150.0, 32.0],
                    egui::TextEdit::singleline(&mut app.task_form.subject)
                        .hint_text("Ex : Mathématiques"),
                );
                if !subjects.is_empty() {
                    egui::ComboBox::from_id_salt("task_subj_quick")
                        .width(32.0)
                        .selected_text(widgets::icon_rich(ic::CARET_DOWN, 12.0, palette.text))
                        .show_ui(ui, |ui| {
                            for s in &subjects {
                                if ui.selectable_label(app.task_form.subject == *s, s).clicked() {
                                    app.task_form.subject = s.clone();
                                }
                            }
                        });
                }
            });

            cols[1].label(
                RichText::new("Échéance (JJ/MM/AAAA)")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[1].horizontal(|ui| {
                let date_field_width = (ui.available_width() - 100.0).max(70.0);
                ui.add_sized(
                    [date_field_width, 32.0],
                    egui::TextEdit::singleline(&mut app.task_form.due_date).hint_text("19/12/2026"),
                );
                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Choisir", ic::CALENDAR_BLANK),
                )
                .clicked()
                {
                    let selected_date = normalize_task_date_input(&app.task_form.due_date)
                        .ok()
                        .and_then(|date| parse_date(&date))
                        .unwrap_or_else(|| chrono::Local::now().date_naive());
                    app.task_calendar_month = selected_date;
                    app.task_calendar_open = true;
                }
            });
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Échéance rapide :").size(11.5).color(palette.text_muted));
            for (label, date) in [
                ("Aujourd'hui", Some(task_date_after(0))),
                ("Demain", Some(task_date_after(1))),
                ("Sans date", None),
            ] {
                if widgets::secondary_button(ui, palette, label).clicked() {
                    app.task_form.due_date = date.unwrap_or_default();
                }
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("Priorité").size(12.5).color(palette.text_muted));
        ui.columns(3, |pcols| {
            for (idx, prio) in [Priority::Low, Priority::Medium, Priority::High]
                .into_iter()
                .enumerate()
            {
                let selected = app.task_form.priority == prio;
                if widgets::chip_button(&mut pcols[idx], palette, prio.label_fr(), selected, None)
                    .clicked()
                {
                    app.task_form.priority = prio;
                }
            }
        });

        ui.add_space(8.0);
        ui.label(
            RichText::new("Description / Consignes (optionnel)")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 72.0],
            egui::TextEdit::multiline(&mut app.task_form.description)
                .hint_text("Détails, liens ou consignes..."),
        );

        ui.add_space(8.0);
        ui.label(
            RichText::new("Pièce jointe (PDF, document...)")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.horizontal(|ui| {
            let btn_lbl = if app.task_form.attachment.is_some() {
                format!("{} Changer de fichier", ic::PAPERCLIP)
            } else {
                format!("{} Joindre un fichier", ic::PAPERCLIP)
            };
            if widgets::secondary_button(ui, palette, &btn_lbl).clicked() {
                match storage::pick_and_save_attachment(false) {
                    Ok(Some(path)) => app.task_form.attachment = Some(path),
                    Ok(None) => {}
                    Err(e) => app.show_toast(e, ToastKind::Error),
                }
            }
            if let Some(ref att) = app.task_form.attachment.clone() {
                let name = std::path::Path::new(att)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(att);
                ui.label(RichText::new(name).size(12.0).color(palette.primary));
                if widgets::icon_action_button(
                    ui,
                    palette,
                    ic::X,
                    palette.urgent,
                    "Retirer la pièce jointe",
                )
                .clicked()
                {
                    app.task_form.attachment = None;
                }
            }
        });

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let save_lbl = if is_editing {
                    format!("{} Mettre à jour", ic::CHECK)
                } else {
                    format!("{} Enregistrer", ic::CHECK)
                };
                if widgets::primary_button(ui, palette, &save_lbl).clicked() {
                    let title_clean = app.task_form.title.trim().to_string();
                    if title_clean.is_empty() {
                        app.show_toast("Le titre du devoir est obligatoire", ToastKind::Error);
                        return;
                    }
                    let due_date = match normalize_task_date_input(&app.task_form.due_date) {
                        Ok(date) => date,
                        Err(()) => {
                            app.show_toast(
                                "Date invalide. Utilise le format JJ/MM/AAAA.",
                                ToastKind::Error,
                            );
                            return;
                        }
                    };
                    let desc = {
                        let d = app.task_form.description.trim();
                        if d.is_empty() {
                            None
                        } else {
                            Some(d.to_string())
                        }
                    };
                    if let Some(edit_id) = app.task_form.editing_id.clone() {
                        let Some(existing) =
                            app.data.tasks.iter_mut().find(|t| t.id == edit_id)
                        else {
                            app.show_toast(
                                "Ce devoir n'existe plus. Ferme puis rouvre le formulaire.",
                                ToastKind::Error,
                            );
                            return;
                        };
                        existing.title = title_clean;
                        existing.subject = app.task_form.subject.trim().to_string();
                        existing.due_date = due_date;
                        existing.priority = app.task_form.priority;
                        existing.description = desc;
                        existing.attachment = app.task_form.attachment.clone();
                        app.schedule_save();
                        app.show_toast("Devoir mis à jour", ToastKind::Success);
                    } else {
                        let new_task = Task {
                            id: Id::from_timestamp(),
                            title: title_clean,
                            subject: app.task_form.subject.trim().to_string(),
                            due_date,
                            priority: app.task_form.priority,
                            description: desc,
                            completed: false,
                            attachment: app.task_form.attachment.clone(),
                            created_at: Some(chrono::Utc::now().to_rfc3339()),
                        };
                        app.data.tasks.insert(0, new_task);
                        app.tasks_filter = TaskFilterStatus::All;
                        app.tasks_search.clear();
                        app.tasks_subject_filter = "all".to_string();
                        app.set_tab(ActiveTab::Tasks);
                        app.schedule_save();
                        app.show_toast("Devoir ajouté avec succès !", ToastKind::Success);
                    }
                    app.active_modal = None;
                }

                if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                    app.active_modal = None;
                }
            });
        });
    });

    if app.task_calendar_open {
        render_task_date_picker(app, ctx, palette);
    }
}

fn render_task_date_picker(app: &mut HomeworkApp, ctx: &egui::Context, palette: &ThemePalette) {
    let month_start = NaiveDate::from_ymd_opt(
        app.task_calendar_month.year(),
        app.task_calendar_month.month(),
        1,
    )
    .unwrap_or(app.task_calendar_month);
    let days_in_month = (28..=31)
        .rev()
        .find(|day| {
            NaiveDate::from_ymd_opt(month_start.year(), month_start.month(), *day).is_some()
        })
        .unwrap_or(28);
    let first_weekday = month_start.weekday().num_days_from_monday() as i64;
    let selected_date = normalize_task_date_input(&app.task_form.due_date)
        .ok()
        .and_then(|date| parse_date(&date));
    let today = chrono::Local::now().date_naive();

    modal_window("task_date_picker", 370.0, palette, 0.0).show(ctx, |ui| {
        ui.horizontal(|ui| {
            if widgets::icon_action_button(
                ui,
                palette,
                ic::CARET_LEFT,
                palette.text_dim,
                "Mois précédent",
            )
            .clicked()
            {
                if let Some(previous) = month_start.checked_sub_months(chrono::Months::new(1)) {
                    app.task_calendar_month = previous;
                }
            }
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    french_month_name(month_start.month()),
                    month_start.year()
                ))
                .font(FontId::new(16.0, font_bold()))
                .color(palette.text),
            );
            if widgets::icon_action_button(
                ui,
                palette,
                ic::CARET_RIGHT,
                palette.text_dim,
                "Mois suivant",
            )
            .clicked()
            {
                if let Some(next) = month_start.checked_add_months(chrono::Months::new(1)) {
                    app.task_calendar_month = next;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_action_button(ui, palette, ic::X, palette.text_muted, "Fermer")
                    .clicked()
                {
                    app.task_calendar_open = false;
                }
            });
        });

        ui.add_space(8.0);
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);
        let weekdays = ["Lu", "Ma", "Me", "Je", "Ve", "Sa", "Di"];
        ui.columns(7, |cols| {
            for (col, day) in cols.iter_mut().zip(weekdays) {
                col.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(day)
                            .font(FontId::new(11.5, font_bold()))
                            .color(palette.text_muted),
                    );
                });
            }
        });

        for week in 0..6 {
            ui.columns(7, |cols| {
                for (weekday, col) in cols.iter_mut().enumerate() {
                    let day = (week * 7 + weekday) as i64 - first_weekday + 1;
                    if (1..=days_in_month as i64).contains(&day) {
                        let date = month_start + ChronoDuration::days(day - 1);
                        let selected = selected_date == Some(date);
                        let response = widgets::chip_button(
                            col,
                            palette,
                            &day.to_string(),
                            selected,
                            Some(palette.primary),
                        );
                        if response.clicked() {
                            app.task_form.due_date =
                                format_task_date_input(&date.format("%Y-%m-%d").to_string());
                            app.task_calendar_open = false;
                        }
                        if date == today && !selected {
                            col.painter().circle_filled(
                                egui::pos2(response.rect.center().x, response.rect.bottom() - 3.0),
                                2.0,
                                palette.primary,
                            );
                        }
                    } else {
                        col.add_sized([32.0, 34.0], egui::Label::new(""));
                    }
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, palette, "Aujourd'hui").clicked() {
                app.task_form.due_date = task_date_after(0);
                app.task_calendar_open = false;
            }
            if widgets::secondary_button(ui, palette, "Effacer").clicked() {
                app.task_form.due_date.clear();
                app.task_calendar_open = false;
            }
        });
    });
}

fn render_course_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let subjects: Vec<String> = app
        .data
        .courses_list
        .iter()
        .map(|s| s.subject.clone())
        .collect();

    // Drag & drop PDF support
    let dropped_pdf = ctx.input(|i| {
        i.raw
            .dropped_files
            .first()
            .and_then(|f| f.path.clone())
    });
    if let Some(src) = dropped_pdf {
        let is_pdf = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("pdf"))
            .unwrap_or(false);
        if is_pdf {
            match storage::copy_to_attachments(&src) {
                Ok(saved) => {
                    app.course_form.pdf_path = Some(saved.to_string_lossy().to_string());
                    app.show_toast("PDF importé par glisser-déposer !", ToastKind::Success);
                }
                Err(e) => app.show_toast(e, ToastKind::Error),
            }
        } else {
            app.show_toast("Veuillez déposer un fichier .pdf", ToastKind::Error);
        }
    }

    modal_window("course_modal", 480.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::BOOKS, "Nouveau Cours / Fiche PDF") {
            app.active_modal = None;
            return;
        }

        ui.label(RichText::new("Matière *").size(12.5).color(palette.text_muted));
        egui::ComboBox::from_id_salt("course_subject_combo")
            .width(ui.available_width())
            .selected_text(if app.course_form.subject.is_empty() {
                "-- Choisir une matière --"
            } else {
                &app.course_form.subject
            })
            .show_ui(ui, |ui| {
                for s in &subjects {
                    ui.selectable_value(&mut app.course_form.subject, s.clone(), s);
                }
            });

        ui.add_space(8.0);
        ui.label(
            RichText::new("Titre du cours *")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut app.course_form.title)
                .hint_text("Ex : Les fonctions affines"),
        );

        ui.add_space(8.0);
        ui.label(
            RichText::new("Description / Résumé")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 56.0],
            egui::TextEdit::multiline(&mut app.course_form.description)
                .hint_text("Notions clés, formules..."),
        );

        ui.add_space(8.0);
        ui.label(
            RichText::new("Fichier PDF (optionnel)")
                .size(12.5)
                .color(palette.text_muted),
        );
        let pdf_label = app
            .course_form
            .pdf_path
            .as_deref()
            .and_then(|p| std::path::Path::new(p).file_name().and_then(|s| s.to_str()))
            .unwrap_or("Cliquez pour choisir un PDF");

        if widgets::secondary_button(ui, palette, &format!("{} {pdf_label}", ic::FILE_PDF))
            .clicked()
        {
            match storage::pick_and_save_attachment(true) {
                Ok(Some(path)) => app.course_form.pdf_path = Some(path),
                Ok(None) => {}
                Err(e) => app.show_toast(e, ToastKind::Error),
            }
        }

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Enregistrer le cours", ic::CHECK),
                )
                .clicked()
                {
                    let title = app.course_form.title.trim().to_string();
                    let subj = app.course_form.subject.trim().to_string();
                    if title.is_empty() || subj.is_empty() {
                        app.show_toast(
                            "Veuillez renseigner la matière et le titre",
                            ToastKind::Error,
                        );
                        return;
                    }
                    let desc = {
                        let d = app.course_form.description.trim();
                        if d.is_empty() {
                            None
                        } else {
                            Some(d.to_string())
                        }
                    };
                    let course = Course {
                        id: Id::from_timestamp(),
                        title,
                        description: desc,
                        pdf: app.course_form.pdf_path.clone(),
                        date: app.course_form.date.clone(),
                    };
                    app.add_course(&subj, course);
                    app.active_modal = None;
                }

                if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                    app.active_modal = None;
                }
            });
        });
    });
}

fn render_subject_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    modal_window("subject_modal", 420.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::FOLDER_PLUS, "Nouvelle Matière") {
            app.active_modal = None;
            return;
        }

        ui.label(
            RichText::new("Nom de la matière *")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut app.subject_name_input)
                .hint_text("Ex : Philosophie, Informatique..."),
        );

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(ui, palette, &format!("{} Créer la matière", ic::PLUS))
                    .clicked()
                {
                    let name = app.subject_name_input.clone();
                    if !name.trim().is_empty() {
                        app.add_subject(&name);
                        app.active_modal = None;
                    }
                }
                if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                    app.active_modal = None;
                }
            });
        });
    });
}

fn render_grade_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let subjects = app.available_subjects();

    modal_window("grade_modal", 440.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::EXAM, "Ajouter une Note") {
            app.active_modal = None;
            return;
        }

        ui.label(RichText::new("Matière *").size(12.5).color(palette.text_muted));
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 38.0, 32.0],
                egui::TextEdit::singleline(&mut app.grade_form.subject)
                    .hint_text("Ex : Mathématiques"),
            );
            if !subjects.is_empty() {
                egui::ComboBox::from_id_salt("grade_subj_pick")
                    .width(24.0)
                    .selected_text("")
                    .show_ui(ui, |ui| {
                        for s in &subjects {
                            if ui.selectable_label(app.grade_form.subject == *s, s).clicked() {
                                app.grade_form.subject = s.clone();
                            }
                        }
                    });
            }
        });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            cols[0].label(
                RichText::new("Note obtenue *")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[0].add(
                egui::DragValue::new(&mut app.grade_form.value)
                    .speed(0.25)
                    .range(0.0..=app.grade_form.max.max(1.0)),
            );

            cols[1].label(
                RichText::new("Barème (sur)")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[1].add(
                egui::DragValue::new(&mut app.grade_form.max)
                    .speed(1.0)
                    .range(1.0..=100.0),
            );
        });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            cols[0].label(
                RichText::new("Coefficient")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[0].add(
                egui::DragValue::new(&mut app.grade_form.weight)
                    .speed(0.25)
                    .range(0.25..=20.0),
            );

            cols[1].label(
                RichText::new("Période / Trimestre")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            egui::ComboBox::from_id_salt("grade_trim_combo")
                .selected_text(match app.grade_form.trimester.as_str() {
                    "T2" => "Trimestre 2",
                    "T3" => "Trimestre 3",
                    _ => "Trimestre 1",
                })
                .show_ui(&mut cols[1], |ui| {
                    ui.selectable_value(
                        &mut app.grade_form.trimester,
                        "T1".to_string(),
                        "Trimestre 1",
                    );
                    ui.selectable_value(
                        &mut app.grade_form.trimester,
                        "T2".to_string(),
                        "Trimestre 2",
                    );
                    ui.selectable_value(
                        &mut app.grade_form.trimester,
                        "T3".to_string(),
                        "Trimestre 3",
                    );
                });
        });

        ui.add_space(8.0);
        ui.label(
            RichText::new("Intitulé du devoir / contrôle (optionnel)")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut app.grade_form.title)
                .hint_text("Ex : Contrôle n°2 Théorème de Pythagore"),
        );

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Enregistrer la note", ic::CHECK),
                )
                .clicked()
                {
                    let subj = app.grade_form.subject.trim().to_string();
                    if subj.is_empty() {
                        app.show_toast("Matière requise", ToastKind::Error);
                        return;
                    }
                    let title = {
                        let t = app.grade_form.title.trim();
                        if t.is_empty() {
                            None
                        } else {
                            Some(t.to_string())
                        }
                    };
                    let new_grade = Grade {
                        id: Id::from_timestamp(),
                        subject: subj,
                        value: app.grade_form.value,
                        max: Some(app.grade_form.max),
                        weight: app.grade_form.weight,
                        title,
                        trimester: Some(app.grade_form.trimester.clone()),
                        date: app.grade_form.date.clone(),
                    };
                    app.data.grades.insert(0, new_grade);
                    app.schedule_save();
                    app.show_toast("Note enregistrée !", ToastKind::Success);
                    app.active_modal = None;
                }
                if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                    app.active_modal = None;
                }
            });
        });
    });
}

fn render_slot_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let is_editing = app.slot_form.editing_id.is_some();
    let title = if is_editing {
        "Modifier le créneau"
    } else {
        "Ajouter un créneau"
    };
    let subjects = app.available_subjects();
    let all_times = timetable_all_slots();
    let slot_colors = [
        ("#6366f1", "Violet"),
        ("#22c55e", "Vert"),
        ("#f59e0b", "Orange"),
        ("#ef4444", "Rouge"),
        ("#3b82f6", "Bleu"),
        ("#ec4899", "Rose"),
        ("#14b8a6", "Cyan"),
        ("#a855f7", "Mauve"),
    ];

    modal_window("slot_modal", 480.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::CALENDAR_PLUS, title) {
            app.active_modal = None;
            return;
        }

        ui.label(RichText::new("Matière *").size(12.5).color(palette.text_muted));
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 38.0, 32.0],
                egui::TextEdit::singleline(&mut app.slot_form.subject)
                    .hint_text("Ex : Mathématiques"),
            );
            if !subjects.is_empty() {
                egui::ComboBox::from_id_salt("slot_subj_pick")
                    .width(24.0)
                    .selected_text("")
                    .show_ui(ui, |ui| {
                        for s in &subjects {
                            if ui.selectable_label(app.slot_form.subject == *s, s).clicked() {
                                app.slot_form.subject = s.clone();
                            }
                        }
                    });
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("Jour *").size(12.5).color(palette.text_muted));
        egui::ComboBox::from_id_salt("slot_day_combo")
            .width(ui.available_width())
            .selected_text(&app.slot_form.day)
            .show_ui(ui, |ui| {
                for d in ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi"] {
                    ui.selectable_value(&mut app.slot_form.day, d.to_string(), d);
                }
            });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            cols[0].label(
                RichText::new("Heure de début *")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            egui::ComboBox::from_id_salt("slot_start_combo")
                .selected_text(&app.slot_form.start_time)
                .show_ui(&mut cols[0], |ui| {
                    for t in &all_times {
                        if ui
                            .selectable_value(&mut app.slot_form.start_time, t.clone(), t)
                            .clicked()
                            && app.slot_form.end_time <= app.slot_form.start_time
                        {
                            app.slot_form.end_time = crate::app::next_time_slot(t);
                        }
                    }
                });

            cols[1].label(
                RichText::new("Heure de fin *")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            egui::ComboBox::from_id_salt("slot_end_combo")
                .selected_text(&app.slot_form.end_time)
                .show_ui(&mut cols[1], |ui| {
                    for t in all_times.iter().filter(|t| *t > &app.slot_form.start_time) {
                        ui.selectable_value(&mut app.slot_form.end_time, t.clone(), t);
                    }
                });
        });

        ui.add_space(8.0);
        ui.label(
            RichText::new("Salle (optionnel)")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_sized(
            [ui.available_width(), 32.0],
            egui::TextEdit::singleline(&mut app.slot_form.room).hint_text("Ex : Salle 201"),
        );

        ui.add_space(8.0);
        ui.label(RichText::new("Couleur").size(12.5).color(palette.text_muted));
        ui.horizontal(|ui| {
            for (hex, label) in slot_colors {
                let col = parse_hex_color(hex).unwrap_or(palette.primary);
                let selected = app.slot_form.color == hex;
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                ui.painter().circle_filled(rect.center(), 12.0, col);
                if selected {
                    ui.painter()
                        .circle_stroke(rect.center(), 13.5, Stroke::new(2.5_f32, palette.text));
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        ic::CHECK,
                        FontId::new(12.0, font_bold()),
                        Color32::WHITE,
                    );
                }
                if resp.on_hover_text(label).clicked() {
                    app.slot_form.color = hex.to_string();
                }
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("Semaine").size(12.5).color(palette.text_muted));
        ui.horizontal(|ui| {
            for (code, label) in [("A", "Semaine A"), ("B", "Semaine B"), ("AB", "Les deux")] {
                let active = app.slot_form.week == code;
                if widgets::chip_button(ui, palette, label, active, None).clicked() {
                    app.slot_form.week = code.to_string();
                }
            }
        });

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if let Some(edit_id) = app.slot_form.editing_id.clone() {
                if ui
                    .add(egui::Button::new(widgets::text_with_icons(
                        &format!("{} Supprimer", ic::TRASH),
                        FontId::new(14.0, font_semibold()),
                        palette.urgent,
                    ))
                    .stroke(Stroke::NONE))
                    .clicked()
                {
                    app.data.timetable.retain(|s| s.id != edit_id);
                    app.schedule_save();
                    app.show_toast("Créneau supprimé", ToastKind::Info);
                    app.active_modal = None;
                    return;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(ui, palette, &format!("{} Enregistrer", ic::CHECK))
                    .clicked()
                {
                    let subj = app.slot_form.subject.trim().to_string();
                    if subj.is_empty() {
                        app.show_toast("La matière est obligatoire", ToastKind::Error);
                        return;
                    }
                    let room = {
                        let r = app.slot_form.room.trim();
                        if r.is_empty() {
                            None
                        } else {
                            Some(r.to_string())
                        }
                    };

                    if let Some(edit_id) = app.slot_form.editing_id.clone() {
                        if let Some(existing) =
                            app.data.timetable.iter_mut().find(|s| s.id == edit_id)
                        {
                            existing.day = app.slot_form.day.clone();
                            existing.start_time = app.slot_form.start_time.clone();
                            existing.end_time = app.slot_form.end_time.clone();
                            existing.subject = subj;
                            existing.room = room;
                            existing.color = Some(app.slot_form.color.clone());
                            existing.week = Some(app.slot_form.week.clone());
                        }
                        app.schedule_save();
                        app.show_toast("Créneau mis à jour", ToastKind::Success);
                    } else {
                        app.data.timetable.push(TimetableSlot {
                            id: Id::from_timestamp(),
                            day: app.slot_form.day.clone(),
                            start_time: app.slot_form.start_time.clone(),
                            end_time: app.slot_form.end_time.clone(),
                            subject: subj,
                            room,
                            color: Some(app.slot_form.color.clone()),
                            week: Some(app.slot_form.week.clone()),
                        });
                        app.schedule_save();
                        app.show_toast("Créneau ajouté !", ToastKind::Success);
                    }
                    app.active_modal = None;
                }
                if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                    app.active_modal = None;
                }
            });
        });
    });
}

fn render_simulator_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let refs: Vec<&Grade> = app.data.grades.iter().collect();
    let current = compute_weighted_average(&refs);
    let mut sum = 0.0;
    let mut coef_sum = 0.0;
    for g in &app.data.grades {
        let c = if g.weight > 0.0 { g.weight } else { 1.0 };
        let m = g.max.unwrap_or(20.0).max(1.0);
        sum += ((g.value / m) * 20.0) * c;
        coef_sum += c;
    }
    let new_avg = if coef_sum > 0.0 {
        (sum + app.sim_grade * app.sim_coef) / (coef_sum + app.sim_coef)
    } else {
        app.sim_grade
    };
    let delta = current.map(|c| new_avg - c).unwrap_or(0.0);

    modal_window("simulator_modal", 440.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::CALCULATOR, "Simulateur de Moyenne") {
            app.active_modal = None;
            return;
        }

        ui.label(
            RichText::new("Simule l'impact d'une prochaine note sur ta moyenne générale.")
                .size(12.5)
                .color(palette.text_muted),
        );
        ui.add_space(10.0);

        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Moyenne actuelle :")
                        .size(13.5)
                        .color(palette.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cur_txt = current
                        .map(|c| format!("{c:.2}/20"))
                        .unwrap_or_else(|| "--/20".to_string());
                    ui.label(
                        RichText::new(cur_txt)
                            .size(16.0)
                            .strong()
                            .color(palette.primary),
                    );
                });
            });
        });

        ui.add_space(10.0);
        ui.columns(2, |cols| {
            cols[0].label(
                RichText::new("Note simulée (/20)")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[0].add(
                egui::DragValue::new(&mut app.sim_grade)
                    .speed(0.5)
                    .range(0.0..=20.0),
            );

            cols[1].label(
                RichText::new("Coefficient")
                    .size(12.5)
                    .color(palette.text_muted),
            );
            cols[1].add(
                egui::DragValue::new(&mut app.sim_coef)
                    .speed(0.5)
                    .range(0.5..=20.0),
            );
        });

        ui.add_space(12.0);
        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Nouvelle moyenne :")
                        .size(13.5)
                        .color(palette.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{new_avg:.2} / 20"))
                            .size(18.0)
                            .strong()
                            .color(palette.accent),
                    );
                });
            });
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Évolution :")
                        .size(13.0)
                        .color(palette.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let sign = if delta >= 0.0 { "+" } else { "" };
                    let col = if delta >= 0.0 {
                        palette.success
                    } else {
                        palette.urgent
                    };
                    ui.label(
                        RichText::new(format!("{sign}{delta:.2} pts"))
                            .size(14.0)
                            .strong()
                            .color(col),
                    );
                });
            });
        });

        ui.add_space(14.0);
        if widgets::primary_button(ui, palette, "Fermer").clicked() {
            app.active_modal = None;
        }
    });
}

fn render_pdf_viewer_modal(app: &mut HomeworkApp, ctx: &egui::Context, palette: &ThemePalette) {
    let screen = ctx.screen_rect();
    let win_w = (screen.width() - 32.0).clamp(520.0, 1120.0);
    let win_h = (screen.height() - 32.0).clamp(420.0, 900.0);

    let file_name = app
        .pdf_viewer
        .path
        .as_deref()
        .and_then(|p| std::path::Path::new(p).file_name().and_then(|s| s.to_str()))
        .unwrap_or("Document PDF")
        .to_string();
    let tex_opt = app.pdf_viewer.get_or_render_page(ctx);
    let total_pages = app.pdf_viewer.total_pages;
    let current_page = app.pdf_viewer.current_page;
    let page_count_warning = app.pdf_viewer.page_count_warning.clone();
    let render_error = app.pdf_viewer.error.clone();
    let zoom = app.pdf_viewer.scale;

    egui::Window::new("pdf_viewer_modal")
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(win_w, win_h))
        .frame(
            egui::Frame::NONE
                .fill(palette.bg_main)
                .stroke(Stroke::new(1.5_f32, palette.border))
                .corner_radius(if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(16)
                })
                .shadow(card_shadow(palette))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(widgets::icon_rich(ic::FILE_PDF, 19.0, palette.primary));
                ui.label(widgets::title_rich(&file_name, 15.0, palette));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::X,
                        palette.text_muted,
                        "Fermer le lecteur",
                    )
                    .clicked()
                    {
                        app.pdf_viewer.close();
                        app.active_modal = None;
                        return;
                    }
                    if widgets::secondary_button(
                        ui,
                        palette,
                        &format!("{} Ouvrir à l'extérieur", ic::ARROW_SQUARE_OUT),
                    )
                    .clicked()
                    {
                        if let Err(error) = app.pdf_viewer.open_externally() {
                            app.show_toast(error, ToastKind::Error);
                        }
                    }
                    ui.separator();
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::MAGNIFYING_GLASS_PLUS,
                        palette.text,
                        "Zoomer",
                    )
                    .clicked()
                    {
                        app.pdf_viewer.scale = (app.pdf_viewer.scale + 0.2).min(2.5);
                    }
                    ui.label(
                        RichText::new(format!("{}%", (zoom * 100.0).round() as i32))
                            .size(12.5)
                            .color(palette.text_muted),
                    );
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::MAGNIFYING_GLASS_MINUS,
                        palette.text,
                        "Dézoomer",
                    )
                    .clicked()
                    {
                        app.pdf_viewer.scale = (app.pdf_viewer.scale - 0.2).max(0.6);
                    }
                    if widgets::secondary_button(ui, palette, "100%").clicked() {
                        app.pdf_viewer.scale = 1.0;
                    }
                    ui.separator();
                    if ui
                    .add_enabled(
                        current_page < total_pages.max(1),
                        egui::Button::new(widgets::icon_rich(
                            ic::CARET_RIGHT,
                            16.0,
                            palette.text,
                        ))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::splat(32.0)),
                    )
                    .on_hover_text("Page suivante")
                    .clicked()
                    {
                        app.pdf_viewer.set_page(current_page.saturating_add(1));
                    }
                    ui.label(
                        RichText::new(if total_pages == 0 {
                            format!("Page {current_page} / …")
                        } else {
                            format!("Page {current_page} / {total_pages}")
                        })
                        .size(12.5)
                        .color(palette.text_muted),
                    );
                    if ui
                    .add_enabled(
                        current_page > 1,
                        egui::Button::new(widgets::icon_rich(
                            ic::CARET_LEFT,
                            16.0,
                            palette.text,
                        ))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::splat(32.0)),
                    )
                    .on_hover_text("Page précédente")
                    .clicked()
                    {
                        app.pdf_viewer.set_page(current_page.saturating_sub(1));
                    }
                });
            });

            ui.separator();
            if let Some(warning) = page_count_warning {
                ui.label(
                    RichText::new(warning)
                        .size(11.5)
                        .color(palette.warning),
                );
            }
            egui::Frame::NONE
                .fill(palette.bg_input)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(ui.available_width(), ui.available_height()));
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if let Some(texture) = tex_opt {
                                let tex_size = texture.size_vec2();
                                let display_w = ui.available_width().max(1.0) * zoom;
                                let display_h = display_w * tex_size.y / tex_size.x.max(1.0);
                                ui.vertical_centered(|ui| {
                                    ui.image((
                                        texture.id(),
                                        Vec2::new(display_w.max(1.0), display_h.max(1.0)),
                                    ));
                                });
                            } else if let Some(error) = render_error {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(70.0);
                                    ui.label(widgets::icon_rich(
                                        ic::WARNING_CIRCLE,
                                        38.0,
                                        palette.urgent,
                                    ));
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(error)
                                            .size(14.0)
                                            .color(palette.text_dim),
                                    );
                                    ui.add_space(10.0);
                                    if widgets::secondary_button(
                                        ui,
                                        palette,
                                        &format!("{} Ouvrir avec l'application système", ic::ARROW_SQUARE_OUT),
                                    )
                                    .clicked()
                                    {
                                        if let Err(error) = app.pdf_viewer.open_externally() {
                                            app.show_toast(error, ToastKind::Error);
                                        }
                                    }
                                });
                            } else {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(90.0);
                                    ui.spinner();
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(if total_pages == 0 {
                                            "Lecture du document…"
                                        } else {
                                            "Rendu de la page…"
                                        })
                                        .size(13.0)
                                        .color(palette.text_muted),
                                    );
                                });
                            }
                        });
                });
        });
}

fn render_changelog_modal(
    app: &mut HomeworkApp,
    ctx: &egui::Context,
    palette: &ThemePalette,
    slide_y: f32,
) {
    let entries = [
        (
            "v1.0.0-beta.1 (Bêta — 100% Rust Natif)",
            "Réécriture native Rust + egui",
            palette.primary,
            vec![
                (
                    "Réécriture complète 100% Rust",
                    "Application entièrement réécrite en Rust natif avec egui/eframe : binaire unique ultra-rapide, zéro Electron/Node.js et consommation RAM minimale.",
                    ic::LIGHTNING,
                ),
                (
                    "Emploi du temps éditable & Export ICS",
                    "Planning hebdomadaire interactif (Semaines A/B, couleurs, salles) et exportation iCalendar (.ics) native en Rust.",
                    ic::CALENDAR_BLANK,
                ),
                (
                    "Thèmes & Mode Minecraft 3D",
                    "Conservation des 8 thèmes (Vert, Bleu, Rouge, Violet, Orange, Bleu ciel, Clair, Minecraft) avec police Monocraft et son XP.",
                    ic::SWORD,
                ),
                (
                    "Visionneuse PDF & Graphiques natifs",
                    "Lecteur PDF intégré (zoom, pagination) et graphiques Tableau de bord / Carnet de notes rendus directement en GPU.",
                    ic::FILE_PDF,
                ),
            ],
        ),
        (
            "v2.5.6",
            "Gestionnaire de Mises à Jour & Correctifs",
            palette.accent,
            vec![
                (
                    "Sélecteur de version personnalisée",
                    "Choix et installation de n'importe quelle version publiée sur GitHub directement depuis les paramètres.",
                    ic::LIST_DASHES,
                ),
                (
                    "Suivi de progression en temps réel",
                    "Barre de progression et décompte précis des mégaoctets téléchargés.",
                    ic::DOWNLOAD_SIMPLE,
                ),
            ],
        ),
        (
            "v2.4.0",
            "Système & Notifications",
            palette.warning,
            vec![
                (
                    "Programme du Jour & Simulateur de Notes",
                    "Aperçu immédiat des devoirs du jour et simulateur pondéré par trimestres (T1, T2, T3).",
                    ic::CALCULATOR,
                ),
                (
                    "Notifications de Rappel Intelligentes",
                    "Alertes discrètes pour les devoirs urgents sous 24h.",
                    ic::BELL_RINGING,
                ),
            ],
        ),
    ];

    let changelog_scroll_height = (ctx.screen_rect().height() - 240.0).clamp(320.0, 680.0);
    modal_window("changelog_modal", 760.0, palette, slide_y).show(ctx, |ui| {
        if modal_header(ui, palette, ic::SPARKLE, "Journal des Nouveautés") {
            app.active_modal = None;
            return;
        }

        egui::ScrollArea::vertical()
            .max_height(changelog_scroll_height)
            .show(ui, |ui| {
                for (ver, badge, badge_col, items) in &entries {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*ver).size(17.0).strong());
                        widgets::badge_pill(ui, palette, badge, palette.bg_card, *badge_col);
                    });
                    ui.add_space(8.0);
                    for (t, desc, icon) in items {
                        egui::Frame::NONE
                            .fill(palette.bg_card)
                            .stroke(Stroke::new(1.0_f32, palette.border))
                            .corner_radius(if palette.is_minecraft {
                                CornerRadius::ZERO
                            } else {
                                CornerRadius::same(10)
                            })
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(widgets::icon_rich(*icon, 20.0, *badge_col));
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(*t).size(15.5).strong());
                                        ui.label(
                                            RichText::new(*desc)
                                                .size(14.0)
                                                .color(palette.text_dim),
                                        );
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                    ui.add_space(10.0);
                }
            });

        ui.add_space(10.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::primary_button(ui, palette, &format!("{} Compris !", ic::CHECK)).clicked()
            {
                app.active_modal = None;
            }
        });
    });
}
