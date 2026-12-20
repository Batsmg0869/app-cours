#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod date_utils;
mod models;
mod notifications;
mod pdf_viewer;
mod storage;
mod theme;
mod ui;
mod updater;
mod widgets;

use app::HomeworkApp;
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const FAVICON_PNG: &[u8] = include_bytes!("../favicon.png");

fn load_app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(FAVICON_PNG)
        .ok()?
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

#[cfg(target_os = "linux")]
struct LinuxTray {
    show_flag: Arc<AtomicBool>,
    quit_flag: Arc<AtomicBool>,
    icon_argb: Vec<u8>,
    icon_w: i32,
    icon_h: i32,
}

#[cfg(target_os = "linux")]
impl ksni::Tray for LinuxTray {
    fn id(&self) -> String {
        "homework-planner".into()
    }

    fn title(&self) -> String {
        "HomeworkPlanner".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![ksni::Icon {
            width: self.icon_w,
            height: self.icon_h,
            data: self.icon_argb.clone(),
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.show_flag.store(true, Ordering::Relaxed);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: "Ouvrir HomeworkPlanner".into(),
                activate: Box::new(|this: &mut Self| {
                    this.show_flag.store(true, Ordering::Relaxed);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quitter définitivement".into(),
                activate: Box::new(|this: &mut Self| {
                    this.quit_flag.store(true, Ordering::Relaxed);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn spawn_system_tray(show_flag: Arc<AtomicBool>, quit_flag: Arc<AtomicBool>) {
    #[cfg(target_os = "linux")]
    {
        std::thread::spawn(move || {
            let Ok(img) = image::load_from_memory(FAVICON_PNG) else {
                return;
            };
            let rgba = img
                .resize(64, 64, image::imageops::FilterType::Lanczos3)
                .to_rgba8();
            let (w, h) = rgba.dimensions();
            // ksni expects ARGB32 network-byte-order (A, R, G, B)
            let mut argb = Vec::with_capacity((w * h * 4) as usize);
            for px in rgba.pixels() {
                argb.push(px[3]);
                argb.push(px[0]);
                argb.push(px[1]);
                argb.push(px[2]);
            }

            let service = ksni::TrayService::new(LinuxTray {
                show_flag,
                quit_flag,
                icon_argb: argb,
                icon_w: w as i32,
                icon_h: h as i32,
            });
            let _handle = service.handle();
            let _ = service.run();
        });
    }

    #[cfg(not(target_os = "linux"))]
    {
        std::thread::spawn(move || {
            let Ok(img) = image::load_from_memory(FAVICON_PNG) else {
                return;
            };
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let Ok(icon) = tray_icon::Icon::from_rgba(rgba.into_raw(), w, h) else {
                return;
            };

            let menu = tray_icon::menu::Menu::new();
            let open_item = tray_icon::menu::MenuItem::new("Ouvrir HomeworkPlanner", true, None);
            let sep = tray_icon::menu::PredefinedMenuItem::separator();
            let quit_item = tray_icon::menu::MenuItem::new("Quitter définitivement", true, None);
            let open_id = open_item.id().clone();
            let quit_id = quit_item.id().clone();

            let _ = menu.append_items(&[&open_item, &sep, &quit_item]);

            let Ok(_tray) = tray_icon::TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("HomeworkPlanner")
                .with_icon(icon)
                .build()
            else {
                return;
            };

            let menu_rx = tray_icon::menu::MenuEvent::receiver();
            let tray_rx = tray_icon::TrayIconEvent::receiver();

            loop {
                while let Ok(ev) = menu_rx.try_recv() {
                    if ev.id == open_id {
                        show_flag.store(true, Ordering::Relaxed);
                    } else if ev.id == quit_id {
                        quit_flag.store(true, Ordering::Relaxed);
                        return;
                    }
                }

                while let Ok(ev) = tray_rx.try_recv() {
                    if matches!(ev, tray_icon::TrayIconEvent::DoubleClick { .. }) {
                        show_flag.store(true, Ordering::Relaxed);
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(80));
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let initial_data = storage::load_data();
    storage::apply_process_priority(initial_data.settings.high_priority);

    let shared_data = Arc::new(Mutex::new(initial_data));
    notifications::start_notification_scheduler(Arc::clone(&shared_data));

    let tray_show_requested = Arc::new(AtomicBool::new(false));
    let tray_quit_requested = Arc::new(AtomicBool::new(false));
    spawn_system_tray(
        Arc::clone(&tray_show_requested),
        Arc::clone(&tray_quit_requested),
    );

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1250.0, 900.0])
        .with_min_inner_size([860.0, 620.0])
        .with_app_id("com.batsmg0869.planner");

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "HomeworkPlanner",
        options,
        Box::new(move |cc| {
            Ok(Box::new(HomeworkApp::new(
                cc,
                Arc::clone(&shared_data),
                Arc::clone(&tray_show_requested),
                Arc::clone(&tray_quit_requested),
            )))
        }),
    )
}
