use crate::app::HomeworkApp;
use crate::date_utils::today_french_weekday;
use crate::models::{TimetableSlot, ToastKind};
use crate::storage;
use crate::theme::{font_bold, font_semibold, parse_hex_color, ThemePalette};
use crate::widgets;
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Rect, RichText, Stroke, Vec2};
use egui_phosphor::regular as ic;

const DAYS: &[&str] = &["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi"];

fn build_time_rows() -> Vec<String> {
    let mut rows = Vec::new();
    for h in 7..=18 {
        if h == 7 {
            rows.push("07:30".to_string());
        } else if h == 18 {
            rows.push("18:00".to_string());
        } else {
            rows.push(format!("{h:02}:00"));
            rows.push(format!("{h:02}:30"));
        }
    }
    rows
}

fn slot_matches_cell(slot: &TimetableSlot, day: &str, hour: &str, selected_week: &str) -> bool {
    if slot.day != day || slot.start_time != hour {
        return false;
    }
    let w = slot.week.as_deref().unwrap_or("AB");
    if selected_week == "A" {
        w == "A" || w == "AB"
    } else {
        w == "B" || w == "AB"
    }
}

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let today_day = today_french_weekday();

    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.label(widgets::heading_rich("Emploi du temps", 22.0, palette));
            ui.label(
                RichText::new("Consulte et modifie ton emploi du temps")
                    .size(12.5)
                    .color(palette.text_muted),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::secondary_button(
                ui,
                palette,
                &format!("{} Exporter ICS", ic::CALENDAR_PLUS),
            )
            .clicked()
            {
                match storage::export_ics_dialog(&app.data.tasks) {
                    Ok(Some(_)) => app.show_toast(
                        "Calendrier ICS exporté avec succès !",
                        ToastKind::Success,
                    ),
                    Ok(None) => {}
                    Err(e) => app.show_toast(e, ToastKind::Info),
                }
            }

            if widgets::chip_button(ui, palette, "Semaine B", app.schedule_week == "B", None)
                .clicked()
            {
                app.schedule_week = "B".to_string();
            }
            if widgets::chip_button(ui, palette, "Semaine A", app.schedule_week == "A", None)
                .clicked()
            {
                app.schedule_week = "A".to_string();
            }
        });
    });

    ui.add_space(16.0);

    let time_rows = build_time_rows();
    let timetable = app.data.timetable.clone();

    let grid_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            let total_w = ui.available_width().max(700.0);
            let time_col_w = 58.0;
            let day_col_w = ((total_w - time_col_w - 30.0) / 5.0).max(120.0);

            egui::Grid::new("schedule_grid")
                .spacing([5.0, 5.0])
                .show(ui, |ui| {
                    // Header row
                    ui.allocate_exact_size(Vec2::new(time_col_w, 32.0), egui::Sense::hover());
                    for &day in DAYS {
                        let is_today = day == today_day;
                        ui.allocate_ui(Vec2::new(day_col_w, 32.0), |ui| {
                            egui::Frame::NONE
                                .fill(if is_today {
                                    palette.primary_soft
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .corner_radius(if palette.is_minecraft {
                                    CornerRadius::ZERO
                                } else {
                                    CornerRadius::same(8)
                                })
                                .show(ui, |ui| {
                                    ui.set_min_size(Vec2::new(day_col_w, 30.0));
                                    ui.centered_and_justified(|ui| {
                                        ui.label(
                                            RichText::new(day)
                                                .font(FontId::new(13.5, font_bold()))
                                                .color(if is_today {
                                                    palette.primary
                                                } else {
                                                    palette.text
                                                }),
                                        );
                                    });
                                });
                        });
                    }
                    ui.end_row();

                    for hour in &time_rows {
                        ui.allocate_ui(Vec2::new(time_col_w, 44.0), |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    RichText::new(hour)
                                        .font(FontId::new(11.5, font_semibold()))
                                        .color(palette.text_muted),
                                );
                            });
                        });

                        for &day in DAYS {
                            let found = timetable
                                .iter()
                                .find(|s| slot_matches_cell(s, day, hour, &app.schedule_week));

                            if let Some(slot) = found {
                                let bg_base = slot
                                    .color
                                    .as_deref()
                                    .and_then(parse_hex_color)
                                    .unwrap_or(palette.primary);
                                let bg_soft = Color32::from_rgba_unmultiplied(
                                    bg_base.r(),
                                    bg_base.g(),
                                    bg_base.b(),
                                    44,
                                );

                                let cell_resp = egui::Frame::NONE
                                    .fill(bg_soft)
                                    .stroke(Stroke::new(1.0_f32, bg_base))
                                    .corner_radius(if palette.is_minecraft {
                                        CornerRadius::ZERO
                                    } else {
                                        CornerRadius::same(7)
                                    })
                                    .inner_margin(Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.set_min_size(Vec2::new(day_col_w - 18.0, 36.0));
                                        ui.set_max_size(Vec2::new(day_col_w - 18.0, 36.0));
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            ui.label(
                                                RichText::new(&slot.subject)
                                                    .font(FontId::new(12.5, font_bold()))
                                                    .color(palette.text),
                                            );
                                            let room_suffix = slot
                                                .room
                                                .as_deref()
                                                .filter(|r| !r.is_empty())
                                                .map(|r| format!(" · {r}"))
                                                .unwrap_or_default();
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} → {}{room_suffix}",
                                                    slot.start_time, slot.end_time
                                                ))
                                                .size(10.5)
                                                .color(palette.text_muted),
                                            );
                                        });
                                    })
                                    .response;

                                // Colored left stripe
                                let bar_r = Rect::from_min_max(
                                    cell_resp.rect.left_top() + egui::vec2(0.0, 2.0),
                                    cell_resp.rect.left_bottom() - egui::vec2(-3.5, 2.0),
                                );
                                ui.painter()
                                    .rect_filled(bar_r, CornerRadius::same(2), bg_base);

                                let interactive = cell_resp
                                    .interact(egui::Sense::click())
                                    .on_hover_text("Modifier le créneau")
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if interactive.clicked() {
                                    app.open_edit_slot_modal(slot);
                                }
                            } else {
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(day_col_w, 44.0),
                                    egui::Sense::click(),
                                );
                                let hovered = resp.hovered();
                                let fill = if hovered {
                                    palette.bg_input
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let border = if hovered {
                                    palette.primary
                                } else {
                                    palette.border
                                };
                                ui.painter().rect(
                                    rect,
                                    if palette.is_minecraft {
                                        CornerRadius::ZERO
                                    } else {
                                        CornerRadius::same(6)
                                    },
                                    fill,
                                    Stroke::new(1.0_f32, border),
                                    egui::StrokeKind::Inside,
                                );
                                if hovered {
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        ic::PLUS,
                                        FontId::new(15.0, egui::FontFamily::Name("icons".into())),
                                        palette.primary,
                                    );
                                }
                                if resp
                                    .on_hover_text("Ajouter un cours")
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    app.open_new_slot_modal(day, hour);
                                }
                            }
                        }

                        ui.end_row();
                    }
                });
        });
    });
    widgets::paint_glass_top_highlight(ui, grid_resp.response.rect, palette);
}
