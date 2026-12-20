use crate::app::{ActiveModal, HomeworkApp};
use crate::models::{compute_weighted_average, Grade};
use crate::theme::{font_bold, font_extrabold, subject_accent_color, ThemePalette};
use crate::widgets::{self, LinePoint};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText};
use egui_phosphor::regular as ic;
use std::collections::BTreeMap;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    // FILTER & ACTION BAR
    let bar_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let trimesters = [
                ("ALL", "Toute l'année"),
                ("T1", "Trimestre 1"),
                ("T2", "Trimestre 2"),
                ("T3", "Trimestre 3"),
            ];
            for (key, label) in trimesters {
                let active = app.grades_trimester == key;
                if widgets::chip_button(ui, palette, label, active, None).clicked() {
                    app.grades_trimester = key.to_string();
                    app.update_settings(|s| {
                        s.selected_trimester = Some(key.to_string());
                    });
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(
                    ui,
                    palette,
                    &format!("{} Ajouter une note", ic::PLUS),
                )
                .clicked()
                {
                    app.open_new_grade_modal();
                }

                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Simulateur rapide", ic::CALCULATOR),
                )
                .clicked()
                {
                    app.active_modal = Some(ActiveModal::Simulator);
                }
            });
        });
    });
    widgets::paint_glass_top_highlight(ui, bar_resp.response.rect, palette);

    ui.add_space(16.0);

    let filtered_grades: Vec<Grade> = app
        .data
        .grades
        .iter()
        .filter(|g| {
            if app.grades_trimester == "ALL" {
                return true;
            }
            g.trimester.as_deref().unwrap_or("T1") == app.grades_trimester
        })
        .cloned()
        .collect();

    let grade_refs: Vec<&Grade> = filtered_grades.iter().collect();
    let overall_avg = compute_weighted_average(&grade_refs);

    // OVERALL AVERAGE & TARGET SIMULATOR
    ui.columns(2, |cols| {
        let c0 = widgets::card_frame(palette, None).show(&mut cols[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let badge_rounding = if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(18)
                };
                egui::Frame::NONE
                    .fill(palette.primary)
                    .corner_radius(badge_rounding)
                    .inner_margin(Margin::symmetric(20, 22))
                    .show(ui, |ui| {
                        let txt = overall_avg
                            .map(|a| format!("{a:.2}"))
                            .unwrap_or_else(|| "--".to_string());
                        ui.label(
                            RichText::new(txt)
                                .font(FontId::new(26.0, font_extrabold()))
                                .color(Color32::WHITE),
                        );
                    });

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("MOYENNE GÉNÉRALE")
                            .font(FontId::new(11.0, font_bold()))
                            .color(palette.text_muted),
                    );
                    let main_txt = overall_avg
                        .map(|a| format!("{a:.2} / 20"))
                        .unwrap_or_else(|| "Aucune note".to_string());
                    ui.label(widgets::heading_rich(&main_txt, 20.0, palette));

                    if let Some(avg) = overall_avg {
                        let (mention_icon, mention, m_col) = if avg >= 16.0 {
                            (ic::TROPHY, "Mention Très Bien", palette.success)
                        } else if avg >= 14.0 {
                            (ic::STAR, "Mention Bien", palette.primary)
                        } else if avg >= 12.0 {
                            (ic::THUMBS_UP, "Mention Assez Bien", palette.accent)
                        } else if avg >= 10.0 {
                            (ic::TARGET, "Moyenne validée", palette.warning)
                        } else {
                            (ic::WARNING_CIRCLE, "Efforts requis", palette.urgent)
                        };
                        ui.horizontal(|ui| {
                            ui.label(widgets::icon_rich(mention_icon, 14.0, m_col));
                            ui.label(
                                RichText::new(mention)
                                    .font(FontId::new(13.5, font_bold()))
                                    .color(m_col),
                            );
                        });
                    }

                    let s = if filtered_grades.len() > 1 { "s" } else { "" };
                    ui.label(
                        RichText::new(format!(
                            "{} note{s} prise{s} en compte ({})",
                            filtered_grades.len(),
                            app.grades_trimester
                        ))
                        .size(11.5)
                        .color(palette.text_muted),
                    );
                });
            });
        });
        widgets::paint_glass_top_highlight(&cols[0], c0.response.rect, palette);

        let c1 = widgets::card_frame(palette, None).show(&mut cols[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(widgets::title_rich(
                    &format!("{} Objectif de Moyenne", ic::TARGET),
                    15.5,
                    palette,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.1} / 20", app.grades_target_avg))
                            .font(FontId::new(17.5, font_extrabold()))
                            .color(palette.accent),
                    );
                });
            });

            ui.add_space(6.0);
            let slider_resp = ui.add(
                egui::Slider::new(&mut app.grades_target_avg, 0.0..=20.0)
                    .step_by(0.5)
                    .show_value(false),
            );
            if slider_resp.changed() {
                let target = app.grades_target_avg;
                app.data.settings.target_average = Some(target);
                app.schedule_save();
            }

            ui.add_space(8.0);
            widgets::sub_card_frame(palette, None).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new("Note requise au prochain contrôle (coeff. 1) :")
                        .size(12.0)
                        .color(palette.text_muted),
                );
                if filtered_grades.is_empty() {
                    ui.label(widgets::semibold_rich(
                        "Ajoute des notes pour simuler",
                        14.0,
                        palette.primary,
                    ));
                } else {
                    let mut sum = 0.0;
                    let mut coef_sum = 0.0;
                    for g in &filtered_grades {
                        let c = if g.weight > 0.0 { g.weight } else { 1.0 };
                        let m = g.max.unwrap_or(20.0).max(1.0);
                        sum += ((g.value / m) * 20.0) * c;
                        coef_sum += c;
                    }
                    let needed = app.grades_target_avg * (coef_sum + 1.0) - sum;
                    if needed <= 0.0 {
                        ui.horizontal(|ui| {
                            ui.label(widgets::icon_rich(
                                ic::CHECK_CIRCLE,
                                15.0,
                                palette.success,
                            ));
                            ui.label(widgets::semibold_rich(
                                "Objectif déjà assuré ! (0/20 suffit)",
                                14.5,
                                palette.success,
                            ));
                        });
                    } else if needed > 20.0 {
                        ui.horizontal(|ui| {
                            ui.label(widgets::icon_rich(
                                ic::WARNING_CIRCLE,
                                15.0,
                                palette.urgent,
                            ));
                            ui.label(widgets::semibold_rich(
                                &format!("{needed:.2}/20 (plusieurs devoirs nécessaires)"),
                                14.5,
                                palette.urgent,
                            ));
                        });
                    } else {
                        ui.label(widgets::semibold_rich(
                            &format!("Obtenir au moins {needed:.2} / 20"),
                            14.5,
                            palette.primary,
                        ));
                    }
                }
            });
        });
        widgets::paint_glass_top_highlight(&cols[1], c1.response.rect, palette);
    });

    ui.add_space(16.0);

    // EVOLUTION CHART
    let chart_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(widgets::title_rich(
            &format!("{} Courbe d'Évolution des Notes", ic::CHART_LINE_UP),
            16.0,
            palette,
        ));
        ui.add_space(10.0);
        let mut sorted = filtered_grades.clone();
        sorted.sort_by(|a, b| a.date.cmp(&b.date));
        let points: Vec<LinePoint> = sorted
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let lbl = g
                    .title
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format!("{} (#{})", g.subject, i + 1));
                let m = g.max.unwrap_or(20.0).max(1.0);
                let val = ((g.value / m) * 20.0) as f32;
                LinePoint {
                    label: lbl,
                    value: val,
                }
            })
            .collect();
        widgets::draw_grades_line_chart(
            ui,
            palette,
            &points,
            Some(app.grades_target_avg as f32),
            230.0,
        );
    });
    widgets::paint_glass_top_highlight(ui, chart_resp.response.rect, palette);

    ui.add_space(16.0);

    // AVERAGES BY SUBJECT
    ui.label(widgets::title_rich("Moyennes par Matière", 16.5, palette));
    ui.add_space(10.0);

    let mut subj_map: BTreeMap<String, (f64, f64, usize)> = BTreeMap::new();
    for g in &filtered_grades {
        let entry = subj_map.entry(g.subject.clone()).or_insert((0.0, 0.0, 0));
        let c = if g.weight > 0.0 { g.weight } else { 1.0 };
        let m = g.max.unwrap_or(20.0).max(1.0);
        entry.0 += ((g.value / m) * 20.0) * c;
        entry.1 += c;
        entry.2 += 1;
    }

    let mut subj_avgs: Vec<(String, f64, usize)> = subj_map
        .into_iter()
        .map(|(s, (sum, coef, cnt))| (s, sum / coef.max(1.0), cnt))
        .collect();
    subj_avgs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    if subj_avgs.is_empty() {
        widgets::card_frame(palette, None).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Aucune moyenne par matière disponible.")
                    .size(13.0)
                    .color(palette.text_muted),
            );
        });
    } else {
        let cols_count = if ui.available_width() > 900.0 {
            4
        } else if ui.available_width() > 600.0 {
            2
        } else {
            1
        };
        for row in subj_avgs.chunks(cols_count) {
            ui.columns(cols_count, |cols| {
                for (idx, (subj, avg, cnt)) in row.iter().enumerate() {
                    let accent = subject_accent_color(subj, palette);
                    let r = widgets::card_frame(palette, None).show(&mut cols[idx], |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(widgets::semibold_rich(subj, 14.0, accent));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{avg:.2}/20"))
                                            .font(FontId::new(15.5, font_extrabold()))
                                            .color(palette.primary),
                                    );
                                },
                            );
                        });
                        ui.add_space(6.0);
                        let bar_col = if *avg >= 14.0 {
                            palette.success
                        } else if *avg >= 10.0 {
                            palette.primary
                        } else {
                            palette.urgent
                        };
                        widgets::progress_bar(ui, palette, (*avg / 20.0) as f32, bar_col);
                        ui.add_space(4.0);
                        let s = if *cnt > 1 { "s" } else { "" };
                        ui.label(
                            RichText::new(format!("{cnt} note{s} enregistrée{s}"))
                                .size(11.5)
                                .color(palette.text_muted),
                        );
                    });
                    widgets::paint_glass_top_highlight(&cols[idx], r.response.rect, palette);
                }
            });
            ui.add_space(10.0);
        }
    }

    ui.add_space(16.0);

    // DETAILED GRADE HISTORY
    let hist_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(widgets::title_rich(
            "Historique des Évaluations",
            16.0,
            palette,
        ));
        ui.add_space(10.0);

        if filtered_grades.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(
                    RichText::new("Aucune note enregistrée pour cette période.")
                        .size(13.5)
                        .color(palette.text_muted),
                );
                ui.add_space(20.0);
            });
        } else {
            for grade in &filtered_grades {
                widgets::sub_card_frame(palette, None).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let max_v = grade.max.unwrap_or(20.0);
                        widgets::badge_pill(
                            ui,
                            palette,
                            &format!("{}/{max_v}", grade.value),
                            palette.primary_soft,
                            palette.primary,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            let title_txt = grade
                                .title
                                .as_deref()
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or(&grade.subject);
                            ui.label(widgets::semibold_rich(title_txt, 14.5, palette.text));
                            let trim = grade.trimester.as_deref().unwrap_or("T1");
                            let date_s = if grade.date.is_empty() {
                                "Sans date"
                            } else {
                                &grade.date
                            };
                            ui.label(
                                RichText::new(format!(
                                    "{} • Coeff. {} • {trim} • {date_s}",
                                    grade.subject, grade.weight
                                ))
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
                                "Supprimer cette note",
                            )
                            .clicked()
                            {
                                app.delete_grade(&grade.id);
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        }
    });
    widgets::paint_glass_top_highlight(ui, hist_resp.response.rect, palette);
}
