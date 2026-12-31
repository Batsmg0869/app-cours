use crate::models::{Priority, Toast, ToastKind};
use crate::theme::{card_shadow, font_bold, font_extrabold, font_semibold, ThemePalette};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Stroke, Vec2};
use egui_phosphor::regular as ic;
use std::f32::consts::{PI, TAU};

fn append_text_run(
    job: &mut egui::text::LayoutJob,
    text: &str,
    font_id: &FontId,
    color: Color32,
    is_icon: bool,
) {
    let font_id = if is_icon {
        FontId::new(font_id.size, egui::FontFamily::Name("icons".into()))
    } else {
        font_id.clone()
    };
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id,
            color,
            ..Default::default()
        },
    );
}

pub fn text_with_icons(text: &str, font_id: FontId, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut run_start = 0;
    let mut run_is_icon = None;

    for (index, character) in text.char_indices() {
        let is_icon = ('\u{e000}'..='\u{f8ff}').contains(&character);
        if let Some(previous_is_icon) = run_is_icon {
            if previous_is_icon != is_icon {
                append_text_run(&mut job, &text[run_start..index], &font_id, color, previous_is_icon);
                run_start = index;
                run_is_icon = Some(is_icon);
            }
        } else {
            run_is_icon = Some(is_icon);
        }
    }

    if let Some(is_icon) = run_is_icon {
        append_text_run(&mut job, &text[run_start..], &font_id, color, is_icon);
    }
    job
}

pub fn icon_rich(icon: &str, size: f32, color: Color32) -> RichText {
    RichText::new(icon)
        .font(FontId::new(size, egui::FontFamily::Name("icons".into())))
        .color(color)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158_f32;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { ((x as f32) + ((y as f32) - (x as f32)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

pub fn card_frame(palette: &ThemePalette, border_override: Option<Color32>) -> egui::Frame {
    let border_col = border_override.unwrap_or(palette.border);
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(16)
    };

    egui::Frame::NONE
        .fill(palette.bg_card)
        .stroke(Stroke::new(
            if palette.is_minecraft { 2.0_f32 } else { 1.0_f32 },
            border_col,
        ))
        .corner_radius(rounding)
        .shadow(card_shadow(palette))
        .inner_margin(Margin::same(20))
}

pub fn animated_card<R>(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    id_salt: impl std::hash::Hash,
    clickable: bool,
    border_override: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> (egui::Response, R) {
    let id = ui.make_persistent_id(id_salt);
    let prev_hover = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let hover_t = if palette.is_minecraft {
        0.0
    } else {
        ui.ctx().animate_bool_with_time(id, prev_hover, 0.16)
    };

    let base_border = border_override.unwrap_or(palette.border);
    let hover_border = border_override.unwrap_or(palette.border_active);
    let fill = lerp_color(palette.bg_card, palette.bg_card_hover, hover_t);
    let border_col = lerp_color(base_border, hover_border, hover_t);
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(16)
    };

    let inner = egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(
            if palette.is_minecraft { 2.0_f32 } else { 1.0_f32 },
            border_col,
        ))
        .corner_radius(rounding)
        .shadow(card_shadow(palette))
        .inner_margin(Margin::same(20))
        .show(ui, add_contents);

    paint_glass_top_highlight(ui, inner.response.rect, palette);

    let hovered = inner.response.hovered() || ui.rect_contains_pointer(inner.response.rect);
    ui.ctx().data_mut(|d| d.insert_temp(id, hovered));

    let resp = if clickable {
        inner
            .response
            .interact(egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        inner.response
    };

    (resp, inner.inner)
}

pub fn search_box(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    query: &mut String,
    hint: &str,
    width: f32,
) {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(11)
    };
    egui::Frame::NONE
        .fill(palette.bg_input)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .corner_radius(rounding)
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.set_min_width(width);
            ui.horizontal(|ui| {
                ui.label(
                    icon_rich(ic::MAGNIFYING_GLASS, 14.5, palette.text_muted),
                );
                let te_w = (width - if query.is_empty() { 34.0 } else { 58.0 }).max(80.0);
                ui.add_sized(
                    [te_w, 24.0],
                    egui::TextEdit::singleline(query)
                        .frame(false)
                        .hint_text(hint),
                );
                if !query.is_empty()
                    && icon_action_button(ui, palette, ic::X, palette.text_muted, "Effacer")
                        .clicked()
                {
                    query.clear();
                }
            });
        });
}

pub fn priority_pill(ui: &mut egui::Ui, palette: &ThemePalette, priority: Priority) {
    let (bg, fg) = match priority {
        Priority::High => (palette.urgent_soft, palette.urgent),
        Priority::Medium => (
            Color32::from_rgba_unmultiplied(251, 191, 36, 38),
            palette.warning,
        ),
        Priority::Low => (palette.success_soft, palette.success),
    };
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(8)
    };
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(rounding)
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.2, fg);
                ui.label(
                    RichText::new(priority.label_fr())
                        .font(FontId::new(11.5, font_bold()))
                        .color(fg),
                );
            });
        });
}

pub fn animated_progress_bar(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    id_salt: impl std::hash::Hash,
    fraction: f32,
    fill_color: Color32,
) {
    let id = ui.make_persistent_id(id_salt);
    let anim_frac = if palette.is_minecraft {
        fraction.clamp(0.0, 1.0)
    } else {
        ui.ctx()
            .animate_value_with_time(id, fraction.clamp(0.0, 1.0), 0.35)
    };
    progress_bar(ui, palette, anim_frac, fill_color);
}

pub fn sub_card_frame(palette: &ThemePalette, border_override: Option<Color32>) -> egui::Frame {
    let border_col = border_override.unwrap_or(palette.border);
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(12)
    };

    egui::Frame::NONE
        .fill(palette.bg_input)
        .stroke(Stroke::new(1.0_f32, border_col))
        .corner_radius(rounding)
        .inner_margin(Margin::symmetric(14, 11))
}

pub fn paint_minecraft_bevel(ui: &egui::Ui, rect: Rect, palette: &ThemePalette) {
    if !palette.is_minecraft {
        return;
    }
    let painter = ui.painter();
    let light = Color32::from_rgba_unmultiplied(255, 255, 255, 60);
    let dark = Color32::from_rgba_unmultiplied(0, 0, 0, 150);
    painter.line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.0_f32, light));
    painter.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(2.0_f32, light));
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0_f32, dark));
    painter.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(2.0_f32, dark));
}

pub fn paint_glass_top_highlight(ui: &egui::Ui, rect: Rect, palette: &ThemePalette) {
    if palette.is_minecraft {
        paint_minecraft_bevel(ui, rect, palette);
        return;
    }
    let inset = 14.0_f32;
    if rect.width() > inset * 2.0 {
        ui.painter().line_segment(
            [
                Pos2::new(rect.left() + inset, rect.top() + 1.0),
                Pos2::new(rect.right() - inset, rect.top() + 1.0),
            ],
            Stroke::new(1.0_f32, palette.glass_highlight),
        );
    }
}

pub fn heading_rich(text: &str, size: f32, palette: &ThemePalette) -> egui::text::LayoutJob {
    let col = if palette.is_minecraft {
        Color32::from_rgb(255, 255, 85)
    } else {
        palette.text
    };
    text_with_icons(text, FontId::new(size, font_extrabold()), col)
}

pub fn title_rich(text: &str, size: f32, palette: &ThemePalette) -> egui::text::LayoutJob {
    text_with_icons(text, FontId::new(size, font_bold()), palette.text)
}

pub fn semibold_rich(text: &str, size: f32, color: Color32) -> egui::text::LayoutJob {
    text_with_icons(text, FontId::new(size, font_semibold()), color)
}

pub fn primary_button(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
) -> egui::Response {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(11)
    };
    let btn = egui::Button::new(text_with_icons(
        label,
        FontId::new(13.0, font_semibold()),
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
    .corner_radius(rounding)
    .min_size(Vec2::new(0.0, 36.0));
    let resp = ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand);
    if palette.is_minecraft {
        paint_minecraft_bevel(ui, resp.rect, palette);
    }
    resp
}

pub fn secondary_button(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
) -> egui::Response {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(11)
    };
    let btn = egui::Button::new(text_with_icons(
        label,
        FontId::new(13.0, font_semibold()),
        palette.text,
    ))
    .fill(palette.bg_input)
    .stroke(if palette.is_minecraft {
        Stroke::new(2.0_f32, Color32::BLACK)
    } else {
        Stroke::NONE
    })
    .corner_radius(rounding)
    .min_size(Vec2::new(0.0, 36.0));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn icon_action_button(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    icon: &str,
    color: Color32,
    tooltip: &str,
) -> egui::Response {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(8)
    };
    let btn = egui::Button::new(icon_rich(icon, 16.0, color))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(rounding)
        .min_size(Vec2::splat(32.0));
    ui.add(btn)
        .on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn chip_button(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
    accent_override: Option<Color32>,
) -> egui::Response {
    let active_col = accent_override.unwrap_or(palette.primary);
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(20)
    };
    let (fill, text_col, border_col) = if active {
        (active_col, Color32::WHITE, active_col)
    } else {
        (palette.bg_card, palette.text_dim, Color32::TRANSPARENT)
    };
    ui.add(
        egui::Button::new(
            text_with_icons(label, FontId::new(12.5, font_semibold()), text_col),
        )
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border_col))
        .corner_radius(rounding)
        .min_size(Vec2::new(0.0, 34.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn chip_with_count(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
    count: usize,
    active: bool,
    urgent_hint: bool,
) -> egui::Response {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(20)
    };
    let active_col = if urgent_hint {
        palette.urgent
    } else {
        palette.primary
    };
    let (fill, text_col, border_col) = if active {
        (active_col, Color32::WHITE, active_col)
    } else {
        (palette.bg_card, palette.text, Color32::TRANSPARENT)
    };

    let resp = egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border_col))
        .corner_radius(rounding)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    RichText::new(label)
                        .font(FontId::new(12.5, font_semibold()))
                        .color(text_col),
                );
                let pill_bg = if active {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 52)
                } else {
                    palette.bg_input
                };
                let pill_fg = if urgent_hint && count > 0 && !active {
                    palette.urgent
                } else if active {
                    Color32::WHITE
                } else {
                    palette.text_dim
                };
                egui::Frame::NONE
                    .fill(pill_bg)
                    .corner_radius(if palette.is_minecraft {
                        CornerRadius::ZERO
                    } else {
                        CornerRadius::same(10)
                    })
                    .inner_margin(Margin::symmetric(6, 1))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(count.to_string())
                                .font(FontId::new(11.0, font_bold()))
                                .color(pill_fg),
                        );
                    });
            });
        })
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    resp
}

pub fn badge_pill(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    text: &str,
    bg: Color32,
    fg: Color32,
) {
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(8)
    };
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(rounding)
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(text_with_icons(text, FontId::new(11.5, font_bold()), fg));
        });
}

/// Modern animated pill toggle switch (or pixel switch in Minecraft mode).
pub fn toggle_switch(ui: &mut egui::Ui, palette: &ThemePalette, on: &mut bool) -> bool {
    let desired_size = Vec2::new(46.0, 25.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

    let how_on = if palette.is_minecraft {
        if *on {
            1.0
        } else {
            0.0
        }
    } else {
        ui.ctx().animate_bool_responsive(response.id, *on)
    };

    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(13)
    };

    let bg = lerp_color(palette.bg_input, palette.primary, how_on);
    let hover_t = if palette.is_minecraft {
        0.0
    } else {
        ui.ctx()
            .animate_bool_with_time(response.id.with("sw_hov"), response.hovered(), 0.14)
    };
    let rest_border = lerp_color(palette.border, palette.primary_hover, how_on);
    let border_col = lerp_color(rest_border, palette.primary, hover_t);

    let painter = ui.painter();
    painter.rect(
        rect,
        rounding,
        bg,
        Stroke::new(1.5_f32, border_col),
        egui::StrokeKind::Inside,
    );

    let knob_r = 9.0_f32;
    let x_min = rect.left() + 12.5;
    let x_max = rect.right() - 12.5;
    let knob_x = egui::lerp(x_min..=x_max, how_on);
    let knob_center = Pos2::new(knob_x, rect.center().y);

    if palette.is_minecraft {
        let krect = Rect::from_center_size(knob_center, Vec2::splat(16.0));
        painter.rect_filled(krect, CornerRadius::ZERO, Color32::WHITE);
    } else {
        painter.circle_filled(knob_center, knob_r, Color32::WHITE);
    }

    response.changed()
}

/// Custom sleek checkbox with smooth fill and animated checkmark draw-in.
pub fn styled_checkbox(ui: &mut egui::Ui, palette: &ThemePalette, checked: &mut bool) -> bool {
    let desired_size = Vec2::splat(20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

    let check_t = if palette.is_minecraft {
        if *checked { 1.0 } else { 0.0 }
    } else {
        ui.ctx()
            .animate_bool_with_time(response.id.with("chk"), *checked, 0.16)
    };
    let hover_t = if palette.is_minecraft {
        0.0
    } else {
        ui.ctx()
            .animate_bool_with_time(response.id.with("chk_hov"), response.hovered(), 0.12)
    };

    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(6)
    };
    let fill = lerp_color(palette.bg_input, palette.primary, check_t);
    let stroke_col = lerp_color(palette.border, palette.primary, check_t.max(hover_t));

    let painter = ui.painter();
    painter.rect(
        rect,
        rounding,
        fill,
        Stroke::new(1.5_f32, stroke_col),
        egui::StrokeKind::Inside,
    );

    if check_t > 0.02 {
        let p1 = Pos2::new(rect.left() + 4.5, rect.center().y + 0.5);
        let p2 = Pos2::new(rect.center().x - 1.0, rect.bottom() - 5.0);
        let p3 = Pos2::new(rect.right() - 4.5, rect.top() + 5.5);
        let stroke = Stroke::new(2.2_f32, Color32::WHITE.gamma_multiply(check_t.clamp(0.0, 1.0)));

        let seg1_t = (check_t / 0.45).clamp(0.0, 1.0);
        let mid = Pos2::new(
            egui::lerp(p1.x..=p2.x, seg1_t),
            egui::lerp(p1.y..=p2.y, seg1_t),
        );
        painter.line_segment([p1, mid], stroke);

        if check_t > 0.45 {
            let seg2_t = ((check_t - 0.45) / 0.55).clamp(0.0, 1.0);
            let end = Pos2::new(
                egui::lerp(p2.x..=p3.x, seg2_t),
                egui::lerp(p2.y..=p3.y, seg2_t),
            );
            painter.line_segment([p2, end], stroke);
        }
    }

    response.changed()
}

pub fn progress_bar(ui: &mut egui::Ui, palette: &ThemePalette, fraction: f32, fill_color: Color32) {
    let frac = fraction.clamp(0.0, 1.0);
    let desired = Vec2::new(ui.available_width(), 10.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let rounding = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(5)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        rounding,
        palette.bg_input,
        Stroke::new(1.0_f32, palette.border),
        egui::StrokeKind::Inside,
    );
    if frac > 0.0 {
        let w = (rect.width() * frac).max(8.0);
        let filled = Rect::from_min_size(rect.min, Vec2::new(w.min(rect.width()), rect.height()));
        painter.rect_filled(filled, rounding, fill_color);
        if !palette.is_minecraft {
            let shine = Rect::from_min_size(
                filled.min + Vec2::new(2.0, 1.5),
                Vec2::new((filled.width() - 4.0).max(0.0), 2.5),
            );
            painter.rect_filled(
                shine,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(255, 255, 255, 65),
            );
        }
    }
}

pub struct PieSlice {
    pub label: String,
    pub value: f32,
    pub color: Color32,
}

pub fn draw_pie_chart(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    slices: &[PieSlice],
    doughnut: bool,
    center_kpi: Option<(&str, &str)>,
    height: f32,
) {
    let total: f32 = slices.iter().map(|s| s.value.max(0.0)).sum();
    if total <= 0.0 || slices.is_empty() {
        ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("Aucune donnée à afficher")
                        .color(palette.text_muted)
                        .size(13.0),
                );
            });
        });
        return;
    }

    let chart_size = Vec2::new(ui.available_width(), height - 52.0);
    let (rect, response) = ui.allocate_exact_size(chart_size, egui::Sense::hover());
    let center = rect.center();
    let base_outer_r = (rect.width().min(rect.height()) * 0.43).max(24.0);
    let inner_r = if doughnut { base_outer_r * 0.57 } else { 0.0 };

    let painter = ui.painter();
    let mut start_angle = -PI / 2.0;
    let pointer_pos = response.hover_pos();
    let mut hovered_slice: Option<(&PieSlice, f32)> = None;

    for (slice_idx, slice) in slices.iter().enumerate() {
        if slice.value <= 0.0 {
            continue;
        }
        let sweep = (slice.value / total) * TAU;
        let end_angle = start_angle + sweep;

        let is_hovered = if let Some(pos) = pointer_pos {
            let d = pos - center;
            let dist = d.length();
            if dist >= inner_r && dist <= base_outer_r + 8.0 {
                let mut angle = d.y.atan2(d.x);
                while angle < -PI / 2.0 {
                    angle += TAU;
                }
                while angle > -PI / 2.0 + TAU {
                    angle -= TAU;
                }
                angle >= start_angle && angle <= end_angle
            } else {
                false
            }
        } else {
            false
        };

        if is_hovered {
            hovered_slice = Some((slice, (slice.value / total) * 100.0));
        }

        let hover_t = if palette.is_minecraft {
            if is_hovered { 1.0 } else { 0.0 }
        } else {
            ui.ctx().animate_bool_with_time(
                response.id.with(("pie_slice", slice_idx)),
                is_hovered,
                0.15,
            )
        };
        let outer_r = base_outer_r + hover_t * 6.0;

        let steps = ((sweep / TAU) * 56.0).ceil().max(6.0) as usize;
        if doughnut {
            let mut points = Vec::with_capacity((steps + 1) * 2);
            for i in 0..=steps {
                let a = start_angle + (sweep * i as f32 / steps as f32);
                points.push(center + Vec2::new(a.cos(), a.sin()) * outer_r);
            }
            for i in (0..=steps).rev() {
                let a = start_angle + (sweep * i as f32 / steps as f32);
                points.push(center + Vec2::new(a.cos(), a.sin()) * inner_r);
            }
            painter.add(egui::Shape::convex_polygon(
                points,
                slice.color,
                Stroke::new(2.0_f32, palette.bg_main),
            ));
        } else {
            let mut points = Vec::with_capacity(steps + 2);
            points.push(center);
            for i in 0..=steps {
                let a = start_angle + (sweep * i as f32 / steps as f32);
                points.push(center + Vec2::new(a.cos(), a.sin()) * outer_r);
            }
            painter.add(egui::Shape::convex_polygon(
                points,
                slice.color,
                Stroke::new(2.0_f32, palette.bg_main),
            ));
        }

        start_angle = end_angle;
    }

    if doughnut {
        if let Some((big, sub)) = center_kpi {
            painter.text(
                center - Vec2::new(0.0, 6.0),
                egui::Align2::CENTER_CENTER,
                big,
                FontId::new(22.0, font_extrabold()),
                palette.text,
            );
            painter.text(
                center + Vec2::new(0.0, 14.0),
                egui::Align2::CENTER_CENTER,
                sub,
                FontId::proportional(11.0),
                palette.text_muted,
            );
        }
    }

    if let Some((slice, pct)) = hovered_slice {
        response.on_hover_ui(|ui| {
            ui.label(
                RichText::new(format!("{}: {} ({:.1}%)", slice.label, slice.value, pct))
                    .font(FontId::new(13.0, font_bold())),
            );
        });
    }

    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 6.0);
        for slice in slices {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.5, slice.color);
                ui.label(
                    RichText::new(format!("{} ({})", slice.label, slice.value))
                        .size(12.0)
                        .color(palette.text_dim),
                );
            });
        }
    });
}

pub struct LinePoint {
    pub label: String,
    pub value: f32,
}

pub fn draw_grades_line_chart(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    points: &[LinePoint],
    target_avg: Option<f32>,
    height: f32,
) {
    if points.is_empty() {
        ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("Ajoute des notes pour afficher la courbe d'évolution")
                        .color(palette.text_muted)
                        .size(13.0),
                );
            });
        });
        return;
    }

    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), egui::Sense::hover());
    let painter = ui.painter();

    let pad_left = 36.0;
    let pad_right = 20.0;
    let pad_top = 14.0;
    let pad_bottom = 28.0;
    let plot_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad_left, rect.top() + pad_top),
        Pos2::new(rect.right() - pad_right, rect.bottom() - pad_bottom),
    );

    if plot_rect.width() <= 10.0 || plot_rect.height() <= 10.0 {
        return;
    }

    let grid_col = if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 18)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 22)
    };
    for step in (0..=20).step_by(4) {
        let t = step as f32 / 20.0;
        let y = plot_rect.bottom() - t * plot_rect.height();
        painter.line_segment(
            [Pos2::new(plot_rect.left(), y), Pos2::new(plot_rect.right(), y)],
            Stroke::new(1.0_f32, grid_col),
        );
        painter.text(
            Pos2::new(plot_rect.left() - 8.0, y),
            egui::Align2::RIGHT_CENTER,
            format!("{step}"),
            FontId::proportional(11.0),
            palette.text_muted,
        );
    }

    // Target Average dashed reference line
    if let Some(target) = target_avg {
        let clamped = target.clamp(0.0, 20.0);
        let ty = plot_rect.bottom() - (clamped / 20.0) * plot_rect.height();
        let dash_col = Color32::from_rgba_unmultiplied(
            palette.accent.r(),
            palette.accent.g(),
            palette.accent.b(),
            150,
        );
        let mut x = plot_rect.left();
        while x < plot_rect.right() {
            let x2 = (x + 8.0).min(plot_rect.right());
            painter.line_segment([Pos2::new(x, ty), Pos2::new(x2, ty)], Stroke::new(1.5_f32, dash_col));
            x += 14.0;
        }
        painter.text(
            Pos2::new(plot_rect.right(), ty - 8.0),
            egui::Align2::RIGHT_CENTER,
            format!("Objectif {target:.1}"),
            FontId::new(10.5, font_semibold()),
            palette.accent,
        );
    }

    let n = points.len();
    let coords: Vec<Pos2> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let x = if n == 1 {
                plot_rect.center().x
            } else {
                plot_rect.left() + (i as f32 / (n - 1) as f32) * plot_rect.width()
            };
            let clamped = p.value.clamp(0.0, 20.0);
            let y = plot_rect.bottom() - (clamped / 20.0) * plot_rect.height();
            Pos2::new(x, y)
        })
        .collect();

    if coords.len() >= 2 {
        let fill_col = Color32::from_rgba_unmultiplied(
            palette.primary.r(),
            palette.primary.g(),
            palette.primary.b(),
            38,
        );
        for w in coords.windows(2) {
            let poly = vec![
                w[0],
                w[1],
                Pos2::new(w[1].x, plot_rect.bottom()),
                Pos2::new(w[0].x, plot_rect.bottom()),
            ];
            painter.add(egui::Shape::convex_polygon(poly, fill_col, Stroke::NONE));
        }

        for w in coords.windows(2) {
            painter.line_segment([w[0], w[1]], Stroke::new(2.8_f32, palette.primary));
        }
    }

    let pointer = response.hover_pos();
    let mut hovered_idx: Option<usize> = None;

    for (i, pos) in coords.iter().enumerate() {
        let is_hovered = pointer.map(|m| m.distance(*pos) <= 14.0).unwrap_or(false);
        if is_hovered {
            hovered_idx = Some(i);
            painter.line_segment(
                [Pos2::new(pos.x, plot_rect.top()), Pos2::new(pos.x, plot_rect.bottom())],
                Stroke::new(1.0_f32, palette.border_active),
            );
        }
        painter.circle_filled(*pos, if is_hovered { 8.0 } else { 5.5 }, palette.accent);
        painter.circle_stroke(
            *pos,
            if is_hovered { 8.0 } else { 5.5 },
            Stroke::new(2.0_f32, Color32::WHITE),
        );

        let max_labels = 8usize;
        let stride = (n / max_labels).max(1);
        if i % stride == 0 || i == n - 1 {
            let short = if points[i].label.chars().count() > 14 {
                let mut s: String = points[i].label.chars().take(12).collect();
                s.push('…');
                s
            } else {
                points[i].label.clone()
            };
            painter.text(
                Pos2::new(pos.x, plot_rect.bottom() + 13.0),
                egui::Align2::CENTER_CENTER,
                short,
                FontId::proportional(10.5),
                palette.text_muted,
            );
        }
    }

    if let Some(idx) = hovered_idx {
        let pt = &points[idx];
        response.on_hover_ui(|ui| {
            ui.label(RichText::new(&pt.label).font(FontId::new(13.0, font_bold())));
            ui.label(
                RichText::new(format!("{:.2} / 20", pt.value))
                    .font(FontId::new(12.5, font_semibold()))
                    .color(palette.primary),
            );
        });
    }
}

pub fn render_toasts(ctx: &egui::Context, palette: &ThemePalette, toasts: &[Toast]) {
    if toasts.is_empty() {
        return;
    }
    let now = std::time::Instant::now();
    egui::Area::new(egui::Id::new("toast_overlay"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0))
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                for t in toasts {
                    let age = now.duration_since(t.created_at).as_secs_f32();
                    let raw_in = (age / 0.22).clamp(0.0, 1.0);
                    let fade_in = ease_out_cubic(raw_in);
                    let fade_out = ease_out_cubic(((3.5 - age) / 0.35).clamp(0.0, 1.0));
                    let alpha = (fade_in * fade_out).clamp(0.0, 1.0);
                    let slide_x = if palette.is_minecraft {
                        0.0
                    } else {
                        (1.0 - ease_out_back(raw_in)) * 30.0
                    };

                    let (accent, icon) = match t.kind {
                        ToastKind::Success => (palette.success, ic::CHECK_CIRCLE),
                        ToastKind::Error => (palette.urgent, ic::WARNING_CIRCLE),
                        ToastKind::Info => (palette.primary, ic::INFO),
                    };

                    ui.horizontal(|ui| {
                        ui.add_space(slide_x);
                        egui::Frame::NONE
                            .fill(palette.bg_card.gamma_multiply(alpha))
                            .stroke(Stroke::new(1.5_f32, accent.gamma_multiply(alpha)))
                            .corner_radius(if palette.is_minecraft {
                                CornerRadius::ZERO
                            } else {
                                CornerRadius::same(12)
                            })
                            .shadow(card_shadow(palette))
                            .inner_margin(Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(icon_rich(
                                        icon,
                                        16.0,
                                        accent.gamma_multiply(alpha),
                                    ));
                                    ui.label(
                                        RichText::new(&t.message)
                                            .font(FontId::new(13.0, font_semibold()))
                                            .color(palette.text.gamma_multiply(alpha)),
                                    );
                                });
                            });
                    });
                    ui.add_space(6.0);
                }
            });
        });
}
