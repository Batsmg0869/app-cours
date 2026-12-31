use crate::date_utils::parse_date;
use crate::models::{AppData, Task};
use directories::{ProjectDirs, UserDirs};
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_DATA_JSON: &str = include_str!("../data.json");

pub fn get_app_data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "batsmg0869", "homework-planner") {
        let dir = proj.data_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    PathBuf::from(".")
}

pub fn get_data_file_path() -> PathBuf {
    let dir = get_app_data_dir();
    let native_path = dir.join("data.json");

    // Migrate from legacy Electron userData location if native file doesn't exist yet
    if !native_path.exists() {
        if let Some(base) = directories::BaseDirs::new() {
            let legacy_candidates = [
                base.config_dir().join("homework-planner").join("data.json"),
                base.data_dir().join("homework-planner").join("data.json"),
            ];
            for legacy in legacy_candidates {
                if legacy.exists() {
                    if let Ok(content) = fs::read_to_string(&legacy) {
                        if fs::write(&native_path, content).is_ok() {
                            break;
                        }
                    }
                }
            }
        }
    }

    native_path
}

pub fn get_attachments_dir() -> PathBuf {
    let dir = get_app_data_dir().join("attachments");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_data() -> AppData {
    let data_file = get_data_file_path();

    if data_file.exists() {
        match fs::read_to_string(&data_file) {
            Ok(content) => match serde_json::from_str::<AppData>(&content) {
                Ok(mut parsed) => {
                    parsed.normalize();
                    return parsed;
                }
                Err(err) => {
                    eprintln!("Fichier data.json corrompu ({err}). Création d'une sauvegarde.");
                    let backup = data_file.with_extension("json.corrupted.bak");
                    let _ = fs::copy(&data_file, backup);
                }
            },
            Err(err) => {
                eprintln!("Erreur lecture data.json: {err}");
            }
        }
    }

    // Fallback to embedded default data.json (or local ./data.json if present)
    let mut fallback: AppData = fs::read_to_string("data.json")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::from_str(DEFAULT_DATA_JSON).unwrap_or_default());

    fallback.normalize();
    fallback
}

pub fn save_data(data: &AppData) -> Result<(), String> {
    let data_file = get_data_file_path();
    if let Some(parent) = data_file.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Création dossier impossible: {e}"))?;
    }
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Sérialisation impossible: {e}"))?;
    let tmp_file = data_file.with_extension("json.tmp");
    fs::write(&tmp_file, json).map_err(|e| format!("Écriture temporaire impossible: {e}"))?;
    fs::rename(&tmp_file, &data_file).map_err(|e| format!("Remplacement impossible: {e}"))?;
    Ok(())
}

pub fn export_data_dialog(data: &AppData) -> Result<Option<PathBuf>, String> {
    let default_dir = UserDirs::new()
        .and_then(|u| u.document_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let dest = rfd::FileDialog::new()
        .set_title("Exporter les données")
        .set_directory(default_dir)
        .set_file_name("HomeworkPlanner_backup.json")
        .add_filter("Fichiers JSON", &["json"])
        .save_file();

    let Some(path) = dest else {
        return Ok(None);
    };

    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Erreur de sérialisation: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Erreur d'écriture: {e}"))?;
    Ok(Some(path))
}

pub fn import_data_dialog() -> Result<Option<AppData>, String> {
    let picked = rfd::FileDialog::new()
        .set_title("Importer des données")
        .add_filter("Fichiers JSON", &["json"])
        .pick_file();

    let Some(path) = picked else {
        return Ok(None);
    };

    let content = fs::read_to_string(&path).map_err(|e| format!("Erreur de lecture: {e}"))?;
    let mut parsed: AppData =
        serde_json::from_str(&content).map_err(|e| format!("Format JSON invalide: {e}"))?;
    parsed.normalize();
    save_data(&parsed)?;
    Ok(Some(parsed))
}

pub fn pick_and_save_attachment(pdf_only: bool) -> Result<Option<String>, String> {
    let mut dialog = rfd::FileDialog::new().set_title(if pdf_only {
        "Choisir un fichier PDF"
    } else {
        "Joindre un fichier"
    });
    if pdf_only {
        dialog = dialog.add_filter("Fichiers PDF", &["pdf"]);
    }
    let Some(source) = dialog.pick_file() else {
        return Ok(None);
    };
    let saved = copy_to_attachments(&source)?;
    Ok(Some(saved.to_string_lossy().to_string()))
}

pub fn copy_to_attachments(source: &Path) -> Result<PathBuf, String> {
    static NEXT_ATTACH_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let attachments_dir = get_attachments_dir();
    let file_name = source
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("document.pdf");
    let ts = chrono::Utc::now().timestamp_millis();
    let seq = NEXT_ATTACH_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut dest = attachments_dir.join(format!("{ts}_{seq}_{file_name}"));
    while dest.exists() {
        let retry = NEXT_ATTACH_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        dest = attachments_dir.join(format!("{ts}_{retry}_{file_name}"));
    }
    fs::copy(source, &dest).map_err(|e| format!("Impossible de copier le fichier: {e}"))?;
    Ok(dest)
}

pub fn resolve_pdf_path(input_path: &str) -> Option<PathBuf> {
    if input_path.trim().is_empty() {
        return None;
    }

    let mut clean = input_path.trim();
    if let Some(stripped) = clean.strip_prefix("Cours/").or_else(|| clean.strip_prefix("Cours\\")) {
        if Path::new(stripped).is_absolute() {
            clean = stripped;
        }
    }

    let p = Path::new(clean);
    if p.is_absolute() && p.exists() {
        return Some(p.to_path_buf());
    }
    if p.exists() {
        return Some(fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
    }

    let mut search_roots: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        search_roots.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            search_roots.push(exe_dir.to_path_buf());
            // Installed Arch layout: /usr/bin/homework-planner -> /usr/share/homework-planner
            search_roots.push(PathBuf::from("/usr/share/homework-planner"));
            search_roots.push(PathBuf::from("/usr/lib/homework-planner"));
        }
    }

    for root in &search_roots {
        let candidate = root.join(clean);
        if candidate.exists() {
            return Some(candidate);
        }
        let candidate_cours = root.join("Cours").join(clean);
        if candidate_cours.exists() {
            return Some(candidate_cours);
        }
    }

    if let Some(base_name) = p.file_name() {
        let candidate = get_attachments_dir().join(base_name);
        if candidate.exists() {
            return Some(candidate);
        }
    }

    None
}

pub fn open_path_with_os(input: &str) -> Result<(), String> {
    let resolved = resolve_pdf_path(input).unwrap_or_else(|| PathBuf::from(input));
    if !resolved.exists() {
        return Err(format!("Fichier introuvable: {}", resolved.display()));
    }
    open::that(&resolved).map_err(|e| format!("Erreur d'ouverture: {e}"))
}

pub fn download_pdf_to_downloads(pdf_path: &str) -> Result<PathBuf, String> {
    let source = resolve_pdf_path(pdf_path)
        .ok_or_else(|| format!("Fichier PDF introuvable: {pdf_path}"))?;
    let file_name = source
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("document.pdf");

    let downloads_dir = UserDirs::new()
        .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(get_app_data_dir);
    fs::create_dir_all(&downloads_dir)
        .map_err(|e| format!("Dossier Téléchargements inaccessible: {e}"))?;

    let dest = downloads_dir.join(file_name);
    fs::copy(&source, &dest).map_err(|e| format!("Erreur lors de la copie: {e}"))?;
    Ok(dest)
}

pub fn build_ics_content(tasks: &[Task]) -> String {
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//HomeworkPlanner//Rust//FR\r\nCALSCALE:GREGORIAN\r\n",
    );
    let now_stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();

    for task in tasks {
        let Some(date) = parse_date(&task.due_date) else {
            continue;
        };
        let dt_start = format!("{}T090000", date.format("%Y%m%d"));
        let dt_end = format!("{}T100000", date.format("%Y%m%d"));
        let summary = escape_ics_text(&format!("[{}] {}", task.subject, task.title));
        let desc = escape_ics_text(task.description.as_deref().unwrap_or(""));

        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:task-{}@homeworkplanner\r\n", task.id));
        out.push_str(&format!("DTSTAMP:{now_stamp}\r\n"));
        out.push_str(&format!("DTSTART:{dt_start}\r\n"));
        out.push_str(&format!("DTEND:{dt_end}\r\n"));
        out.push_str(&format!("SUMMARY:{summary}\r\n"));
        if !desc.is_empty() {
            out.push_str(&format!("DESCRIPTION:{desc}\r\n"));
        }
        out.push_str("END:VEVENT\r\n");
    }

    out.push_str("END:VCALENDAR\r\n");
    out
}

fn escape_ics_text(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\r', "")
        .replace('\n', "\\n")
}

pub fn export_ics_dialog(tasks: &[Task]) -> Result<Option<PathBuf>, String> {
    let dated_count = tasks.iter().filter(|t| parse_date(&t.due_date).is_some()).count();
    if dated_count == 0 {
        return Err("Aucun devoir avec date à exporter".to_string());
    }

    let default_dir = UserDirs::new()
        .and_then(|u| u.document_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let dest = rfd::FileDialog::new()
        .set_title("Exporter le calendrier ICS")
        .set_directory(default_dir)
        .set_file_name("HomeworkPlanner.ics")
        .add_filter("Fichiers iCalendar", &["ics"])
        .save_file();

    let Some(path) = dest else {
        return Ok(None);
    };

    let content = build_ics_content(tasks);
    fs::write(&path, content).map_err(|e| format!("Erreur lors de l'export ICS: {e}"))?;
    Ok(Some(path))
}

pub fn apply_process_priority(_high: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        // High process priority is Windows-specific; could bind Win32 SetPriorityClass if needed.
        return false;
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Id, Priority};

    #[test]
    fn test_build_ics_content() {
        let tasks = vec![Task {
            id: Id::Num(42),
            title: "Devoir Maths".into(),
            subject: "Mathématiques".into(),
            due_date: "2026-12-15".into(),
            priority: Priority::High,
            description: Some("Ex 1, 2; page 10".into()),
            completed: false,
            attachment: None,
            created_at: None,
        }];
        let ics = build_ics_content(&tasks);
        assert!(ics.contains("BEGIN:VCALENDAR"));
        assert!(ics.contains("DTSTART:20261215T090000"));
        assert!(ics.contains("SUMMARY:[Mathématiques] Devoir Maths"));
        assert!(ics.contains("DESCRIPTION:Ex 1\\, 2\\; page 10"));
        assert!(ics.contains("END:VCALENDAR"));
    }
}
