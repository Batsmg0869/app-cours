use eframe::egui::{self, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke};

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct ThemePalette {
    pub key: &'static str,
    pub label: &'static str,
    pub is_dark: bool,
    pub is_minecraft: bool,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_soft: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub urgent: Color32,
    pub urgent_soft: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub bg_main: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_input: Color32,
    pub bg_active_nav: Color32,
    pub border: Color32,
    pub border_active: Color32,
    pub glass_highlight: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_muted: Color32,
    pub glow_tl: Color32,
    pub glow_tr: Color32,
    pub glow_bc: Color32,
}

pub const THEME_OPTIONS: &[(&str, &str, Color32)] = &[
    ("emerald", "Vert", Color32::from_rgb(16, 185, 129)),
    ("indigo", "Bleu", Color32::from_rgb(129, 140, 248)),
    ("ruby", "Rouge", Color32::from_rgb(244, 63, 94)),
    ("amethyst", "Violet", Color32::from_rgb(192, 132, 252)),
    ("amber", "Orange", Color32::from_rgb(245, 158, 11)),
    ("sky", "Bleu ciel", Color32::from_rgb(14, 165, 233)),
    ("apple", "Clair", Color32::from_rgb(0, 113, 227)),
    ("minecraft", "Minecraft", Color32::from_rgb(91, 135, 49)),
];

pub fn palette_for(theme: &str) -> ThemePalette {
    match theme {
        "indigo" => ThemePalette {
            key: "indigo",
            label: "Bleu",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(129, 140, 248),
            primary_hover: Color32::from_rgb(99, 102, 241),
            primary_soft: Color32::from_rgba_unmultiplied(129, 140, 248, 38),
            accent: Color32::from_rgb(167, 139, 250),
            accent_soft: Color32::from_rgba_unmultiplied(167, 139, 250, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(6, 8, 19),
            bg_sidebar: Color32::from_rgb(12, 17, 34),
            bg_card: Color32::from_rgba_unmultiplied(24, 34, 58, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(38, 50, 82, 242),
            bg_input: Color32::from_rgba_unmultiplied(10, 14, 28, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(129, 140, 248, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(129, 140, 248, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(168, 180, 200),
            text_muted: Color32::from_rgb(110, 124, 148),
            glow_tl: Color32::from_rgba_unmultiplied(99, 102, 241, 46),
            glow_tr: Color32::from_rgba_unmultiplied(167, 139, 250, 36),
            glow_bc: Color32::from_rgba_unmultiplied(49, 46, 129, 52),
        },
        "ruby" => ThemePalette {
            key: "ruby",
            label: "Rouge",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(244, 63, 94),
            primary_hover: Color32::from_rgb(225, 29, 72),
            primary_soft: Color32::from_rgba_unmultiplied(244, 63, 94, 38),
            accent: Color32::from_rgb(251, 113, 133),
            accent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(18, 4, 9),
            bg_sidebar: Color32::from_rgb(27, 9, 16),
            bg_card: Color32::from_rgba_unmultiplied(43, 17, 27, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(62, 26, 40, 242),
            bg_input: Color32::from_rgba_unmultiplied(22, 8, 14, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(244, 63, 94, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(244, 63, 94, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(212, 186, 194),
            text_muted: Color32::from_rgb(154, 122, 134),
            glow_tl: Color32::from_rgba_unmultiplied(244, 63, 94, 46),
            glow_tr: Color32::from_rgba_unmultiplied(251, 113, 133, 34),
            glow_bc: Color32::from_rgba_unmultiplied(136, 19, 55, 55),
        },
        "amethyst" => ThemePalette {
            key: "amethyst",
            label: "Violet",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(192, 132, 252),
            primary_hover: Color32::from_rgb(168, 85, 247),
            primary_soft: Color32::from_rgba_unmultiplied(192, 132, 252, 38),
            accent: Color32::from_rgb(232, 121, 249),
            accent_soft: Color32::from_rgba_unmultiplied(232, 121, 249, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(14, 5, 23),
            bg_sidebar: Color32::from_rgb(22, 10, 35),
            bg_card: Color32::from_rgba_unmultiplied(36, 19, 54, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(52, 30, 78, 242),
            bg_input: Color32::from_rgba_unmultiplied(18, 9, 29, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(192, 132, 252, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(192, 132, 252, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(196, 182, 218),
            text_muted: Color32::from_rgb(140, 122, 168),
            glow_tl: Color32::from_rgba_unmultiplied(192, 132, 252, 46),
            glow_tr: Color32::from_rgba_unmultiplied(168, 85, 247, 36),
            glow_bc: Color32::from_rgba_unmultiplied(88, 28, 135, 55),
        },
        "amber" => ThemePalette {
            key: "amber",
            label: "Orange",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(245, 158, 11),
            primary_hover: Color32::from_rgb(217, 119, 6),
            primary_soft: Color32::from_rgba_unmultiplied(245, 158, 11, 38),
            accent: Color32::from_rgb(251, 191, 36),
            accent_soft: Color32::from_rgba_unmultiplied(251, 191, 36, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(20, 11, 2),
            bg_sidebar: Color32::from_rgb(30, 18, 7),
            bg_card: Color32::from_rgba_unmultiplied(46, 30, 15, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(66, 44, 22, 242),
            bg_input: Color32::from_rgba_unmultiplied(24, 15, 6, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(245, 158, 11, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(245, 158, 11, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(220, 202, 180),
            text_muted: Color32::from_rgb(160, 138, 114),
            glow_tl: Color32::from_rgba_unmultiplied(245, 158, 11, 42),
            glow_tr: Color32::from_rgba_unmultiplied(251, 191, 36, 32),
            glow_bc: Color32::from_rgba_unmultiplied(120, 53, 15, 55),
        },
        "sky" => ThemePalette {
            key: "sky",
            label: "Bleu ciel",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(14, 165, 233),
            primary_hover: Color32::from_rgb(2, 132, 199),
            primary_soft: Color32::from_rgba_unmultiplied(14, 165, 233, 38),
            accent: Color32::from_rgb(56, 189, 248),
            accent_soft: Color32::from_rgba_unmultiplied(56, 189, 248, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(3, 16, 24),
            bg_sidebar: Color32::from_rgb(8, 24, 37),
            bg_card: Color32::from_rgba_unmultiplied(16, 39, 59, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(25, 56, 82, 242),
            bg_input: Color32::from_rgba_unmultiplied(7, 20, 31, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(14, 165, 233, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(14, 165, 233, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(174, 198, 218),
            text_muted: Color32::from_rgb(112, 142, 166),
            glow_tl: Color32::from_rgba_unmultiplied(14, 165, 233, 46),
            glow_tr: Color32::from_rgba_unmultiplied(56, 189, 248, 34),
            glow_bc: Color32::from_rgba_unmultiplied(12, 74, 110, 55),
        },
        "apple" => ThemePalette {
            key: "apple",
            label: "Clair",
            is_dark: false,
            is_minecraft: false,
            primary: Color32::from_rgb(0, 113, 227),
            primary_hover: Color32::from_rgb(0, 119, 237),
            primary_soft: Color32::from_rgba_unmultiplied(0, 113, 227, 28),
            accent: Color32::from_rgb(255, 149, 0),
            accent_soft: Color32::from_rgba_unmultiplied(255, 149, 0, 28),
            urgent: Color32::from_rgb(255, 59, 48),
            urgent_soft: Color32::from_rgba_unmultiplied(255, 59, 48, 28),
            success: Color32::from_rgb(52, 199, 89),
            success_soft: Color32::from_rgba_unmultiplied(52, 199, 89, 28),
            warning: Color32::from_rgb(245, 158, 11),
            bg_main: Color32::from_rgb(239, 242, 248),
            bg_sidebar: Color32::from_rgba_unmultiplied(248, 249, 253, 235),
            bg_card: Color32::from_rgba_unmultiplied(255, 255, 255, 238),
            bg_card_hover: Color32::from_rgba_unmultiplied(248, 250, 255, 250),
            bg_input: Color32::from_rgba_unmultiplied(235, 239, 247, 235),
            bg_active_nav: Color32::from_rgba_unmultiplied(0, 113, 227, 28),
            border: Color32::from_rgba_unmultiplied(15, 23, 42, 24),
            border_active: Color32::from_rgba_unmultiplied(0, 113, 227, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 200),
            text: Color32::from_rgb(24, 24, 27),
            text_dim: Color32::from_rgb(66, 66, 72),
            text_muted: Color32::from_rgb(115, 115, 125),
            glow_tl: Color32::from_rgba_unmultiplied(162, 89, 255, 58),
            glow_tr: Color32::from_rgba_unmultiplied(255, 89, 143, 55),
            glow_bc: Color32::from_rgba_unmultiplied(0, 180, 255, 48),
        },
        "minecraft" => ThemePalette {
            key: "minecraft",
            label: "Minecraft",
            is_dark: true,
            is_minecraft: true,
            primary: Color32::from_rgb(85, 170, 0),
            primary_hover: Color32::from_rgb(68, 136, 0),
            primary_soft: Color32::from_rgba_unmultiplied(85, 170, 0, 56),
            accent: Color32::from_rgb(255, 170, 0),
            accent_soft: Color32::from_rgba_unmultiplied(255, 170, 0, 56),
            urgent: Color32::from_rgb(255, 85, 85),
            urgent_soft: Color32::from_rgba_unmultiplied(255, 85, 85, 52),
            success: Color32::from_rgb(85, 255, 85),
            success_soft: Color32::from_rgba_unmultiplied(85, 255, 85, 42),
            warning: Color32::from_rgb(255, 170, 0),
            bg_main: Color32::from_rgb(26, 26, 26),
            bg_sidebar: Color32::from_rgb(38, 38, 38),
            bg_card: Color32::from_rgb(56, 56, 56),
            bg_card_hover: Color32::from_rgb(70, 70, 70),
            bg_input: Color32::from_rgb(30, 30, 30),
            bg_active_nav: Color32::from_rgba_unmultiplied(85, 170, 0, 62),
            border: Color32::from_rgb(16, 16, 16),
            border_active: Color32::from_rgb(85, 170, 0),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 60),
            text: Color32::WHITE,
            text_dim: Color32::from_rgb(212, 212, 212),
            text_muted: Color32::from_rgb(144, 144, 144),
            glow_tl: Color32::from_rgba_unmultiplied(85, 170, 0, 22),
            glow_tr: Color32::from_rgba_unmultiplied(255, 170, 0, 14),
            glow_bc: Color32::from_rgba_unmultiplied(0, 0, 0, 60),
        },
        _ => ThemePalette {
            key: "emerald",
            label: "Vert",
            is_dark: true,
            is_minecraft: false,
            primary: Color32::from_rgb(16, 185, 129),
            primary_hover: Color32::from_rgb(5, 150, 105),
            primary_soft: Color32::from_rgba_unmultiplied(16, 185, 129, 38),
            accent: Color32::from_rgb(52, 211, 153),
            accent_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            urgent: Color32::from_rgb(251, 113, 133),
            urgent_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 38),
            success: Color32::from_rgb(52, 211, 153),
            success_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 38),
            warning: Color32::from_rgb(251, 191, 36),
            bg_main: Color32::from_rgb(4, 18, 14),
            bg_sidebar: Color32::from_rgb(8, 27, 21),
            bg_card: Color32::from_rgba_unmultiplied(16, 44, 35, 228),
            bg_card_hover: Color32::from_rgba_unmultiplied(25, 62, 50, 242),
            bg_input: Color32::from_rgba_unmultiplied(7, 22, 17, 220),
            bg_active_nav: Color32::from_rgba_unmultiplied(16, 185, 129, 42),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_active: Color32::from_rgba_unmultiplied(16, 185, 129, 110),
            glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            text: Color32::from_rgb(248, 250, 252),
            text_dim: Color32::from_rgb(174, 206, 194),
            text_muted: Color32::from_rgb(108, 148, 134),
            glow_tl: Color32::from_rgba_unmultiplied(16, 185, 129, 46),
            glow_tr: Color32::from_rgba_unmultiplied(52, 211, 153, 32),
            glow_bc: Color32::from_rgba_unmultiplied(6, 78, 59, 60),
        },
    }
}

pub fn font_semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn font_bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn font_extrabold() -> FontFamily {
    FontFamily::Name("extrabold".into())
}

pub fn install_fonts(ctx: &egui::Context, use_minecraft_font: bool) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "Inter-Regular".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter/Inter-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "Inter-SemiBold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter/Inter-SemiBold.ttf")).into(),
    );
    fonts.font_data.insert(
        "Inter-Bold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter/Inter-Bold.ttf")).into(),
    );
    fonts.font_data.insert(
        "Inter-ExtraBold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter/Inter-ExtraBold.ttf")).into(),
    );
    fonts.font_data.insert(
        "Monocraft".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Monocraft.ttf")).into(),
    );
    fonts.font_data.insert(
        "Phosphor-Bold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Phosphor-Bold.ttf")).into(),
    );

    let phosphor_names = vec!["Phosphor-Bold".to_owned()];
    fonts.families.insert(
        FontFamily::Name("icons".into()),
        phosphor_names.clone(),
    );

    let register_family = |fonts: &mut FontDefinitions, family: FontFamily, primary_font: &str| {
        let mut chain = vec![primary_font.to_owned()];
        if primary_font != "Inter-Regular" && !use_minecraft_font {
            chain.push("Inter-Regular".to_owned());
        }
        chain.extend(phosphor_names.clone());
        fonts.families.insert(family, chain);
    };

    if use_minecraft_font {
        register_family(&mut fonts, FontFamily::Proportional, "Monocraft");
        register_family(&mut fonts, FontFamily::Monospace, "Monocraft");
        register_family(&mut fonts, font_semibold(), "Monocraft");
        register_family(&mut fonts, font_bold(), "Monocraft");
        register_family(&mut fonts, font_extrabold(), "Monocraft");
    } else {
        register_family(&mut fonts, FontFamily::Proportional, "Inter-Regular");
        register_family(&mut fonts, FontFamily::Monospace, "Inter-Regular");
        register_family(&mut fonts, font_semibold(), "Inter-SemiBold");
        register_family(&mut fonts, font_bold(), "Inter-Bold");
        register_family(&mut fonts, font_extrabold(), "Inter-ExtraBold");
    }

    ctx.set_fonts(fonts);
}

pub fn apply_egui_style(ctx: &egui::Context, palette: &ThemePalette) {
    let mut visuals = if palette.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    let radius = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(10)
    };

    visuals.window_fill = palette.bg_main;
    visuals.panel_fill = palette.bg_main;
    visuals.extreme_bg_color = palette.bg_input;
    visuals.faint_bg_color = palette.bg_card;
    visuals.code_bg_color = palette.bg_input;
    visuals.override_text_color = Some(palette.text);
    visuals.window_corner_radius = if palette.is_minecraft {
        CornerRadius::ZERO
    } else {
        CornerRadius::same(16)
    };
    visuals.window_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.window_shadow = card_shadow(palette);
    visuals.popup_shadow = card_shadow(palette);

    visuals.selection.bg_fill = palette.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.noninteractive.bg_fill = palette.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = palette.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.text);
    visuals.widgets.noninteractive.corner_radius = radius;

    visuals.widgets.inactive.bg_fill = palette.bg_input;
    visuals.widgets.inactive.weak_bg_fill = palette.bg_card;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, palette.text);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = palette.bg_card_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.bg_card_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, palette.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, palette.text);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = palette.primary_soft;
    visuals.widgets.active.weak_bg_fill = palette.primary_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, palette.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, palette.text);
    visuals.widgets.active.corner_radius = radius;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.slider_width = 220.0;
    style.visuals.clip_rect_margin = 4.0;
    ctx.set_style(style);
}

pub fn card_shadow(palette: &ThemePalette) -> Shadow {
    if palette.is_minecraft {
        Shadow {
            offset: [3, 3],
            blur: 0,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 190),
        }
    } else if palette.is_dark {
        Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 70),
        }
    } else {
        Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(15, 23, 42, 22),
        }
    }
}

/// Generates a silky smooth ambient radial-gradient texture for the main workspace background.
pub fn build_ambient_bg_texture(ctx: &egui::Context, palette: &ThemePalette) -> egui::TextureHandle {
    let size = 192usize;
    let mut pixels = Vec::with_capacity(size * size * 4);

    let blend = |base: [f32; 3], overlay: Color32, falloff: f32| -> [f32; 3] {
        let a = (overlay.a() as f32 / 255.0) * falloff.clamp(0.0, 1.0);
        [
            base[0] * (1.0 - a) + overlay.r() as f32 * a,
            base[1] * (1.0 - a) + overlay.g() as f32 * a,
            base[2] * (1.0 - a) + overlay.b() as f32 * a,
        ]
    };

    for y in 0..size {
        let ny = y as f32 / (size - 1) as f32;
        for x in 0..size {
            let nx = x as f32 / (size - 1) as f32;

            if palette.is_minecraft {
                // Subtle stone/dirt pixel block checker pattern
                let bx = (x / 12) % 2;
                let by = (y / 12) % 2;
                let delta: f32 = if (bx ^ by) == 0 { 0.0 } else { 4.0 };
                let r = (palette.bg_main.r() as f32 + delta).min(255.0) as u8;
                let g = (palette.bg_main.g() as f32 + delta).min(255.0) as u8;
                let b = (palette.bg_main.b() as f32 + delta).min(255.0) as u8;
                pixels.extend_from_slice(&[r, g, b, 255]);
                continue;
            }

            let mut rgb = [
                palette.bg_main.r() as f32,
                palette.bg_main.g() as f32,
                palette.bg_main.b() as f32,
            ];

            // Top-left radial glow
            let d_tl = ((nx - 0.05).powi(2) + (ny - 0.05).powi(2)).sqrt();
            let f_tl = (1.0 - d_tl / 0.65).max(0.0).powi(2);
            rgb = blend(rgb, palette.glow_tl, f_tl);

            // Top-right radial glow
            let d_tr = ((nx - 0.95).powi(2) + (ny - 0.08).powi(2)).sqrt();
            let f_tr = (1.0 - d_tr / 0.60).max(0.0).powi(2);
            rgb = blend(rgb, palette.glow_tr, f_tr);

            // Bottom-center radial glow
            let d_bc = ((nx - 0.5).powi(2) + (ny - 0.98).powi(2)).sqrt();
            let f_bc = (1.0 - d_bc / 0.72).max(0.0).powi(2);
            rgb = blend(rgb, palette.glow_bc, f_bc);

            pixels.extend_from_slice(&[
                rgb[0].round().clamp(0.0, 255.0) as u8,
                rgb[1].round().clamp(0.0, 255.0) as u8,
                rgb[2].round().clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }

    let img = ColorImage::from_rgba_unmultiplied([size, size], &pixels);
    ctx.load_texture(
        format!("ambient_bg_{}", palette.key),
        img,
        if palette.is_minecraft {
            egui::TextureOptions::NEAREST
        } else {
            egui::TextureOptions::LINEAR
        },
    )
}

pub fn subject_accent_color(subject: &str, palette: &ThemePalette) -> Color32 {
    match subject {
        "Mathématiques" => Color32::from_rgb(129, 140, 248),
        "Physique-Chimie" => Color32::from_rgb(56, 189, 248),
        "Histoire" => Color32::from_rgb(251, 191, 36),
        "Géographie" => Color32::from_rgb(52, 211, 153),
        "Français" => Color32::from_rgb(244, 63, 94),
        "Anglais" => Color32::from_rgb(192, 132, 252),
        "Espagnol" => Color32::from_rgb(249, 115, 22),
        "SVT" => Color32::from_rgb(16, 185, 129),
        _ => palette.primary,
    }
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}
