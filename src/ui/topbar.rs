use crate::app::{ActiveTab, HomeworkApp};
use crate::date_utils::today_french_full;
use crate::models::ToastKind;
use crate::theme::{font_bold, font_semibold, ThemePalette};
use crate::widgets;
use eframe::egui::{self, CornerRadius, FontId, Margin, RichText, Stroke};
use egui_phosphor::regular as ic;
use std::time::{Duration, Instant};

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let tab_icon = match app.active_tab {
        ActiveTab::Home => ic::HOUSE,
        ActiveTab::Tasks => ic::CHECK_SQUARE,
        ActiveTab::Courses => ic::BOOKS,
        ActiveTab::Dashboard => ic::CHART_LINE_UP,
        ActiveTab::Grades => ic::EXAM,
        ActiveTab::Schedule => ic::CALENDAR_BLANK,
        ActiveTab::History => ic::ARCHIVE,
        ActiveTab::Settings => ic::GEAR,
    };

    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(11)
    };

    ui.horizontal_centered(|ui| {
        // Left: Active Tab Breadcrumb Pill
        egui::Frame::NONE
            .fill(palette.primary_soft)
            .stroke(Stroke::new(1.0_f32, palette.border_active))
            .corner_radius(rounding)
            .inner_margin(Margin::symmetric(13, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(widgets::icon_rich(tab_icon, 15.5, palette.primary));
                    ui.label(
                        RichText::new(app.active_tab.label())
                            .font(FontId::new(13.5, font_bold()))
                            .color(palette.primary),
                    );
                });
            });

        ui.add_space(14.0);

        // Center-Left: Date Pill
        egui::Frame::NONE
            .fill(palette.bg_input)
            .stroke(Stroke::new(1.0_f32, palette.border))
            .corner_radius(if palette.is_minecraft {
                CornerRadius::ZERO
            } else {
                CornerRadius::same(20)
            })
            .inner_margin(Margin::symmetric(12, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(widgets::icon_rich(ic::CALENDAR, 14.0, palette.primary));
                    ui.label(
                        RichText::new(today_french_full())
                            .font(FontId::new(12.5, font_semibold()))
                            .color(palette.text_dim),
                    );
                });
            });

        // Right: Quick Add + Manual Save
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let saved_recently = app
                .saved_recently_until
                .map(|until| Instant::now() < until)
                .unwrap_or(false);

            let save_icon = if saved_recently {
                ic::CHECK
            } else {
                ic::FLOPPY_DISK
            };
            let save_color = if saved_recently {
                palette.success
            } else {
                palette.text
            };
            if ui
                .add_sized(
                    [36.0, 36.0],
                    egui::Button::new(widgets::icon_rich(save_icon, 16.0, save_color))
                        .fill(palette.bg_input)
                        .stroke(Stroke::NONE)
                        .corner_radius(rounding),
                )
                .on_hover_text("Enregistrer manuellement")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                if app.save_now() {
                    app.saved_recently_until = Some(Instant::now() + Duration::from_secs(2));
                    app.show_toast(
                        "Toutes les modifications sont enregistrées !",
                        ToastKind::Success,
                    );
                }
            }

            if widgets::primary_button(ui, palette, &format!("{} Nouveau devoir", ic::PLUS))
                .on_hover_text("Ajouter un nouveau devoir")
                .clicked()
            {
                app.open_new_task_modal();
            }
        });
    });
}
