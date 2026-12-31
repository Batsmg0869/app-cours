use crate::storage::{open_path_with_os, resolve_pdf_path};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};

const MAX_CACHED_PAGES: usize = 2;
const MAX_PENDING_PAGES: usize = 2;
const MAX_PAGE_RENDER_SIZE: u32 = 2200;

enum PdfEvent {
    PageCount {
        generation: u64,
        result: Result<usize, String>,
    },
    PageRendered {
        generation: u64,
        key: (usize, u32),
        result: Result<egui::ColorImage, String>,
    },
}

pub struct PdfViewerState {
    pub path: Option<String>,
    pub resolved_path: Option<PathBuf>,
    pub current_page: usize,
    pub total_pages: usize,
    pub scale: f32,
    pub error: Option<String>,
    pub page_count_warning: Option<String>,
    cache: HashMap<(usize, u32), egui::TextureHandle>,
    cache_order: VecDeque<(usize, u32)>,
    pending: HashSet<(usize, u32)>,
    last_requested: Option<(usize, u32)>,
    generation: u64,
    event_tx: Sender<PdfEvent>,
    event_rx: Receiver<PdfEvent>,
}

impl Default for PdfViewerState {
    fn default() -> Self {
        let (event_tx, event_rx) = mpsc::channel();
        Self {
            path: None,
            resolved_path: None,
            current_page: 1,
            total_pages: 1,
            scale: 1.0,
            error: None,
            page_count_warning: None,
            cache: HashMap::new(),
            cache_order: VecDeque::new(),
            pending: HashSet::new(),
            last_requested: None,
            generation: 0,
            event_tx,
            event_rx,
        }
    }
}

impl PdfViewerState {
    pub fn open(&mut self, pdf_path: &str, ctx: &egui::Context) {
        self.generation = self.generation.wrapping_add(1);
        self.cache.clear();
        self.cache_order.clear();
        self.pending.clear();
        self.last_requested = None;
        self.path = Some(pdf_path.to_string());
        self.current_page = 1;
        self.total_pages = 0;
        self.scale = 1.0;
        self.error = None;
        self.page_count_warning = None;

        let Some(resolved) = resolve_pdf_path(pdf_path) else {
            self.resolved_path = None;
            self.total_pages = 1;
            self.error = Some("Fichier PDF introuvable sur le disque.".to_string());
            return;
        };

        self.resolved_path = Some(resolved.clone());
        let generation = self.generation;
        let tx = self.event_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = query_page_count(&resolved)
                .ok_or_else(|| "Impossible de lire le nombre de pages du PDF.".to_string());
            let _ = tx.send(PdfEvent::PageCount { generation, result });
            ctx.request_repaint();
        });
    }

    pub fn close(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.cache.clear();
        self.cache_order.clear();
        self.pending.clear();
        self.last_requested = None;
        self.path = None;
        self.resolved_path = None;
        self.error = None;
        self.page_count_warning = None;
    }

    pub fn set_page(&mut self, page: usize) {
        self.current_page = page.clamp(1, self.total_pages.max(1));
    }

    pub fn get_or_render_page(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.poll_events(ctx);

        let resolved = self.resolved_path.as_ref()?;
        let key = (self.current_page, MAX_PAGE_RENDER_SIZE);
        if self.last_requested != Some(key) {
            self.error = None;
            self.last_requested = Some(key);
        }
        if self.error.is_some() {
            return None;
        }

        if let Some(texture) = self.cache.get(&key).cloned() {
            self.touch_cache_key(key);
            return Some(texture);
        }

        if !self.pending.contains(&key) && self.pending.len() < MAX_PENDING_PAGES {
            self.pending.insert(key);
            let path = resolved.clone();
            let generation = self.generation;
            let tx = self.event_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = render_pdf_page(path.as_path(), key.0, key.1);
                let _ = tx.send(PdfEvent::PageRendered {
                    generation,
                    key,
                    result,
                });
                ctx.request_repaint();
            });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        None
    }

    pub fn open_externally(&self) -> Result<(), String> {
        if let Some(ref p) = self.path {
            open_path_with_os(p)
        } else {
            Err("Aucun document ouvert".to_string())
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                PdfEvent::PageCount { generation, result } if generation == self.generation => {
                    match result {
                        Ok(page_count) => {
                            self.total_pages = page_count;
                            self.current_page = self.current_page.clamp(1, page_count);
                        }
                        Err(error) => {
                            self.total_pages = 1;
                            self.page_count_warning = Some(error);
                        }
                    }
                    ctx.request_repaint();
                }
                PdfEvent::PageRendered {
                    generation,
                    key,
                    result,
                } if generation == self.generation => {
                    self.pending.remove(&key);
                    match result {
                        Ok(image) => {
                            let texture = ctx.load_texture(
                                format!("pdf_g{}_p{}_d{}", generation, key.0, key.1),
                                image,
                                egui::TextureOptions::LINEAR,
                            );
                            self.cache.insert(key, texture);
                            self.touch_cache_key(key);
                            while self.cache_order.len() > MAX_CACHED_PAGES {
                                if let Some(oldest) = self.cache_order.pop_front() {
                                    self.cache.remove(&oldest);
                                }
                            }
                            if self.last_requested == Some(key) {
                                self.error = None;
                            }
                        }
                        Err(error) if self.last_requested == Some(key) => {
                            self.error = Some(error);
                        }
                        Err(_) => {}
                    }
                    ctx.request_repaint();
                }
                _ => {}
            }
        }
    }

    fn touch_cache_key(&mut self, key: (usize, u32)) {
        self.cache_order.retain(|cached| *cached != key);
        self.cache_order.push_back(key);
    }
}

fn query_page_count(path: &Path) -> Option<usize> {
    let output = Command::new("pdfinfo").arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.lines().find_map(|line| {
        line.strip_prefix("Pages:")
            .and_then(|rest| rest.trim().parse::<usize>().ok())
            .filter(|count| *count > 0)
    })
}

fn render_pdf_page(
    path: &Path,
    page: usize,
    max_dimension: u32,
) -> Result<egui::ColorImage, String> {
    static NEXT_TEMP_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = NEXT_TEMP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let output_prefix = std::env::temp_dir().join(format!(
        "homework-planner-pdf-{}-{unique}-{seq}",
        std::process::id()
    ));
    let output_path = output_prefix.with_extension("png");
    let result = (|| {
        let output = Command::new("pdftoppm")
        .arg("-png")
        .arg("-scale-to")
        .arg(max_dimension.to_string())
        .arg("-f")
        .arg(page.to_string())
        .arg("-l")
        .arg(page.to_string())
        .arg("-singlefile")
        .arg(path)
        .arg(&output_prefix)
        .output()
        .map_err(|error| {
            format!(
                "Outil `pdftoppm` introuvable ({error}). Utilisez le bouton d'ouverture externe."
            )
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Impossible de rendre la page PDF ({stderr})"));
        }

        let image = image::open(&output_path)
            .map_err(|error| format!("Décodage de la page PDF impossible : {error}"))?
            .to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        Ok(egui::ColorImage::from_rgba_unmultiplied(
            size,
            image.as_raw(),
        ))
    })();

    let _ = std::fs::remove_file(output_path);
    result
}
