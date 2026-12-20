use crate::models::{DownloadProgress, ReleaseInfo};
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

const GITHUB_RELEASES_URL: &str =
    "https://api.github.com/repos/Batsmg0869/app-cours/releases?per_page=100";
const MAX_UPDATE_SIZE: u64 = 2 * 1024 * 1024 * 1024;

pub enum UpdaterEvent {
    ReleasesLoaded(Result<Vec<ReleaseInfo>, String>),
    DownloadProgress {
        download_id: u64,
        progress: DownloadProgress,
    },
    DownloadFinished {
        download_id: u64,
        result: Result<PathBuf, String>,
    },
    DownloadCancelled {
        download_id: u64,
    },
}

pub fn compare_semver(v1: &str, v2: &str) -> i32 {
    let parse = |version: &str| {
        let version = version.trim();
        let version = version
            .strip_prefix('v')
            .or_else(|| version.strip_prefix('V'))
            .unwrap_or(version)
            .trim_start_matches('.');
        let version = version.split_once('+').map_or(version, |(core, _)| core);
        let (core, prerelease) = version
            .split_once('-')
            .map_or((version, None), |(core, prerelease)| {
                (core, Some(prerelease))
            });
        let core = core
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>();
        (core, prerelease.map(str::to_owned))
    };

    let (core1, prerelease1) = parse(v1);
    let (core2, prerelease2) = parse(v2);
    let core_order = (0..core1.len().max(core2.len()))
        .find_map(|i| {
            let a = core1.get(i).copied().unwrap_or(0);
            let b = core2.get(i).copied().unwrap_or(0);
            (a != b).then(|| if a > b { 1 } else { -1 })
        })
        .unwrap_or(0);
    if core_order != 0 {
        return core_order;
    }

    match (prerelease1, prerelease2) {
        (None, None) => 0,
        (None, Some(_)) => 1,
        (Some(_), None) => -1,
        (Some(a), Some(b)) => {
            let mut a_parts = a.split('.');
            let mut b_parts = b.split('.');
            loop {
                match (a_parts.next(), b_parts.next()) {
                    (None, None) => return 0,
                    (None, Some(_)) => return -1,
                    (Some(_), None) => return 1,
                    (Some(a_part), Some(b_part)) => {
                        let order = match (a_part.parse::<u64>(), b_part.parse::<u64>()) {
                            (Ok(a), Ok(b)) => a.cmp(&b),
                            (Ok(_), Err(_)) => std::cmp::Ordering::Less,
                            (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                            (Err(_), Err(_)) => a_part.cmp(b_part),
                        };
                        if order != std::cmp::Ordering::Equal {
                            return match order {
                                std::cmp::Ordering::Less => -1,
                                std::cmp::Ordering::Equal => 0,
                                std::cmp::Ordering::Greater => 1,
                            };
                        }
                    }
                }
            }
        }
    }
}

pub fn spawn_fetch_releases(tx: Sender<UpdaterEvent>) {
    std::thread::spawn(move || {
        let res = fetch_releases_blocking();
        let _ = tx.send(UpdaterEvent::ReleasesLoaded(res));
    });
}

fn fetch_releases_blocking() -> Result<Vec<ReleaseInfo>, String> {
    let agent = updater_agent(Some(Duration::from_secs(30)));
    let mut response = agent
        .get(GITHUB_RELEASES_URL)
        .header("User-Agent", "HomeworkPlanner-App")
        .call()
        .map_err(|e| format!("Connexion GitHub impossible : {e}"))?;

    let json: serde_json::Value = response
        .body_mut()
        .read_json()
        .map_err(|e| format!("Réponse JSON invalide : {e}"))?;

    let Some(arr) = json.as_array() else {
        return Ok(Vec::new());
    };

    let preferred_asset_suffixes = platform_asset_suffixes();
    let mut releases = Vec::new();
    for r in arr {
        if r.get("draft")
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        let is_prerelease = r
            .get("prerelease")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        let id = r.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let tag_name = r
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let name = r
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&tag_name)
            .to_string();
        let published_at = r
            .get("published_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let body = r
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let html_url = r
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let assets = r.get("assets").and_then(|v| v.as_array());
        let chosen_asset =
            assets.and_then(|list| choose_platform_asset(list, &preferred_asset_suffixes));

        let asset_url = chosen_asset
            .and_then(|a| a.get("browser_download_url"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let asset_name = chosen_asset
            .and_then(|a| a.get("name"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let asset_size = chosen_asset
            .and_then(|a| a.get("size"))
            .and_then(|v| v.as_u64());
        let asset_digest = chosen_asset
            .and_then(|a| a.get("digest"))
            .and_then(|v| v.as_str())
            .map(str::to_string);

        releases.push(ReleaseInfo {
            id,
            tag_name,
            is_prerelease,
            name,
            published_at,
            body,
            html_url,
            asset_url,
            asset_name,
            asset_size,
            asset_digest,
        });
    }

    sort_releases_newest_first(&mut releases);
    Ok(releases)
}

pub(crate) fn sort_releases_newest_first(releases: &mut [ReleaseInfo]) {
    releases.sort_by(|a, b| compare_semver(&a.tag_name, &b.tag_name).cmp(&0).reverse());
}

pub(crate) fn latest_stable_release(releases: &[ReleaseInfo]) -> Option<&ReleaseInfo> {
    releases
        .iter()
        .filter(|release| !release.is_prerelease)
        .max_by(|a, b| compare_semver(&a.tag_name, &b.tag_name).cmp(&0))
}

pub fn spawn_download_asset(
    url: String,
    file_name: String,
    version_name: String,
    expected_size: Option<u64>,
    expected_digest: Option<String>,
    download_id: u64,
    cancel: Arc<AtomicBool>,
    tx: Sender<UpdaterEvent>,
) {
    std::thread::spawn(move || {
        let result = download_asset_blocking(
            &url,
            &file_name,
            &version_name,
            expected_size,
            expected_digest.as_deref(),
            download_id,
            &cancel,
            &tx,
        );
        match result {
            Ok(Some(path)) => {
                let _ = tx.send(UpdaterEvent::DownloadFinished {
                    download_id,
                    result: Ok(path),
                });
            }
            Ok(None) => {
                let _ = tx.send(UpdaterEvent::DownloadCancelled { download_id });
            }
            Err(error) => {
                let _ = tx.send(UpdaterEvent::DownloadFinished {
                    download_id,
                    result: Err(error),
                });
            }
        }
    });
}

fn download_asset_blocking(
    url: &str,
    file_name: &str,
    version_name: &str,
    expected_size: Option<u64>,
    expected_digest: Option<&str>,
    download_id: u64,
    cancel: &AtomicBool,
    tx: &Sender<UpdaterEvent>,
) -> Result<Option<PathBuf>, String> {
    if !is_trusted_download_url(url) {
        return Err("L'URL de téléchargement n'est pas une URL GitHub sécurisée.".to_string());
    }
    if expected_size.is_some_and(|size| size > MAX_UPDATE_SIZE) {
        return Err("La mise à jour dépasse la taille maximale autorisée.".to_string());
    }

    let safe_name: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dest_path = std::env::temp_dir().join(format!(
        "homework-planner-{}-{unique}-{safe_name}",
        std::process::id()
    ));

    let result: Result<Option<PathBuf>, String> = (|| {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }

        let agent = updater_agent(None);
        let response = agent
            .get(url)
            .header("User-Agent", "HomeworkPlanner-App")
            .call()
            .map_err(|e| format!("Erreur HTTP lors du téléchargement : {e}"))?;

        let content_length: Option<u64> = response
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse().ok());
        if content_length.is_some_and(|size| size > MAX_UPDATE_SIZE) {
            return Err(
                "Le fichier de mise à jour dépasse la taille maximale autorisée.".to_string(),
            );
        }
        if let (Some(expected), Some(actual)) = (expected_size, content_length) {
            if expected != actual {
                return Err(format!(
                    "La taille annoncée ({actual} octets) ne correspond pas à celle de la version ({expected} octets)."
                ));
            }
        }
        let total_bytes = expected_size.or(content_length).unwrap_or(0);

        let mut reader = response.into_body().into_reader();
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dest_path)
            .map_err(|e| format!("Impossible de créer le fichier temporaire : {e}"))?;

        let mut buffer = [0u8; 32 * 1024];
        let mut received_bytes = 0u64;
        let mut last_percent = None;
        let mut last_update = None;
        let mut hasher = Sha256::new();

        loop {
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let read_len = match reader.read(&mut buffer) {
                Ok(read_len) => read_len,
                Err(_) if cancel.load(Ordering::Relaxed) => return Ok(None),
                Err(error) => return Err(format!("Erreur de lecture réseau : {error}")),
            };
            if read_len == 0 {
                break;
            }
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            file.write_all(&buffer[..read_len])
                .map_err(|e| format!("Erreur d'écriture disque : {e}"))?;
            hasher.update(&buffer[..read_len]);
            received_bytes += read_len as u64;
            if received_bytes > MAX_UPDATE_SIZE {
                return Err(
                    "Le fichier de mise à jour dépasse la taille maximale autorisée.".to_string(),
                );
            }
            if total_bytes > 0 && received_bytes > total_bytes {
                return Err("Le téléchargement dépasse la taille annoncée par GitHub.".to_string());
            }
            let percent = if total_bytes > 0 {
                ((received_bytes.saturating_mul(100)) / total_bytes).min(100) as u8
            } else {
                0
            };
            let now = std::time::Instant::now();
            if last_percent != Some(percent)
                || last_update
                    .map(|last| now.duration_since(last) >= std::time::Duration::from_millis(200))
                    .unwrap_or(true)
            {
                let _ = tx.send(UpdaterEvent::DownloadProgress {
                    download_id,
                    progress: DownloadProgress {
                        percent,
                        received_bytes,
                        total_bytes,
                        version_name: version_name.to_string(),
                    },
                });
                last_percent = Some(percent);
                last_update = Some(now);
            }
        }

        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        if total_bytes > 0 && received_bytes != total_bytes {
            return Err(format!(
                "Téléchargement incomplet : {received_bytes} octets reçus sur {total_bytes}."
            ));
        }
        if let Some(expected_digest) = expected_digest {
            let actual_digest = format!("{:x}", hasher.finalize());
            verify_asset_digest(expected_digest, &actual_digest)?;
        }
        file.flush()
            .map_err(|e| format!("Erreur finalisation fichier : {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Erreur de validation du fichier téléchargé : {e}"))?;

        Ok(Some(dest_path.clone()))
    })();

    if !matches!(&result, Ok(Some(_))) {
        let _ = std::fs::remove_file(&dest_path);
    }
    result
}

fn updater_agent(global_timeout: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(global_timeout)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(10)))
        .build()
        .into()
}

fn verify_asset_digest(expected: &str, actual_sha256: &str) -> Result<(), String> {
    let Some((algorithm, expected_sha256)) = expected.split_once(':') else {
        return Err("Le format de l'empreinte GitHub est invalide.".to_string());
    };
    if algorithm != "sha256"
        || expected_sha256.len() != 64
        || !expected_sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(
            "L'algorithme d'empreinte de cette version n'est pas pris en charge.".to_string(),
        );
    }
    if !expected_sha256.eq_ignore_ascii_case(actual_sha256) {
        return Err(
            "L'empreinte du téléchargement ne correspond pas à celle de GitHub.".to_string(),
        );
    }
    Ok(())
}

fn is_trusted_download_url(url: &str) -> bool {
    url.starts_with("https://github.com/")
}

fn choose_platform_asset<'a>(
    assets: &'a [serde_json::Value],
    preferred_suffixes: &[&str],
) -> Option<&'a serde_json::Value> {
    preferred_suffixes.iter().find_map(|suffix| {
        assets.iter().find(|asset| {
            asset
                .get("name")
                .and_then(|name| name.as_str())
                .is_some_and(|name| name.to_ascii_lowercase().ends_with(suffix))
        })
    })
}

fn platform_asset_suffixes() -> Vec<&'static str> {
    if cfg!(target_os = "windows") {
        return vec![".setup.exe", ".msi", ".zip", ".exe"];
    }
    if cfg!(target_os = "macos") {
        return vec![".dmg", ".pkg", ".app.zip", ".zip"];
    }
    if cfg!(target_os = "linux") {
        let metadata = std::fs::read_to_string("/etc/os-release")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if ["arch", "cachyos", "manjaro", "endeavouros"]
            .iter()
            .any(|distro| metadata.contains(distro))
        {
            return vec![".pkg.tar.zst", ".appimage", ".tar.gz", ".zip"];
        }
        if ["debian", "ubuntu", "linuxmint", "pop"]
            .iter()
            .any(|distro| metadata.contains(distro))
        {
            return vec![".deb", ".appimage", ".tar.gz", ".zip"];
        }
        if ["fedora", "rhel", "centos", "rocky", "alma"]
            .iter()
            .any(|distro| metadata.contains(distro))
        {
            return vec![".rpm", ".appimage", ".tar.gz", ".zip"];
        }
        return vec![".appimage", ".tar.gz", ".zip"];
    }
    Vec::new()
}

pub fn launch_downloaded_installer(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err("Fichier d'installation introuvable.".to_string());
    }

    let _file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    #[cfg(target_os = "windows")]
    {
        if _file_name.ends_with(".exe") {
            std::process::Command::new(path)
                .spawn()
                .map_err(|e| format!("Impossible de lancer l'installeur : {e}"))?;
            return Ok(());
        }
        if _file_name.ends_with(".msi") {
            std::process::Command::new("msiexec")
                .arg("/i")
                .arg(path)
                .spawn()
                .map_err(|e| format!("Impossible de lancer l'installeur MSI : {e}"))?;
            return Ok(());
        }
    }

    #[cfg(target_os = "linux")]
    {
        if _file_name.ends_with(".pkg.tar.zst") {
            std::process::Command::new("pkexec")
                .args(["pacman", "-U", "--noconfirm"])
                .arg(path)
                .spawn()
                .map_err(|e| {
                    format!(
                        "Impossible de lancer pacman avec les droits nécessaires : {e}. \
                         Tu peux installer le paquet avec `sudo pacman -U \"{}\"`.",
                        path.display()
                    )
                })?;
            return Ok(());
        }
        if _file_name.ends_with(".appimage") {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(path)
                .map_err(|e| format!("Impossible de lire le fichier AppImage : {e}"))?
                .permissions();
            permissions.set_mode(permissions.mode() | 0o111);
            std::fs::set_permissions(path, permissions)
                .map_err(|e| format!("Impossible de rendre l'AppImage exécutable : {e}"))?;
            std::process::Command::new(path)
                .spawn()
                .map_err(|e| format!("Impossible de lancer l'AppImage : {e}"))?;
            return Ok(());
        }
    }

    open::that(path).map_err(|e| format!("Impossible d'ouvrir le fichier téléchargé : {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compare_semver() {
        assert_eq!(compare_semver("v2.6.0", "2.6.0"), 0);
        assert_eq!(compare_semver("v2.7.0", "2.6.0"), 1);
        assert_eq!(compare_semver("v2.5.6", "2.6.0"), -1);
        assert_eq!(compare_semver("v2.10.0", "v2.9.9"), 1);
        assert_eq!(compare_semver("1.0.0-beta.1", "1.0.0"), -1);
        assert_eq!(compare_semver("1.0.0", "1.0.0-beta.1"), 1);
        assert_eq!(compare_semver("1.0.0-beta.2", "1.0.0-beta.1"), 1);
        assert_eq!(compare_semver("v.2.6.0", "v2.6.0"), 0);
        assert_eq!(compare_semver("v.2.6.0", "v.2.5.6"), 1);
    }

    #[test]
    fn releases_are_sorted_from_newest_to_oldest() {
        let release = |tag: &str, is_prerelease| ReleaseInfo {
            id: 0,
            tag_name: tag.to_string(),
            is_prerelease,
            name: String::new(),
            published_at: String::new(),
            body: String::new(),
            html_url: String::new(),
            asset_url: None,
            asset_name: None,
            asset_size: None,
            asset_digest: None,
        };
        let mut releases = vec![
            release("v2.3.5", false),
            release("v.2.6.0", false),
            release("v.2.5.6", false),
            release("v.2.5.0", false),
        ];

        sort_releases_newest_first(&mut releases);

        assert_eq!(
            releases
                .iter()
                .map(|release| release.tag_name.as_str())
                .collect::<Vec<_>>(),
            ["v.2.6.0", "v.2.5.6", "v.2.5.0", "v2.3.5"]
        );
    }

    #[test]
    fn latest_stable_release_does_not_depend_on_input_order() {
        let releases = [
            ReleaseInfo {
                tag_name: "v2.3.5".to_string(),
                is_prerelease: false,
                ..test_release()
            },
            ReleaseInfo {
                tag_name: "v.2.6.0".to_string(),
                is_prerelease: false,
                ..test_release()
            },
            ReleaseInfo {
                tag_name: "v2.5.6-beta.1".to_string(),
                is_prerelease: true,
                ..test_release()
            },
        ];

        assert_eq!(
            latest_stable_release(&releases).map(|release| release.tag_name.as_str()),
            Some("v.2.6.0")
        );
    }

    fn test_release() -> ReleaseInfo {
        ReleaseInfo {
            id: 0,
            tag_name: String::new(),
            is_prerelease: false,
            name: String::new(),
            published_at: String::new(),
            body: String::new(),
            html_url: String::new(),
            asset_url: None,
            asset_name: None,
            asset_size: None,
            asset_digest: None,
        }
    }

    #[test]
    fn asset_selection_never_falls_back_to_another_platform() {
        let assets = serde_json::json!([
            {"name": "homework-planner-setup.exe"},
            {"name": "homework-planner-source.tar.gz"}
        ]);
        assert!(choose_platform_asset(assets.as_array().unwrap(), &[".deb"]).is_none());
    }

    #[test]
    fn asset_selection_respects_preferred_format_order() {
        let assets = serde_json::json!([
            {"name": "homework-planner.zip"},
            {"name": "homework-planner-2.6.0.pkg.tar.zst"}
        ]);
        let selected = choose_platform_asset(assets.as_array().unwrap(), &[".pkg.tar.zst", ".zip"])
            .and_then(|asset| asset.get("name"))
            .and_then(|name| name.as_str());
        assert_eq!(selected, Some("homework-planner-2.6.0.pkg.tar.zst"));
    }

    #[test]
    fn windows_prefers_complete_archive_over_standalone_binary() {
        let assets = serde_json::json!([
            {"name": "homework-planner.exe"},
            {"name": "homework-planner-win-x64.zip"}
        ]);
        let selected = choose_platform_asset(
            assets.as_array().unwrap(),
            &[".setup.exe", ".msi", ".zip", ".exe"],
        )
        .and_then(|asset| asset.get("name"))
        .and_then(|name| name.as_str());
        assert_eq!(selected, Some("homework-planner-win-x64.zip"));
    }

    #[test]
    fn download_urls_must_be_https_github_release_urls() {
        assert!(is_trusted_download_url(
            "https://github.com/Batsmg0869/app-cours/releases/download/v2.0/app.exe"
        ));
        assert!(!is_trusted_download_url(
            "https://github.com.attacker.invalid/app.exe"
        ));
        assert!(!is_trusted_download_url("http://github.com/app.exe"));
    }

    #[test]
    fn asset_digest_verification_accepts_matching_sha256_and_rejects_mismatch() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify_asset_digest(&format!("sha256:{digest}"), digest).is_ok());
        assert!(verify_asset_digest(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            digest
        )
        .is_err());
    }
}
