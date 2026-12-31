use crate::audio;
use crate::date_utils::today_str;
use crate::models::{
    AppData, AppSettings, Course, CourseSubject, DownloadProgress, Id, Priority, ReleaseInfo, Task,
    TimetableSlot, Toast, ToastKind,
};
use crate::pdf_viewer::PdfViewerState;
use crate::storage;
use crate::theme::{self, ThemePalette};
use crate::ui;
use crate::updater::{self, UpdaterEvent};
use crate::widgets;
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Home,
    Tasks,
    Courses,
    Dashboard,
    Grades,
    Schedule,
    History,
    Settings,
}

impl ActiveTab {
    pub fn label(self) -> &'static str {
        match self {
            ActiveTab::Home => "Accueil",
            ActiveTab::Tasks => "Mes Devoirs",
            ActiveTab::Courses => "Cours & Fiches",
            ActiveTab::Dashboard => "Tableau de bord",
            ActiveTab::Grades => "Carnet de notes",
            ActiveTab::Schedule => "Planning",
            ActiveTab::History => "Archives",
            ActiveTab::Settings => "Paramètres",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    Task,
    Course,
    Subject,
    Grade,
    Slot,
    Simulator,
    PdfViewer,
    Changelog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFilterStatus {
    All,
    Today,
    Week,
    Overdue,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskSortBy {
    DateAsc,
    DateDesc,
    Priority,
    Subject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskViewMode {
    Grid,
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    Idle,
    Downloading,
    Cancelling,
    Downloaded,
    InstallLaunched,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateChannel {
    Beta,
    Release,
}

pub struct TaskFormState {
    pub editing_id: Option<Id>,
    pub title: String,
    pub subject: String,
    pub due_date: String,
    pub priority: Priority,
    pub description: String,
    pub attachment: Option<String>,
}

pub struct CourseFormState {
    pub subject: String,
    pub title: String,
    pub description: String,
    pub date: String,
    pub pdf_path: Option<String>,
}

pub struct GradeFormState {
    pub subject: String,
    pub value: f64,
    pub max: f64,
    pub weight: f64,
    pub title: String,
    pub trimester: String,
    pub date: String,
}

pub struct SlotFormState {
    pub editing_id: Option<Id>,
    pub subject: String,
    pub day: String,
    pub start_time: String,
    pub end_time: String,
    pub room: String,
    pub color: String,
    pub week: String,
}

pub struct HomeworkApp {
    pub data: AppData,
    pub shared_data: Arc<Mutex<AppData>>,
    pub active_tab: ActiveTab,
    pub active_modal: Option<ActiveModal>,

    // Filters & View state
    pub tasks_search: String,
    pub tasks_filter: TaskFilterStatus,
    pub tasks_subject_filter: String,
    pub tasks_sort: TaskSortBy,
    pub tasks_view_mode: TaskViewMode,

    pub courses_search: String,
    pub courses_subject_filter: String,

    pub grades_trimester: String,
    pub grades_target_avg: f64,

    pub schedule_week: String,
    pub history_search: String,

    // Settings & Updater state
    pub username_input: String,
    pub all_releases: Vec<ReleaseInfo>,
    pub loading_releases: bool,
    pub checking_updates: bool,
    pub updater_msg: Option<String>,
    pub latest_release: Option<ReleaseInfo>,
    pub is_latest_newer: bool,
    pub update_notice: Option<ReleaseInfo>,
    pub update_channel: UpdateChannel,
    pub selected_release_idx: Option<usize>,
    pub download_state: DownloadState,
    pub download_progress: DownloadProgress,
    pub downloaded_file: Option<PathBuf>,
    pub download_release: Option<ReleaseInfo>,
    pub download_id: u64,
    pub download_cancel: Arc<std::sync::atomic::AtomicBool>,
    pub download_target_version: String,
    pub install_error_msg: Option<String>,
    pub updater_tx: Sender<UpdaterEvent>,
    pub updater_rx: Receiver<UpdaterEvent>,

    // Forms
    pub task_form: TaskFormState,
    pub task_title_focus_pending: bool,
    pub task_calendar_open: bool,
    pub task_calendar_month: chrono::NaiveDate,
    pub course_form: CourseFormState,
    pub subject_name_input: String,
    pub grade_form: GradeFormState,
    pub slot_form: SlotFormState,
    pub sim_grade: f64,
    pub sim_coef: f64,
    pub pdf_viewer: PdfViewerState,

    // Feedback & lifecycle
    pub toasts: Vec<Toast>,
    pub next_toast_id: u64,
    pub saved_recently_until: Option<Instant>,
    pub dirty_save_at: Option<Instant>,
    pub current_font_minecraft: bool,
    pub current_theme_key: String,
    pub ambient_bg: Option<(String, egui::TextureHandle)>,
    pub tab_changed_at: Instant,
    pub modal_opened_at: Option<Instant>,
    pub prev_modal: Option<ActiveModal>,
    pub tray_show_requested: Arc<std::sync::atomic::AtomicBool>,
    pub tray_quit_requested: Arc<std::sync::atomic::AtomicBool>,
}

impl HomeworkApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        shared_data: Arc<Mutex<AppData>>,
        tray_show_requested: Arc<std::sync::atomic::AtomicBool>,
        tray_quit_requested: Arc<std::sync::atomic::AtomicBool>,
    ) -> Self {
        let data = shared_data
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|_| storage::load_data());

        let is_mc_theme = data.settings.theme == "minecraft";
        let use_mc_font = is_mc_theme || data.settings.font_family == "minecraft";
        theme::install_fonts(&cc.egui_ctx, use_mc_font);
        let palette = theme::palette_for(&data.settings.theme);
        theme::apply_egui_style(&cc.egui_ctx, &palette);

        let (updater_tx, updater_rx) = mpsc::channel();
        updater::spawn_fetch_releases(updater_tx.clone());

        let default_subj = data
            .courses_list
            .first()
            .map(|s| s.subject.clone())
            .unwrap_or_else(|| "Mathématiques".to_string());

        let grades_trimester = data
            .settings
            .selected_trimester
            .clone()
            .unwrap_or_else(|| "ALL".to_string());
        let grades_target_avg = data.settings.target_average.unwrap_or(15.0);
        let username_input = data.display_user_name().to_string();
        let current_theme_key = data.settings.theme.clone();

        Self {
            data,
            shared_data,
            active_tab: ActiveTab::Home,
            active_modal: None,
            tasks_search: String::new(),
            tasks_filter: TaskFilterStatus::All,
            tasks_subject_filter: "all".to_string(),
            tasks_sort: TaskSortBy::DateAsc,
            tasks_view_mode: TaskViewMode::Grid,
            courses_search: String::new(),
            courses_subject_filter: "all".to_string(),
            grades_trimester,
            grades_target_avg,
            schedule_week: "A".to_string(),
            history_search: String::new(),
            username_input,
            all_releases: Vec::new(),
            loading_releases: true,
            checking_updates: false,
            updater_msg: None,
            latest_release: None,
            is_latest_newer: false,
            update_notice: None,
            update_channel: UpdateChannel::Release,
            selected_release_idx: None,
            download_state: DownloadState::Idle,
            download_progress: DownloadProgress::default(),
            downloaded_file: None,
            download_release: None,
            download_id: 0,
            download_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            download_target_version: String::new(),
            install_error_msg: None,
            updater_tx,
            updater_rx,
            task_form: TaskFormState {
                editing_id: None,
                title: String::new(),
                subject: default_subj.clone(),
                due_date: today_str(),
                priority: Priority::Medium,
                description: String::new(),
                attachment: None,
            },
            task_title_focus_pending: false,
            task_calendar_open: false,
            task_calendar_month: chrono::Local::now().date_naive(),
            course_form: CourseFormState {
                subject: default_subj.clone(),
                title: String::new(),
                description: String::new(),
                date: today_str(),
                pdf_path: None,
            },
            subject_name_input: String::new(),
            grade_form: GradeFormState {
                subject: default_subj.clone(),
                value: 15.0,
                max: 20.0,
                weight: 1.0,
                title: String::new(),
                trimester: "T1".to_string(),
                date: today_str(),
            },
            slot_form: SlotFormState {
                editing_id: None,
                subject: default_subj,
                day: "Lundi".to_string(),
                start_time: "08:00".to_string(),
                end_time: "09:00".to_string(),
                room: String::new(),
                color: "#6366f1".to_string(),
                week: "AB".to_string(),
            },
            sim_grade: 16.0,
            sim_coef: 1.0,
            pdf_viewer: PdfViewerState::default(),
            toasts: Vec::new(),
            next_toast_id: 1,
            saved_recently_until: None,
            dirty_save_at: None,
            current_font_minecraft: use_mc_font,
            current_theme_key,
            ambient_bg: None,
            tab_changed_at: Instant::now(),
            modal_opened_at: None,
            prev_modal: None,
            tray_show_requested,
            tray_quit_requested,
        }
    }

    pub fn palette(&self) -> ThemePalette {
        theme::palette_for(&self.data.settings.theme)
    }

    pub fn show_toast(&mut self, message: impl Into<String>, kind: ToastKind) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(Toast {
            id,
            message: message.into(),
            kind,
            created_at: Instant::now(),
        });
    }

    pub fn schedule_save(&mut self) {
        if let Ok(mut guard) = self.shared_data.lock() {
            *guard = self.data.clone();
        }
        self.dirty_save_at = Some(Instant::now() + Duration::from_millis(200));
    }

    pub fn save_now(&mut self) -> bool {
        self.dirty_save_at = None;
        if let Ok(mut guard) = self.shared_data.lock() {
            *guard = self.data.clone();
        }
        match storage::save_data(&self.data) {
            Ok(()) => true,
            Err(e) => {
                self.show_toast(format!("Erreur de sauvegarde : {e}"), ToastKind::Error);
                false
            }
        }
    }

    pub fn set_tab(&mut self, tab: ActiveTab) {
        if self.active_tab != tab {
            self.active_tab = tab;
            self.tab_changed_at = Instant::now();
        }
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Track modal open timestamp automatically for smooth entrance animation
        if self.active_modal != self.prev_modal {
            self.prev_modal = self.active_modal;
            self.modal_opened_at = self.active_modal.map(|_| Instant::now());
        }

        let modal_open = self.active_modal.is_some();
        let text_input_focused = ctx.wants_keyboard_input();

        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) && modal_open {
                if self.active_modal == Some(ActiveModal::PdfViewer) {
                    self.pdf_viewer.close();
                }
                self.active_modal = None;
            }

            if !modal_open && !text_input_focused {
                if i.modifiers.ctrl && i.key_pressed(egui::Key::N) {
                    self.open_new_task_modal();
                }
                if i.modifiers.ctrl && i.key_pressed(egui::Key::S) && self.save_now() {
                    self.saved_recently_until = Some(Instant::now() + Duration::from_secs(2));
                    self.show_toast(
                        "Toutes les modifications sont enregistrées !",
                        ToastKind::Success,
                    );
                }
                if i.modifiers.ctrl {
                    let target = if i.key_pressed(egui::Key::Num1) {
                        Some(ActiveTab::Home)
                    } else if i.key_pressed(egui::Key::Num2) {
                        Some(ActiveTab::Tasks)
                    } else if i.key_pressed(egui::Key::Num3) {
                        Some(ActiveTab::Courses)
                    } else if i.key_pressed(egui::Key::Num4) {
                        Some(ActiveTab::Dashboard)
                    } else if i.key_pressed(egui::Key::Num5) {
                        Some(ActiveTab::Grades)
                    } else if i.key_pressed(egui::Key::Num6) {
                        Some(ActiveTab::Schedule)
                    } else if i.key_pressed(egui::Key::Num7) {
                        Some(ActiveTab::History)
                    } else if i.key_pressed(egui::Key::Num8) {
                        Some(ActiveTab::Settings)
                    } else {
                        None
                    };
                    if let Some(t) = target {
                        self.set_tab(t);
                    }
                }
            }
            if self.active_modal == Some(ActiveModal::PdfViewer) {
                if i.key_pressed(egui::Key::ArrowLeft) {
                    self.pdf_viewer
                        .set_page(self.pdf_viewer.current_page.saturating_sub(1));
                }
                if i.key_pressed(egui::Key::ArrowRight) {
                    self.pdf_viewer
                        .set_page(self.pdf_viewer.current_page.saturating_add(1));
                }
            }
        });
    }

    pub fn sync_theme_and_font(&mut self, ctx: &egui::Context) {
        let want_mc_font = self.data.settings.theme == "minecraft"
            || self.data.settings.font_family == "minecraft";
        if want_mc_font != self.current_font_minecraft {
            theme::install_fonts(ctx, want_mc_font);
            self.current_font_minecraft = want_mc_font;
        }
        if self.data.settings.theme != self.current_theme_key {
            let palette = self.palette();
            theme::apply_egui_style(ctx, &palette);
            self.current_theme_key = self.data.settings.theme.clone();
        }
    }

    pub fn open_new_task_modal(&mut self) {
        if self.active_modal == Some(ActiveModal::PdfViewer) {
            self.pdf_viewer.close();
        }
        let default_subj = self
            .data
            .courses_list
            .first()
            .map(|s| s.subject.clone())
            .unwrap_or_else(|| "Mathématiques".to_string());
        self.task_form = TaskFormState {
            editing_id: None,
            title: String::new(),
            subject: default_subj,
            due_date: crate::date_utils::task_date_after(0),
            priority: Priority::Medium,
            description: String::new(),
            attachment: None,
        };
        self.task_title_focus_pending = true;
        self.task_calendar_open = false;
        self.task_calendar_month = chrono::Local::now().date_naive();
        self.active_modal = Some(ActiveModal::Task);
    }

    pub fn open_edit_task_modal(&mut self, task: &Task) {
        self.task_form = TaskFormState {
            editing_id: Some(task.id.clone()),
            title: task.title.clone(),
            subject: task.subject.clone(),
            due_date: crate::date_utils::format_task_date_input(&task.due_date),
            priority: task.priority,
            description: task.description.clone().unwrap_or_default(),
            attachment: task.attachment.clone(),
        };
        self.task_title_focus_pending = true;
        self.task_calendar_open = false;
        self.task_calendar_month = chrono::Local::now().date_naive();
        self.active_modal = Some(ActiveModal::Task);
    }

    pub fn open_new_course_modal(&mut self) {
        let default_subj = self
            .data
            .courses_list
            .first()
            .map(|s| s.subject.clone())
            .unwrap_or_default();
        self.course_form = CourseFormState {
            subject: default_subj,
            title: String::new(),
            description: String::new(),
            date: today_str(),
            pdf_path: None,
        };
        self.active_modal = Some(ActiveModal::Course);
    }

    pub fn open_new_grade_modal(&mut self) {
        let default_subj = self
            .data
            .courses_list
            .first()
            .map(|s| s.subject.clone())
            .unwrap_or_else(|| "Mathématiques".to_string());
        self.grade_form = GradeFormState {
            subject: default_subj,
            value: 15.0,
            max: 20.0,
            weight: 1.0,
            title: String::new(),
            trimester: if self.grades_trimester == "ALL" {
                "T1".to_string()
            } else {
                self.grades_trimester.clone()
            },
            date: today_str(),
        };
        self.active_modal = Some(ActiveModal::Grade);
    }

    pub fn open_new_slot_modal(&mut self, default_day: &str, default_hour: &str) {
        let default_subj = self
            .data
            .courses_list
            .first()
            .map(|s| s.subject.clone())
            .unwrap_or_default();
        let next_hour = next_time_slot(default_hour);
        self.slot_form = SlotFormState {
            editing_id: None,
            subject: default_subj,
            day: default_day.to_string(),
            start_time: default_hour.to_string(),
            end_time: next_hour,
            room: String::new(),
            color: "#6366f1".to_string(),
            week: "AB".to_string(),
        };
        self.active_modal = Some(ActiveModal::Slot);
    }

    pub fn open_edit_slot_modal(&mut self, slot: &TimetableSlot) {
        self.slot_form = SlotFormState {
            editing_id: Some(slot.id.clone()),
            subject: slot.subject.clone(),
            day: slot.day.clone(),
            start_time: slot.start_time.clone(),
            end_time: slot.end_time.clone(),
            room: slot.room.clone().unwrap_or_default(),
            color: slot.color.clone().unwrap_or_else(|| "#6366f1".to_string()),
            week: slot.week.clone().unwrap_or_else(|| "AB".to_string()),
        };
        self.active_modal = Some(ActiveModal::Slot);
    }

    pub fn toggle_task(&mut self, id: &Id) {
        let mut played = false;
        if let Some(t) = self.data.tasks.iter_mut().find(|t| &t.id == id) {
            if !t.completed {
                audio::play_xp_sound();
                played = true;
            }
            t.completed = !t.completed;
        }
        let _ = played;
        self.schedule_save();
    }

    pub fn delete_task(&mut self, id: &Id) {
        self.data.tasks.retain(|t| &t.id != id);
        self.schedule_save();
        self.show_toast("Devoir supprimé", ToastKind::Info);
    }

    pub fn add_subject(&mut self, name: &str) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        let exists = self
            .data
            .courses_list
            .iter()
            .any(|s| s.subject.eq_ignore_ascii_case(clean));
        if exists {
            self.show_toast(
                format!("La matière \"{clean}\" existe déjà"),
                ToastKind::Info,
            );
            return;
        }
        self.data.courses_list.push(CourseSubject {
            id: Id::from_timestamp(),
            subject: clean.to_string(),
            courses: Vec::new(),
        });
        self.schedule_save();
        self.show_toast(format!("Matière \"{clean}\" créée"), ToastKind::Success);
    }

    pub fn add_course(&mut self, subject_name: &str, course: Course) {
        if let Some(subj) = self
            .data
            .courses_list
            .iter_mut()
            .find(|s| s.subject.eq_ignore_ascii_case(subject_name))
        {
            subj.courses.insert(0, course);
        } else {
            self.data.courses_list.push(CourseSubject {
                id: Id::from_timestamp_offset(1),
                subject: subject_name.to_string(),
                courses: vec![course],
            });
        }
        self.schedule_save();
        self.show_toast("Fiche de cours ajoutée !", ToastKind::Success);
    }

    pub fn delete_course(&mut self, subject_name: &str, course_id: &Id) {
        if let Some(subj) = self
            .data
            .courses_list
            .iter_mut()
            .find(|s| s.subject.eq_ignore_ascii_case(subject_name))
        {
            subj.courses.retain(|c| &c.id != course_id);
        }
        self.schedule_save();
        self.show_toast("Fiche de cours supprimée", ToastKind::Info);
    }

    pub fn delete_grade(&mut self, id: &Id) {
        self.data.grades.retain(|g| &g.id != id);
        self.schedule_save();
        self.show_toast("Note supprimée", ToastKind::Info);
    }

    pub fn update_settings(&mut self, update_fn: impl FnOnce(&mut AppSettings)) {
        update_fn(&mut self.data.settings);
        if !self.data.settings.user_name.trim().is_empty() {
            self.data.user_name = Some(self.data.settings.user_name.clone());
        }
        self.schedule_save();
        self.show_toast("Paramètres sauvegardés", ToastKind::Success);
    }

    pub fn open_pdf_viewer(&mut self, pdf_path: &str, ctx: &egui::Context) {
        self.pdf_viewer.open(pdf_path, ctx);
        self.active_modal = Some(ActiveModal::PdfViewer);
    }

    pub fn available_subjects(&self) -> Vec<String> {
        let mut set = std::collections::BTreeSet::new();
        for s in &self.data.courses_list {
            if !s.subject.trim().is_empty() {
                set.insert(s.subject.clone());
            }
        }
        for t in &self.data.tasks {
            if !t.subject.trim().is_empty() {
                set.insert(t.subject.clone());
            }
        }
        set.into_iter().collect()
    }

    fn poll_background_events(&mut self) {
        // Expire old toasts after 3.5 seconds
        let now = Instant::now();
        self.toasts
            .retain(|t| now.duration_since(t.created_at) < Duration::from_millis(3500));

        // Debounced auto-save
        if let Some(target_time) = self.dirty_save_at {
            if now >= target_time {
                self.save_now();
            }
        }

        // Updater channel events
        while let Ok(ev) = self.updater_rx.try_recv() {
            match ev {
                UpdaterEvent::ReleasesLoaded(res) => {
                    self.loading_releases = false;
                    let was_checking = self.checking_updates;
                    self.checking_updates = false;
                    match res {
                        Ok(mut releases) => {
                            updater::sort_releases_newest_first(&mut releases);
                            if let Some(top) = updater::latest_stable_release(&releases).cloned() {
                                let newer = updater::compare_semver(
                                    &top.tag_name,
                                    crate::models::APP_VERSION,
                                ) > 0;
                                if was_checking {
                                    if newer {
                                        self.updater_msg = Some(format!(
                                            "Une nouvelle version ({}) est disponible !",
                                            top.tag_name
                                        ));
                                    } else {
                                        self.updater_msg = Some(format!(
                                            "Tu utilises déjà la version la plus récente (v{}).",
                                            crate::models::APP_VERSION
                                        ));
                                    }
                                }
                                if !was_checking || self.update_notice.is_some() {
                                    self.update_notice = newer.then(|| top.clone());
                                }
                                self.is_latest_newer = newer;
                                self.latest_release = Some(top);
                            } else if was_checking {
                                self.updater_msg =
                                    Some("Aucune version publiée trouvée sur GitHub.".to_string());
                            }
                            self.selected_release_idx = None;
                            self.all_releases = releases;
                        }
                        Err(err) => {
                            if was_checking {
                                self.updater_msg = Some(format!("Erreur : {err}"));
                            }
                        }
                    }
                }
                UpdaterEvent::DownloadProgress {
                    download_id,
                    progress,
                } if download_id == self.download_id
                    && self.download_state == DownloadState::Downloading =>
                {
                    self.download_progress = progress;
                }
                UpdaterEvent::DownloadFinished {
                    download_id,
                    result,
                } if download_id == self.download_id => match result {
                    Ok(path) => {
                        self.downloaded_file = Some(path);
                        self.download_progress.percent = 100;
                        self.download_state = DownloadState::Downloaded;
                        self.show_toast(
                            format!(
                                "Téléchargement de {} terminé !",
                                self.download_target_version
                            ),
                            ToastKind::Success,
                        );
                    }
                    Err(err) => {
                        self.download_state = DownloadState::Error;
                        self.install_error_msg = Some(err);
                        self.show_toast("Échec du téléchargement", ToastKind::Error);
                    }
                },
                UpdaterEvent::DownloadCancelled { download_id }
                    if download_id == self.download_id =>
                {
                    self.download_state = DownloadState::Idle;
                    self.download_progress = DownloadProgress::default();
                    self.downloaded_file = None;
                    self.show_toast("Téléchargement annulé", ToastKind::Info);
                }
                UpdaterEvent::DownloadProgress { .. }
                | UpdaterEvent::DownloadFinished { .. }
                | UpdaterEvent::DownloadCancelled { .. } => {}
            }
        }
    }
}

impl eframe::App for HomeworkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self
            .tray_quit_requested
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            self.save_now();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self
            .tray_show_requested
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        self.poll_background_events();
        self.handle_shortcuts(ctx);
        self.sync_theme_and_font(ctx);

        let palette = self.palette();

        let animating_tab =
            !palette.is_minecraft && self.tab_changed_at.elapsed() < Duration::from_millis(240);
        let animating_modal = !palette.is_minecraft
            && self
                .modal_opened_at
                .map(|t| t.elapsed() < Duration::from_millis(220))
                .unwrap_or(false);
        let animating_toast = !palette.is_minecraft
            && self.toasts.iter().any(|t| {
                let age = t.created_at.elapsed().as_secs_f32();
                age < 0.28 || age > 3.10
            });

        // Repaint at full frame rate during any active visual transition or toast slide/fade.
        if animating_tab
            || animating_modal
            || animating_toast
            || matches!(
                self.download_state,
                DownloadState::Downloading | DownloadState::Cancelling
            )
        {
            ctx.request_repaint();
        } else if !self.toasts.is_empty()
            || self.dirty_save_at.is_some()
            || self.loading_releases
            || self.checking_updates
        {
            ctx.request_repaint_after(Duration::from_millis(120));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        // Left Sidebar
        egui::SidePanel::left("sidebar_panel")
            .exact_width(250.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::ZERO),
            )
            .show(ctx, |ui| {
                ui::sidebar::render(self, ui, &palette);
            });

        // Topbar
        egui::TopBottomPanel::top("topbar_panel")
            .exact_height(64.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_card)
                    .stroke(egui::Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::symmetric(24, 10)),
            )
            .show(ctx, |ui| {
                ui::topbar::render(self, ui, &palette);
            });

        // Main Scrollable Content with ambient radial gradient background
        let bg_tex = match &self.ambient_bg {
            Some((k, tex)) if k == palette.key => tex.clone(),
            _ => {
                let tex = theme::build_ambient_bg_texture(ctx, &palette);
                self.ambient_bg = Some((palette.key.to_string(), tex.clone()));
                tex
            }
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_main)
                    .inner_margin(egui::Margin::symmetric(28, 22)),
            )
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect().expand2(egui::vec2(28.0, 22.0));
                ui.painter().image(
                    bg_tex.id(),
                    panel_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_w = ui.available_width();
                        let max_w = 1180.0_f32;
                        if avail_w > max_w {
                            let side = (avail_w - max_w) * 0.5;
                            ui.horizontal(|ui| {
                                ui.add_space(side);
                                ui.allocate_ui(egui::vec2(max_w, ui.available_height()), |ui| {
                                    ui.vertical(|ui| {
                                        render_current_tab(self, ui, &palette);
                                    });
                                });
                            });
                        } else {
                            render_current_tab(self, ui, &palette);
                        }
                    });
            });

        // Modals
        ui::modals::render_active_modal(self, ctx, &palette);

        // Toasts
        widgets::render_toasts(ctx, &palette, &self.toasts);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_now();
    }
}

fn render_current_tab(app: &mut HomeworkApp, ui: &mut egui::Ui, palette: &ThemePalette) {
    if !palette.is_minecraft {
        let elapsed = app.tab_changed_at.elapsed().as_secs_f32();
        let t = (elapsed / 0.22).clamp(0.0, 1.0);
        let ease = widgets::ease_out_cubic(t);
        let offset_y = (1.0 - ease) * 14.0;
        if offset_y > 0.15 {
            ui.add_space(offset_y);
        }
        if ease < 0.999 {
            ui.set_opacity(0.25 + 0.75 * ease);
        }
    }
    match app.active_tab {
        ActiveTab::Home => ui::home::render(app, ui, palette),
        ActiveTab::Tasks => ui::tasks::render(app, ui, palette),
        ActiveTab::Courses => ui::courses::render(app, ui, palette),
        ActiveTab::Dashboard => ui::dashboard::render(app, ui, palette),
        ActiveTab::Grades => ui::grades::render(app, ui, palette),
        ActiveTab::Schedule => ui::schedule::render(app, ui, palette),
        ActiveTab::History => ui::history::render(app, ui, palette),
        ActiveTab::Settings => ui::settings::render(app, ui, palette),
    }
}

pub fn next_time_slot(hour: &str) -> String {
    let slots = timetable_all_slots();
    if let Some(idx) = slots.iter().position(|s| s == hour) {
        if let Some(next) = slots.get(idx + 2).or_else(|| slots.get(idx + 1)) {
            return next.clone();
        }
    }
    "09:00".to_string()
}

pub fn timetable_all_slots() -> Vec<String> {
    let mut slots = Vec::new();
    for h in 7..=19 {
        slots.push(format!("{h:02}:00"));
        if h < 19 {
            slots.push(format!("{h:02}:30"));
        }
    }
    slots
}
