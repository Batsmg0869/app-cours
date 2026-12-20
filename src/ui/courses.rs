use crate::app::{ActiveModal, HomeworkApp};
use crate::models::{Course, ToastKind};
use crate::storage;
use crate::theme::{font_bold, subject_accent_color, ThemePalette};
use crate::widgets;
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText};
use egui_phosphor::regular as ic;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let bar_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            widgets::search_box(
                ui,
                palette,
                &mut app.courses_search,
                "Rechercher une fiche, un chapitre, un mot-clé...",
                280.0,
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Ajouter une fiche / cours", ic::PLUS),
                )
                .clicked()
                {
                    app.open_new_course_modal();
                }

                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Nouvelle matière", ic::FOLDER_PLUS),
                )
                .clicked()
                {
                    app.subject_name_input.clear();
                    app.active_modal = Some(ActiveModal::Subject);
                }
            });
        });
    });
    widgets::paint_glass_top_highlight(ui, bar_resp.response.rect, palette);

    ui.add_space(12.0);

    let subject_counts: Vec<(String, usize)> = app
        .data
        .courses_list
        .iter()
        .map(|s| (s.subject.clone(), s.courses.len()))
        .collect();

    ui.horizontal_wrapped(|ui| {
        if widgets::chip_button(
            ui,
            palette,
            "Toutes",
            app.courses_subject_filter == "all",
            None,
        )
        .clicked()
        {
            app.courses_subject_filter = "all".to_string();
        }

        for (subj_name, count) in &subject_counts {
            let active = app.courses_subject_filter == *subj_name;
            let accent = subject_accent_color(subj_name, palette);
            if widgets::chip_button(
                ui,
                palette,
                &format!("{subj_name} ({count})"),
                active,
                Some(accent),
            )
            .clicked()
            {
                app.courses_subject_filter = subj_name.clone();
            }
        }
    });

    ui.add_space(18.0);

    let q = app.courses_search.trim().to_lowercase();
    let sections: Vec<(String, Vec<Course>)> = app
        .data
        .courses_list
        .iter()
        .filter(|s| app.courses_subject_filter == "all" || s.subject == app.courses_subject_filter)
        .filter_map(|s| {
            let courses: Vec<Course> = if q.is_empty() {
                s.courses.clone()
            } else {
                s.courses
                    .iter()
                    .filter(|c| {
                        c.title.to_lowercase().contains(&q)
                            || c.description
                                .as_deref()
                                .unwrap_or("")
                                .to_lowercase()
                                .contains(&q)
                    })
                    .cloned()
                    .collect()
            };
            if !q.is_empty() && courses.is_empty() {
                None
            } else {
                Some((s.subject.clone(), courses))
            }
        })
        .collect();

    if sections.is_empty() {
        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(38.0);
                ui.label(widgets::icon_rich(ic::FOLDER_OPEN, 46.0, palette.primary));
                ui.add_space(8.0);
                ui.label(widgets::title_rich(
                    "Aucune fiche de cours trouvée",
                    18.0,
                    palette,
                ));
                ui.label(
                    RichText::new(
                        "Commence par créer une matière ou importer tes fiches de cours PDF.",
                    )
                    .size(13.0)
                    .color(palette.text_muted),
                );
                ui.add_space(14.0);
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Ajouter ma première fiche", ic::PLUS),
                )
                .clicked()
                {
                    app.open_new_course_modal();
                }
                ui.add_space(38.0);
            });
        });
        return;
    }

    for (subj_name, courses) in sections {
        let accent = subject_accent_color(&subj_name, palette);
        let accent_soft =
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 38);

        ui.horizontal(|ui| {
            egui::Frame::NONE
                .fill(accent_soft)
                .corner_radius(if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(9)
                })
                .inner_margin(Margin::same(7))
                .show(ui, |ui| {
                    ui.label(widgets::icon_rich(ic::FOLDER, 16.0, accent));
                });
            ui.label(widgets::heading_rich(&subj_name, 19.0, palette));
            let s = if courses.len() > 1 { "s" } else { "" };
            ui.label(
                RichText::new(format!("({} fiche{s})", courses.len()))
                    .size(13.0)
                    .color(palette.text_muted),
            );
        });
        ui.add_space(10.0);

        if courses.is_empty() {
            widgets::card_frame(palette, None).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Aucune fiche enregistrée dans cette matière.")
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                });
            });
        } else {
            let cols_count = if ui.available_width() > 960.0 {
                3
            } else if ui.available_width() > 620.0 {
                2
            } else {
                1
            };
            for row in courses.chunks(cols_count) {
                ui.columns(cols_count, |cols| {
                    for (idx, course) in row.iter().enumerate() {
                        render_course_card(
                            app,
                            &mut cols[idx],
                            palette,
                            &subj_name,
                            course,
                            accent,
                        );
                    }
                });
                ui.add_space(12.0);
            }
        }

        ui.add_space(18.0);
    }
}

fn render_course_card(
    app: &mut HomeworkApp,
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    subject_name: &str,
    course: &Course,
    accent: Color32,
) {
    let resp = widgets::card_frame(palette, None)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            ui.horizontal(|ui| {
                let date_lbl = if course.date.is_empty() {
                    "Fiche de révision"
                } else {
                    &course.date
                };
                ui.label(widgets::text_with_icons(
                    &format!("{} {date_lbl}", ic::CALENDAR),
                    FontId::new(12.0, egui::FontFamily::Proportional),
                    palette.text_muted,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_action_button(
                        ui,
                        palette,
                        ic::TRASH,
                        palette.urgent,
                        "Supprimer ce cours",
                    )
                    .clicked()
                    {
                        app.delete_course(subject_name, &course.id);
                    }
                });
            });

            ui.add_space(4.0);
            ui.label(
                RichText::new(&course.title)
                    .font(FontId::new(15.5, font_bold()))
                    .color(palette.text),
            );

            if let Some(ref desc) = course.description {
                if !desc.trim().is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(desc).size(12.5).color(palette.text_dim));
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(4.0);

            if let Some(ref pdf) = course.pdf {
                ui.horizontal(|ui| {
                    if widgets::primary_button(
                        ui,
                        palette,
                        &format!("{} Lire la fiche PDF", ic::FILE_PDF),
                    )
                    .clicked()
                    {
                        app.open_pdf_viewer(pdf, ui.ctx());
                    }

                    if widgets::secondary_button(ui, palette, ic::DOWNLOAD_SIMPLE)
                        .on_hover_text("Télécharger dans vos Téléchargements")
                        .clicked()
                    {
                        match storage::download_pdf_to_downloads(pdf) {
                            Ok(_) => app.show_toast(
                                "Fichier PDF téléchargé dans vos Téléchargements !",
                                ToastKind::Success,
                            ),
                            Err(e) => app.show_toast(e, ToastKind::Error),
                        }
                    }
                });
            } else {
                ui.label(
                    RichText::new("Aucun fichier PDF rattaché")
                        .size(12.0)
                        .italics()
                        .color(palette.text_muted),
                );
            }
        })
        .response;

    widgets::paint_glass_top_highlight(ui, resp.rect, palette);

    // Accent bar on left edge
    let bar_rect = egui::Rect::from_min_max(
        resp.rect.left_top() + egui::vec2(0.0, 6.0),
        resp.rect.left_bottom() - egui::vec2(-4.0, 6.0),
    );
    ui.painter().rect_filled(
        bar_rect,
        if palette.is_minecraft {
            CornerRadius::ZERO
        } else {
            CornerRadius::same(2)
        },
        accent,
    );
}
