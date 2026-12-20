use crate::app::{ActiveModal, DownloadState, HomeworkApp, UpdateChannel};
use crate::date_utils::format_iso_date_short_fr;
use crate::models::{ReleaseInfo, ToastKind, APP_VERSION};
use crate::storage;
use crate::theme::{self, font_bold, font_semibold, ThemePalette, THEME_OPTIONS};
use crate::updater;
use crate::widgets;
use eframe::egui::{self, CornerRadius, FontId, Margin, Rect, RichText, Stroke, Vec2};
use egui_phosphor::regular as ic;

fn format_bytes(bytes: Option<u64>) -> String {
    match bytes {
        Some(b) if b > 0 => format!("{:.1} Mo", b as f64 / (1024.0 * 1024.0)),
        _ => "Taille inconnue".to_string(),
    }
}

pub fn render(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    ui.label(widgets::heading_rich(
        "Paramètres & Préférences",
        22.0,
        palette,
    ));
    ui.label(
        RichText::new("Personnalise ton interface, tes performances et tes sauvegardes")
            .size(12.5)
            .color(palette.text_muted),
    );
    ui.add_space(16.0);

    // ROW 1: PROFILE & THEMES
    ui.columns(2, |cols| {
        let p_resp = widgets::card_frame(palette, None).show(&mut cols[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widgets::title_rich(
                &format!("{} Profil Utilisateur", ic::USER),
                16.0,
                palette,
            ));
            ui.add_space(10.0);
            ui.label(
                RichText::new("Prénom affiché dans l'application")
                    .size(12.5)
                    .color(palette.text_dim),
            );
            ui.add_space(4.0);
            ui.add_sized(
                [ui.available_width(), 36.0],
                egui::TextEdit::singleline(&mut app.username_input).hint_text("Ton prénom..."),
            );
            ui.add_space(12.0);
            if widgets::primary_button(ui, palette, &format!("{} Enregistrer le nom", ic::CHECK))
                .clicked()
            {
                let trimmed = app.username_input.trim().to_string();
                if !trimmed.is_empty() {
                    app.update_settings(|s| {
                        s.user_name = trimmed;
                    });
                }
            }
        });
        widgets::paint_glass_top_highlight(&cols[0], p_resp.response.rect, palette);

        let t_resp = widgets::card_frame(palette, None).show(&mut cols[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widgets::title_rich(
                &format!("{} Thèmes & Ambiance", ic::PALETTE),
                16.0,
                palette,
            ));
            ui.add_space(4.0);
            ui.label(
                RichText::new("Sélectionne l'ambiance lumineuse et chromatique :")
                    .size(12.5)
                    .color(palette.text_dim),
            );
            ui.add_space(10.0);

            for row in THEME_OPTIONS.chunks(2) {
                ui.columns(2, |tcols| {
                    for (idx, &(key, name, color)) in row.iter().enumerate() {
                        let is_selected = app.data.settings.theme == key;
                        let target_pal = theme::palette_for(key);
                        let rounding = if palette.is_minecraft {
                            CornerRadius::ZERO
                        } else {
                            CornerRadius::same(11)
                        };
                        let resp = egui::Frame::NONE
                            .fill(if is_selected {
                                palette.bg_card_hover
                            } else {
                                palette.bg_input
                            })
                            .stroke(Stroke::new(
                                if is_selected { 2.0_f32 } else { 1.0_f32 },
                                if is_selected { color } else { palette.border },
                            ))
                            .corner_radius(rounding)
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(&mut tcols[idx], |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    // Mini visual preview swatch (bg + primary + accent)
                                    let (swatch_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(26.0, 18.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect(
                                        swatch_rect,
                                        CornerRadius::same(5),
                                        target_pal.bg_main,
                                        Stroke::new(1.0_f32, target_pal.border),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().circle_filled(
                                        swatch_rect.left_center() + egui::vec2(8.0, 0.0),
                                        4.5,
                                        color,
                                    );
                                    ui.painter().circle_filled(
                                        swatch_rect.right_center() - egui::vec2(7.0, 0.0),
                                        3.5,
                                        target_pal.accent,
                                    );

                                    ui.label(
                                        RichText::new(name)
                                            .font(FontId::new(
                                                13.0,
                                                if is_selected {
                                                    font_bold()
                                                } else {
                                                    font_semibold()
                                                },
                                            ))
                                            .color(palette.text),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);

                        if resp.clicked() {
                            app.update_settings(|s| {
                                s.theme = key.to_string();
                            });
                        }
                    }
                });
                ui.add_space(6.0);
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(widgets::semibold_rich(
                        "Typographie Rétro Minecraft",
                        13.5,
                        palette.text,
                    ));
                    ui.label(
                        RichText::new("Activer la police pixel art")
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut is_mc = app.data.settings.font_family == "minecraft";
                    if widgets::toggle_switch(ui, palette, &mut is_mc) {
                        app.update_settings(|s| {
                            s.font_family = if is_mc {
                                "minecraft".to_string()
                            } else {
                                "inter".to_string()
                            };
                        });
                    }
                });
            });
        });
        widgets::paint_glass_top_highlight(&cols[1], t_resp.response.rect, palette);
    });

    ui.add_space(16.0);

    // ROW 2: SYSTEM & BACKUP
    ui.columns(2, |cols| {
        let s_resp = widgets::card_frame(palette, None).show(&mut cols[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widgets::title_rich(
                &format!("{} Performances & Système", ic::GAUGE),
                16.0,
                palette,
            ));
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(widgets::semibold_rich(
                        "Priorité CPU Élevée (Windows)",
                        13.5,
                        palette.text,
                    ));
                    ui.label(
                        RichText::new("Donne la priorité au processus pour une réactivité maximale")
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut high_prio = app.data.settings.high_priority;
                    if widgets::toggle_switch(ui, palette, &mut high_prio) {
                        storage::apply_process_priority(high_prio);
                        app.update_settings(|s| {
                            s.high_priority = high_prio;
                        });
                    }
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(widgets::semibold_rich(
                        "Notifications de Rappel Intelligentes",
                        13.5,
                        palette.text,
                    ));
                    ui.label(
                        RichText::new("Alerte uniquement quand des devoirs urgents sont à rendre")
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut notif = app.data.settings.notifications_enabled;
                    if widgets::toggle_switch(ui, palette, &mut notif) {
                        app.update_settings(|s| {
                            s.notifications_enabled = notif;
                        });
                    }
                });
            });
        });
        widgets::paint_glass_top_highlight(&cols[0], s_resp.response.rect, palette);

        let d_resp = widgets::card_frame(palette, None).show(&mut cols[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widgets::title_rich(
                &format!("{} Sauvegarde & Données", ic::DATABASE),
                16.0,
                palette,
            ));
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Exporte ou importe l'intégralité de tes devoirs, cours, notes et réglages dans un fichier JSON sécurisé.",
                )
                .size(12.5)
                .color(palette.text_dim),
            );
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Exporter mes données", ic::EXPORT),
                )
                .clicked()
                {
                    match storage::export_data_dialog(&app.data) {
                        Ok(Some(_)) => app.show_toast(
                            "Données exportées avec succès !",
                            ToastKind::Success,
                        ),
                        Ok(None) => app.show_toast("Exportation annulée", ToastKind::Info),
                        Err(e) => app.show_toast(e, ToastKind::Error),
                    }
                }

                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Importer une sauvegarde", ic::DOWNLOAD_SIMPLE),
                )
                .clicked()
                {
                    match storage::import_data_dialog() {
                        Ok(Some(imported)) => {
                            app.data = imported;
                            app.username_input = app.data.display_user_name().to_string();
                            app.grades_trimester = app
                                .data
                                .settings
                                .selected_trimester
                                .clone()
                                .unwrap_or_else(|| "ALL".to_string());
                            app.grades_target_avg =
                                app.data.settings.target_average.unwrap_or(15.0);
                            if let Ok(mut guard) = app.shared_data.lock() {
                                *guard = app.data.clone();
                            }
                            app.show_toast(
                                "Données importées avec succès !",
                                ToastKind::Success,
                            );
                        }
                        Ok(None) => {}
                        Err(e) => app.show_toast(e, ToastKind::Error),
                    }
                }
            });
        });
        widgets::paint_glass_top_highlight(&cols[1], d_resp.response.rect, palette);
    });

    ui.add_space(16.0);

    // ROW 3: UPDATES & VERSION MANAGER
    let u_resp = widgets::card_frame(palette, None).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.label(widgets::title_rich(
                    &format!("{} Mises à jour & Gestion des Versions", ic::SPARKLE),
                    16.5,
                    palette,
                ));
                ui.label(
                    RichText::new(
                        "Installe la dernière version disponible ou choisis une version spécifique selon tes besoins.",
                    )
                    .size(12.5)
                    .color(palette.text_muted),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::secondary_button(
                    ui,
                    palette,
                    &format!("{} Journal des nouveautés", ic::NEWSPAPER_CLIPPING),
                )
                .clicked()
                {
                    app.active_modal = Some(ActiveModal::Changelog);
                }

                widgets::badge_pill(
                    ui,
                    palette,
                    &format!("Version actuelle : v{APP_VERSION}"),
                    palette.primary_soft,
                    palette.primary,
                );
            });
        });

        ui.add_space(14.0);

        if app.download_state != DownloadState::Idle {
            render_download_panel(app, ui, palette);
            ui.add_space(14.0);
        }

        ui.columns(2, |ucols| {
            widgets::sub_card_frame(palette, None).show(&mut ucols[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(widgets::title_rich(
                    &format!("{} Dernière version officielle", ic::ROCKET),
                    15.0,
                    palette,
                ));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vérifie rapidement si une version plus récente est disponible sur GitHub.",
                    )
                    .size(12.5)
                    .color(palette.text_dim),
                );
                ui.add_space(12.0);

                if app.is_latest_newer {
                    if let Some(latest) = app.latest_release.clone() {
                        egui::Frame::NONE
                            .fill(palette.primary_soft)
                            .stroke(Stroke::new(1.0_f32, palette.primary))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!(
                                        "{} Nouvelle version trouvée : {}",
                                        ic::SPARKLE,
                                        latest.tag_name
                                    ))
                                    .font(FontId::new(13.0, font_bold()))
                                    .color(palette.primary),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Sortie le {}",
                                        format_iso_date_short_fr(&latest.published_at)
                                    ))
                                    .size(11.5)
                                    .color(palette.text_muted),
                                );
                            });
                        ui.add_space(10.0);

                        if widgets::primary_button(
                            ui,
                            palette,
                            &format!(
                                "{} Télécharger la mise à jour {}",
                                ic::DOWNLOAD_SIMPLE,
                                latest.tag_name
                            ),
                        )
                        .clicked()
                        {
                            start_release_download(app, &latest);
                        }
                    }
                } else {
                    let btn_lbl = if app.checking_updates || app.loading_releases {
                        format!("{} Vérification en cours...", ic::ARROWS_CLOCKWISE)
                    } else {
                        format!(
                            "{} Vérifier la version la plus récente",
                            ic::ARROWS_CLOCKWISE
                        )
                    };
                    if widgets::primary_button(ui, palette, &btn_lbl).clicked()
                        && !app.checking_updates
                        && !app.loading_releases
                    {
                        app.checking_updates = true;
                        app.updater_msg =
                            Some("Recherche de la dernière version sur GitHub...".to_string());
                        updater::spawn_fetch_releases(app.updater_tx.clone());
                    }
                }

                if let Some(ref msg) = app.updater_msg {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(msg)
                            .font(FontId::new(12.0, font_semibold()))
                            .color(if app.is_latest_newer {
                                palette.primary
                            } else {
                                palette.text_muted
                            }),
                    );
                }
            });

            widgets::sub_card_frame(palette, None).show(&mut ucols[1], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(widgets::title_rich(
                        &format!("{} Choisir une version", ic::LIST_DASHES),
                        15.0,
                        palette,
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_action_button(
                            ui,
                            palette,
                            ic::ARROWS_CLOCKWISE,
                            palette.text_dim,
                            "Actualiser la liste des versions",
                        )
                        .clicked()
                            && !app.loading_releases
                        {
                            app.loading_releases = true;
                            updater::spawn_fetch_releases(app.updater_tx.clone());
                        }
                    });
                });
                ui.add_space(4.0);
                let (beta_description, release_description) = (
                    "Versions de test de l'application native Rust.",
                    "Versions publiques actuelles de l'application Electron.",
                );
                ui.horizontal_wrapped(|ui| {
                    if widgets::chip_button(
                        ui,
                        palette,
                        "Beta (Rust)",
                        app.update_channel == UpdateChannel::Beta,
                        None,
                    )
                    .clicked()
                    {
                        app.update_channel = UpdateChannel::Beta;
                        app.selected_release_idx = None;
                    }
                    if widgets::chip_button(
                        ui,
                        palette,
                        "Release (Electron)",
                        app.update_channel == UpdateChannel::Release,
                        None,
                    )
                    .clicked()
                    {
                        app.update_channel = UpdateChannel::Release;
                        app.selected_release_idx = None;
                    }
                });
                ui.label(
                    RichText::new(match app.update_channel {
                        UpdateChannel::Beta => beta_description,
                        UpdateChannel::Release => release_description,
                    })
                    .size(12.0)
                    .color(palette.text_muted),
                );
                ui.add_space(8.0);

                let channel_releases: Vec<usize> = app
                    .all_releases
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, release)| {
                        let matches_channel = match app.update_channel {
                            UpdateChannel::Beta => release.is_prerelease,
                            UpdateChannel::Release => !release.is_prerelease,
                        };
                        matches_channel.then_some(idx)
                    })
                    .collect();
                let selected_idx = app
                    .selected_release_idx
                    .filter(|idx| channel_releases.contains(idx));
                let selected_txt = selected_idx
                    .and_then(|idx| app.all_releases.get(idx))
                    .map(|release| {
                        format!(
                            "{} — {}",
                            release.tag_name,
                            format_iso_date_short_fr(&release.published_at)
                        )
                    })
                    .unwrap_or_else(|| {
                        if app.loading_releases {
                            "Chargement des versions depuis GitHub...".to_string()
                        } else if channel_releases.is_empty() {
                            "Aucune version disponible dans cette catégorie".to_string()
                        } else {
                            "-- Choisir une version --".to_string()
                        }
                    });

                if !channel_releases.is_empty() {
                    egui::ComboBox::from_id_salt("specific_release_combo")
                        .width(ui.available_width())
                        .selected_text(selected_txt)
                        .show_ui(ui, |ui| {
                            for idx in &channel_releases {
                                let release = &app.all_releases[*idx];
                                let is_current = !release.is_prerelease
                                    && updater::compare_semver(&release.tag_name, APP_VERSION) == 0;
                                let suffix = if is_current { " [Actuelle]" } else { "" };
                                let name_part =
                                    if !release.name.is_empty() && release.name != release.tag_name
                                    {
                                        format!(" ({})", release.name)
                                    } else {
                                        String::new()
                                    };
                                let label = format!(
                                    "{}{name_part} — {}{suffix}",
                                    release.tag_name,
                                    format_iso_date_short_fr(&release.published_at)
                                );
                                ui.selectable_value(
                                    &mut app.selected_release_idx,
                                    Some(*idx),
                                    label,
                                );
                            }
                        });
                } else if !app.loading_releases {
                    ui.label(
                        RichText::new(match app.update_channel {
                            UpdateChannel::Beta => "Aucune version Beta (Rust) n'est publiée pour le moment.",
                            UpdateChannel::Release => "Aucune version Release (Electron) n'est publiée pour le moment.",
                        })
                        .size(12.0)
                        .color(palette.text_muted),
                    );
                }

                if let Some(rel) = selected_idx
                    .and_then(|idx| app.all_releases.get(idx))
                    .cloned()
                {
                    ui.add_space(8.0);
                    egui::Frame::NONE
                        .fill(palette.bg_card)
                        .stroke(Stroke::new(1.0_f32, palette.border))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                widgets::badge_pill(
                                    ui,
                                    palette,
                                    if rel.is_prerelease {
                                        "Beta · Rust"
                                    } else {
                                        "Release · Electron"
                                    },
                                    if rel.is_prerelease {
                                        palette.warning
                                    } else {
                                        palette.primary_soft
                                    },
                                    if rel.is_prerelease {
                                        palette.text
                                    } else {
                                        palette.primary
                                    },
                                );
                                ui.label(widgets::semibold_rich(&rel.tag_name, 13.5, palette.text));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(format_iso_date_short_fr(
                                                &rel.published_at,
                                            ))
                                            .size(11.5)
                                            .color(palette.text_muted),
                                        );
                                    },
                                );
                            });
                            let preview: String = rel
                                .body
                                .replace(['#', '*', '`', '_'], "")
                                .chars()
                                .take(140)
                                .collect();
                            if !preview.trim().is_empty() {
                                ui.label(
                                    RichText::new(format!("{preview}..."))
                                        .size(11.5)
                                        .color(palette.text_dim),
                                );
                            }
                            let asset_desc = match (&rel.asset_name, rel.asset_size) {
                                (Some(n), sz) => format!("{n} ({})", format_bytes(sz)),
                                _ => "Page GitHub disponible".to_string(),
                            };
                            ui.label(widgets::text_with_icons(
                                &format!("{} {asset_desc}", ic::FILE),
                                FontId::new(11.5, egui::FontFamily::Proportional),
                                palette.text_muted,
                            ));
                        });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if widgets::primary_button(
                            ui,
                            palette,
                            &format!(
                                "{} Télécharger {}",
                                ic::DOWNLOAD_SIMPLE,
                                rel.tag_name
                            ),
                        )
                        .clicked()
                        {
                            start_release_download(app, &rel);
                        }
                        if !rel.html_url.is_empty()
                            && widgets::secondary_button(ui, palette, ic::ARROW_SQUARE_OUT)
                                .on_hover_text("Ouvrir la page de version sur GitHub")
                                .clicked()
                        {
                            if let Err(error) = open::that(&rel.html_url) {
                                app.show_toast(
                                    format!("Impossible d'ouvrir la page GitHub : {error}"),
                                    ToastKind::Error,
                                );
                            }
                        }
                    });
                }
            });
        });
    });
    widgets::paint_glass_top_highlight(ui, u_resp.response.rect, palette);
    let _ = Rect::NOTHING;
}

fn render_download_panel(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    let border_col = match app.download_state {
        DownloadState::Downloaded => palette.success,
        DownloadState::Error => palette.urgent,
        _ => palette.primary,
    };

    widgets::sub_card_frame(palette, Some(border_col)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        match app.download_state {
            DownloadState::Downloading => {
                ui.horizontal(|ui| {
                    ui.label(widgets::semibold_rich(
                        &format!(
                            "{} Téléchargement de {} en cours...",
                            ic::ARROWS_CLOCKWISE,
                            app.download_target_version
                        ),
                        13.5,
                        palette.text,
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{}%", app.download_progress.percent))
                                .font(FontId::new(14.0, font_bold()))
                                .color(palette.primary),
                        );
                    });
                });
                ui.add_space(6.0);
                if app.download_progress.total_bytes == 0 {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Téléchargement en cours");
                    });
                } else {
                    widgets::progress_bar(
                        ui,
                        palette,
                        app.download_progress.percent as f32 / 100.0,
                        palette.primary,
                    );
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} / {}",
                            format_bytes(Some(app.download_progress.received_bytes)),
                            format_bytes((app.download_progress.total_bytes > 0)
                                .then_some(app.download_progress.total_bytes))
                        ))
                        .size(11.5)
                        .color(palette.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::secondary_button(ui, palette, "Annuler").clicked() {
                            cancel_release_download(app);
                        }
                    });
                });
            }
            DownloadState::Cancelling => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(widgets::semibold_rich(
                        "Annulation du téléchargement…",
                        13.5,
                        palette.text,
                    ));
                });
            }
            DownloadState::Downloaded => {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(widgets::semibold_rich(
                            &format!("{} Téléchargement terminé avec succès !", ic::CHECK),
                            14.0,
                            palette.success,
                        ));
                        ui.label(
                            RichText::new(format!(
                                "La version {} est prête à être installée.",
                                app.download_target_version
                            ))
                            .size(12.0)
                            .color(palette.text_dim),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::primary_button(
                            ui,
                            palette,
                            &format!(
                                "{} {}",
                                ic::ROCKET_LAUNCH,
                                downloaded_action_label(app.download_release.as_ref())
                            ),
                        )
                        .clicked()
                        {
                            install_downloaded_update(app);
                        }
                        if widgets::secondary_button(ui, palette, "Supprimer").clicked() {
                            discard_download(app);
                        }
                    });
                });
            }
            DownloadState::InstallLaunched => {
                ui.horizontal(|ui| {
                    ui.label(widgets::semibold_rich(
                        &format!("{} {}", ic::CHECK, launched_update_title(app)),
                        13.5,
                        palette.success,
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::secondary_button(ui, palette, "Fermer").clicked() {
                            app.download_state = DownloadState::Idle;
                            app.update_notice = None;
                        }
                    });
                });
            }
            DownloadState::Error => {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} Échec de la mise à jour : {}",
                            ic::WARNING_CIRCLE,
                            app.install_error_msg.as_deref().unwrap_or("Erreur")
                        ))
                        .color(palette.urgent),
                    );
                    ui.horizontal(|ui| {
                        if app.downloaded_file.is_some() {
                            if widgets::primary_button(
                                ui,
                                palette,
                                &format!("{} Réessayer l'installation", ic::ARROWS_CLOCKWISE),
                            )
                            .clicked()
                            {
                                install_downloaded_update(app);
                            }
                        } else if let Some(release) = app.download_release.clone() {
                            if widgets::primary_button(
                                ui,
                                palette,
                                &format!("{} Réessayer", ic::ARROWS_CLOCKWISE),
                            )
                            .clicked()
                            {
                                start_release_download(app, &release);
                            }
                        }
                        if widgets::secondary_button(ui, palette, "Fermer").clicked() {
                            app.download_state = DownloadState::Idle;
                            app.download_release = None;
                            app.update_notice = None;
                        }
                    });
                });
            }
            DownloadState::Idle => {}
        }
    });
}

pub(super) fn start_release_download(app: &mut HomeworkApp, release: &ReleaseInfo) {
    if matches!(
        app.download_state,
        DownloadState::Downloading
            | DownloadState::Cancelling
            | DownloadState::Downloaded
            | DownloadState::InstallLaunched
    ) {
        app.show_toast(
            "Termine ou annule le téléchargement en cours avant d'en lancer un autre.",
            ToastKind::Info,
        );
        return;
    }

    let Some(ref url) = release.asset_url else {
        if !release.html_url.is_empty() {
            match open::that(&release.html_url) {
                Ok(()) => {
                    app.update_notice = None;
                    app.show_toast(
                        "Aucun exécutable compatible. La page GitHub a été ouverte.",
                        ToastKind::Info,
                    );
                }
                Err(error) => app.show_toast(
                    format!("Impossible d'ouvrir GitHub : {error}"),
                    ToastKind::Error,
                ),
            }
        } else {
            app.show_toast("Lien de téléchargement introuvable", ToastKind::Error);
        }
        return;
    };

    if let Some(previous_file) = app.downloaded_file.as_ref() {
        if previous_file.exists() {
            if let Err(error) = std::fs::remove_file(previous_file) {
                app.show_toast(
                    format!("Impossible de remplacer le téléchargement précédent : {error}"),
                    ToastKind::Error,
                );
                return;
            }
        }
    }

    let file_name = release
        .asset_name
        .clone()
        .unwrap_or_else(|| format!("homework-planner-{}.bin", release.tag_name));

    app.download_state = DownloadState::Downloading;
    app.download_target_version = release.tag_name.clone();
    app.download_progress = crate::models::DownloadProgress {
        percent: 0,
        received_bytes: 0,
        total_bytes: release.asset_size.unwrap_or(0),
        version_name: release.tag_name.clone(),
    };
    app.install_error_msg = None;
    app.downloaded_file = None;
    app.download_release = Some(release.clone());
    app.update_notice = Some(release.clone());
    app.download_id = app.download_id.wrapping_add(1);
    app.download_cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

    updater::spawn_download_asset(
        url.clone(),
        file_name,
        release.tag_name.clone(),
        release.asset_size,
        release.asset_digest.clone(),
        app.download_id,
        std::sync::Arc::clone(&app.download_cancel),
        app.updater_tx.clone(),
    );
}

pub(super) fn cancel_release_download(app: &mut HomeworkApp) {
    if app.download_state == DownloadState::Downloading {
        app.download_state = DownloadState::Cancelling;
        app.download_cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub(super) fn retry_download_or_install(app: &mut HomeworkApp) {
    if app.downloaded_file.is_some() {
        install_downloaded_update(app);
    } else if let Some(release) = app.download_release.clone() {
        start_release_download(app, &release);
    }
}

pub(super) fn install_downloaded_update(app: &mut HomeworkApp) {
    let Some(path) = app.downloaded_file.as_deref() else {
        app.download_state = DownloadState::Error;
        app.install_error_msg = Some("Le fichier téléchargé est introuvable.".to_string());
        return;
    };

    match updater::launch_downloaded_installer(path) {
        Ok(()) => {
            app.download_state = DownloadState::InstallLaunched;
            let message = if downloaded_action_label(app.download_release.as_ref())
                .starts_with("Lancer")
            {
                "La version téléchargée a été lancée."
            } else if downloaded_action_label(app.download_release.as_ref())
                .starts_with("Ouvrir")
            {
                "Le fichier téléchargé a été ouvert."
            } else {
                "L'installateur a été lancé."
            };
            app.show_toast(message, ToastKind::Success);
        }
        Err(error) => {
            app.download_state = DownloadState::Error;
            app.install_error_msg = Some(error);
        }
    }
}

fn discard_download(app: &mut HomeworkApp) {
    if let Some(path) = app.downloaded_file.as_ref() {
        if path.exists() {
            if let Err(error) = std::fs::remove_file(path) {
                app.show_toast(
                    format!("Impossible de supprimer le téléchargement : {error}"),
                    ToastKind::Error,
                );
                return;
            }
        }
    }
    app.downloaded_file = None;
    app.download_release = None;
    app.download_state = DownloadState::Idle;
    app.update_notice = None;
}

pub(super) fn downloaded_action_label(release: Option<&ReleaseInfo>) -> &'static str {
    let Some(release) = release else {
        return "Ouvrir le téléchargement";
    };
    let asset = release
        .asset_name
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if release.is_prerelease && asset.ends_with(".exe") {
        "Lancer la version Beta"
    } else if asset.ends_with(".appimage")
        || (asset.ends_with(".exe") && !asset.ends_with(".setup.exe"))
    {
        "Lancer l'application"
    } else if asset.ends_with(".zip") || asset.ends_with(".tar.gz") {
        "Ouvrir l'archive"
    } else {
        "Installer maintenant"
    }
}

fn launched_update_title(app: &HomeworkApp) -> &'static str {
    let action = downloaded_action_label(app.download_release.as_ref());
    if action.starts_with("Lancer") {
        "Version lancée"
    } else if action.starts_with("Ouvrir") {
        "Fichier ouvert"
    } else {
        "Installateur lancé"
    }
}
