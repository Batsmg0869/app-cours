use crate::app::{ActiveModal, ActiveTab, HomeworkApp};
use crate::models::APP_VERSION;
use crate::theme::{font_bold, font_extrabold, font_semibold, ThemePalette};
use crate::widgets;
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Stroke, Vec2};
use egui_phosphor::regular as ic;

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let pending_count = app.data.tasks.iter().filter(|t| !t.completed).count();

    let nav_items: &[(ActiveTab, &str, &str, Option<usize>)] = &[
        (ActiveTab::Home, "Accueil", ic::HOUSE, None),
        (
            ActiveTab::Tasks,
            "Mes Devoirs",
            ic::CHECK_SQUARE,
            Some(pending_count),
        ),
        (ActiveTab::Courses, "Cours & Fiches", ic::BOOKS, None),
        (
            ActiveTab::Dashboard,
            "Tableau de bord",
            ic::CHART_LINE_UP,
            None,
        ),
        (ActiveTab::Grades, "Carnet de notes", ic::EXAM, None),
        (ActiveTab::Schedule, "Planning", ic::CALENDAR_BLANK, None),
        (ActiveTab::History, "Archives", ic::ARCHIVE, None),
        (ActiveTab::Settings, "Paramètres", ic::GEAR, None),
    ];

    let total_height = ui.available_height();
    let footer_height = 136.0;
    let top_height = (total_height - footer_height).max(200.0);

    ui.allocate_ui(Vec2::new(ui.available_width(), top_height), |ui| {
        ui.add_space(18.0);

        // Brand Header
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            let logo_rounding = if palette.is_minecraft {
                CornerRadius::ZERO
            } else {
                CornerRadius::same(13)
            };
            let logo_resp = egui::Frame::NONE
                .fill(palette.primary)
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 65),
                ))
                .corner_radius(logo_rounding)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.label(widgets::icon_rich(ic::STUDENT, 20.0, Color32::WHITE));
                })
                .response;
            if palette.is_minecraft {
                widgets::paint_minecraft_bevel(ui, logo_resp.rect, palette);
            }

            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let title_col = if palette.is_minecraft {
                    Color32::from_rgb(255, 255, 85)
                } else {
                    palette.text
                };
                ui.label(
                    RichText::new("Planner")
                        .font(FontId::new(19.0, font_extrabold()))
                        .color(title_col),
                );

                let ver_text = format!("v{APP_VERSION} {}", ic::SPARKLE);
                if ui
                    .add(
                        egui::Label::new(widgets::text_with_icons(
                            &ver_text,
                            FontId::new(11.5, font_semibold()),
                            palette.primary,
                        ))
                        .sense(egui::Sense::click()),
                    )
                    .on_hover_text("Voir le Journal des nouveautés (Update Log)")
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.active_modal = Some(ActiveModal::Changelog);
                }
            });
        });

        ui.add_space(18.0);

        // Nav Menu
        egui::ScrollArea::vertical()
            .id_salt("sidebar_nav_scroll")
            .show(ui, |ui| {
                for &(tab, label, icon, badge) in nav_items {
                    let is_active = app.active_tab == tab;
                    let rounding = if palette.is_minecraft {
                        CornerRadius::ZERO
                    } else {
                        CornerRadius::same(12)
                    };

                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        let item_w = ui.available_width() - 10.0;
                        let (row_rect, resp) = ui.allocate_exact_size(
                            Vec2::new(item_w, 39.0),
                            egui::Sense::click(),
                        );
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

                        let fill = if is_active {
                            palette.bg_active_nav
                        } else if resp.hovered() {
                            palette.bg_card_hover
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if is_active {
                            Stroke::new(1.0_f32, palette.border_active)
                        } else {
                            Stroke::NONE
                        };

                        ui.painter()
                            .rect(row_rect, rounding, fill, stroke, egui::StrokeKind::Inside);

                        // Glowing left active indicator pill
                        if is_active {
                            let ind_rect = Rect::from_min_max(
                                Pos2::new(row_rect.left() - 3.0, row_rect.top() + 8.0),
                                Pos2::new(row_rect.left() + 1.5, row_rect.bottom() - 8.0),
                            );
                            ui.painter().rect_filled(
                                ind_rect,
                                if palette.is_minecraft {
                                    CornerRadius::ZERO
                                } else {
                                    CornerRadius::same(3)
                                },
                                palette.primary,
                            );
                        }

                        // Icon + Label + Badge inside row_rect
                        let mut child_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(row_rect.shrink2(Vec2::new(12.0, 0.0)))
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        child_ui.label(widgets::icon_rich(icon, 16.5, if is_active {
                                palette.primary
                            } else {
                                palette.text_muted
                            }));
                        child_ui.add_space(4.0);
                        child_ui.label(
                            RichText::new(label)
                                .font(FontId::new(
                                    13.5,
                                    if is_active {
                                        font_bold()
                                    } else {
                                        font_semibold()
                                    },
                                ))
                                .color(if is_active {
                                    palette.text
                                } else {
                                    palette.text_dim
                                }),
                        );

                        if let Some(count) = badge {
                            if count > 0 {
                                child_ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        widgets::badge_pill(
                                            ui,
                                            palette,
                                            &count.to_string(),
                                            if is_active {
                                                palette.primary
                                            } else {
                                                palette.primary_soft
                                            },
                                            if is_active {
                                                Color32::WHITE
                                            } else {
                                                palette.primary
                                            },
                                        );
                                    },
                                );
                            }
                        }

                        if resp.clicked() {
                            app.set_tab(tab);
                        }
                    });
                    ui.add_space(3.0);
                }
            });
    });

    // Footer
    ui.separator();
    ui.add_space(10.0);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let btn_w = ui.available_width() - 12.0;
            ui.allocate_ui(Vec2::new(btn_w, 38.0), |ui| {
                let rounding = if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(11)
                };
                let btn_resp = ui
                    .add_sized(
                        [btn_w, 38.0],
                        egui::Button::new(widgets::text_with_icons(
                            &format!("{} Nouveau devoir", ic::PLUS),
                            FontId::new(13.5, font_semibold()),
                            Color32::WHITE,
                        ))
                        .fill(palette.primary)
                        .stroke(Stroke::new(
                            if palette.is_minecraft { 2.0_f32 } else { 1.0_f32 },
                            if palette.is_minecraft {
                                Color32::BLACK
                            } else {
                                palette.primary_hover
                            },
                        ))
                        .corner_radius(rounding),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if palette.is_minecraft {
                    widgets::paint_minecraft_bevel(ui, btn_resp.rect, palette);
                }
                if btn_resp.clicked() {
                    app.open_new_task_modal();
                }
            });
        });

        ui.add_space(8.0);

        // User Profile Card
        let user_name = app.data.display_user_name().to_string();
        let initial = user_name
            .chars()
            .next()
            .unwrap_or('U')
            .to_uppercase()
            .to_string();

        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let card_w = ui.available_width() - 12.0;
            let frame_resp = egui::Frame::NONE
                .fill(palette.bg_card)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .corner_radius(if palette.is_minecraft {
                    CornerRadius::ZERO
                } else {
                    CornerRadius::same(12)
                })
                .inner_margin(Margin::symmetric(10, 9))
                .show(ui, |ui| {
                    ui.set_min_width(card_w - 22.0);
                    ui.horizontal(|ui| {
                        let (av_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
                        ui.painter()
                            .circle_filled(av_rect.center(), 17.0, palette.primary);
                        ui.painter().circle_stroke(
                            av_rect.center(),
                            17.0,
                            Stroke::new(1.5_f32, palette.accent),
                        );
                        ui.painter().text(
                            av_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &initial,
                            FontId::new(14.0, font_bold()),
                            Color32::WHITE,
                        );

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(&user_name)
                                    .font(FontId::new(13.0, font_semibold()))
                                    .color(palette.text),
                            );
                            ui.horizontal(|ui| {
                                let (dot, _) = ui.allocate_exact_size(
                                    Vec2::splat(6.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter()
                                    .circle_filled(dot.center(), 3.0, palette.success);
                                ui.label(
                                    RichText::new("En ligne")
                                        .size(11.0)
                                        .color(palette.text_muted),
                                );
                            });
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_text("Ouvrir les paramètres du profil")
                .on_hover_cursor(egui::CursorIcon::PointingHand);

            if frame_resp.clicked() {
                app.set_tab(ActiveTab::Settings);
            }
        });
    });
}
