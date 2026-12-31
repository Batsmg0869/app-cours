use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicI64, Ordering};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
static LAST_GENERATED_ID: AtomicI64 = AtomicI64::new(0);

/// Represents an identifier that may be serialized in legacy JSON as either a string or an integer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Id {
    Num(i64),
    Str(String),
}

impl Id {
    pub fn from_timestamp() -> Self {
        Self::from_timestamp_offset(0)
    }

    pub fn from_timestamp_offset(offset: i64) -> Self {
        let candidate = chrono::Utc::now().timestamp_millis().saturating_add(offset);
        let mut last = LAST_GENERATED_ID.load(Ordering::Relaxed);
        loop {
            let next = candidate.max(last.saturating_add(1));
            match LAST_GENERATED_ID.compare_exchange_weak(
                last,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Id::Num(next),
                Err(actual) => last = actual,
            }
        }
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Id::Num(n) => write!(f, "{n}"),
            Id::Str(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    #[default]
    Medium,
    Low,
}

impl Priority {
    pub fn label_fr(self) -> &'static str {
        match self {
            Priority::High => "Haute",
            Priority::Medium => "Normale",
            Priority::Low => "Basse",
        }
    }

    pub fn short_label_fr(self) -> &'static str {
        match self {
            Priority::High => "Urgent",
            Priority::Medium => "Normal",
            Priority::Low => "Basse",
        }
    }

    pub fn sort_rank(self) -> u8 {
        match self {
            Priority::High => 3,
            Priority::Medium => 2,
            Priority::Low => 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: Id,
    pub title: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub completed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub id: Id,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf: Option<String>,
    #[serde(default)]
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseSubject {
    pub id: Id,
    pub subject: String,
    #[serde(default)]
    pub courses: Vec<Course>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grade {
    pub id: Id,
    pub subject: String,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trimester: Option<String>,
    #[serde(default)]
    pub date: String,
}

fn default_weight() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimetableSlot {
    pub id: Id,
    pub day: String,
    pub start_time: String,
    pub end_time: String,
    pub subject: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub week: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_user_name")]
    pub user_name: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub dark_mode: bool,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default)]
    pub high_priority: bool,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default = "default_notif_time")]
    pub notification_time: String,
    #[serde(default = "default_target_avg")]
    pub target_average: Option<f64>,
    #[serde(default = "default_trimester")]
    pub selected_trimester: Option<String>,
    #[serde(default = "default_some_true")]
    pub onboarding_completed: Option<bool>,
}

fn default_user_name() -> String {
    "Baptiste Lecuyot".to_string()
}
fn default_theme() -> String {
    "emerald".to_string()
}
fn default_true() -> bool {
    true
}
fn default_some_true() -> Option<bool> {
    Some(true)
}
fn default_font_family() -> String {
    "inter".to_string()
}
fn default_notif_time() -> String {
    "17:00".to_string()
}
fn default_target_avg() -> Option<f64> {
    Some(15.0)
}
fn default_trimester() -> Option<String> {
    Some("ALL".to_string())
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            user_name: default_user_name(),
            theme: default_theme(),
            dark_mode: true,
            font_family: default_font_family(),
            high_priority: false,
            notifications_enabled: true,
            notification_time: default_notif_time(),
            target_average: default_target_avg(),
            selected_trimester: default_trimester(),
            onboarding_completed: Some(true),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppData {
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub courses: Vec<Course>,
    #[serde(default)]
    pub courses_list: Vec<CourseSubject>,
    #[serde(default)]
    pub grades: Vec<Grade>,
    #[serde(default)]
    pub timetable: Vec<TimetableSlot>,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
}

impl AppData {
    pub fn display_user_name(&self) -> &str {
        if let Some(ref name) = self.user_name {
            if !name.trim().is_empty() {
                return name.trim();
            }
        }
        if !self.settings.user_name.trim().is_empty() {
            return self.settings.user_name.trim();
        }
        "Utilisateur"
    }

    pub fn normalize(&mut self) {
        if self.user_name.as_deref().unwrap_or("").trim().is_empty() {
            self.user_name = Some(self.settings.user_name.clone());
        } else if self.settings.user_name.trim().is_empty() {
            if let Some(ref u) = self.user_name {
                self.settings.user_name = u.clone();
            }
        }
    }
}

impl Grade {
    pub fn effective_max(&self) -> f64 {
        match self.max {
            Some(m) if m.is_finite() && m > 0.0 => m,
            _ => 20.0,
        }
    }

    pub fn effective_weight(&self) -> f64 {
        if self.weight.is_finite() && self.weight > 0.0 {
            self.weight
        } else {
            1.0
        }
    }

    pub fn normalized_on_20(&self) -> Option<f64> {
        if !self.value.is_finite() {
            return None;
        }
        Some((self.value / self.effective_max()) * 20.0)
    }
}

/// Computes weighted average normalized on /20.
pub fn compute_weighted_average(grades: &[&Grade]) -> Option<f64> {
    if grades.is_empty() {
        return None;
    }
    let mut sum = 0.0;
    let mut total_coef = 0.0;
    for g in grades {
        let Some(normalized) = g.normalized_on_20() else {
            continue;
        };
        let coef = g.effective_weight();
        sum += normalized * coef;
        total_coef += coef;
    }
    if total_coef > 0.0 {
        Some(sum / total_coef)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ReleaseInfo {
    pub id: u64,
    pub tag_name: String,
    pub is_prerelease: bool,
    pub name: String,
    pub published_at: String,
    pub body: String,
    pub html_url: String,
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub asset_digest: Option<String>,
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct DownloadProgress {
    pub percent: u8,
    pub received_bytes: u64,
    pub total_bytes: u64,
    pub version_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
    pub created_at: std::time::Instant,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_legacy_data_json() {
        let raw = include_str!("../data.json");
        let parsed: AppData = serde_json::from_str(raw).expect("Should parse existing data.json");
        assert_eq!(parsed.courses_list.len(), 8);
        assert_eq!(parsed.display_user_name(), "Baptiste Lecuyot");
    }

    #[test]
    fn test_weighted_average() {
        let g1 = Grade {
            id: Id::Num(1),
            subject: "Maths".into(),
            value: 16.0,
            max: Some(20.0),
            weight: 2.0,
            title: None,
            trimester: Some("T1".into()),
            date: "2026-02-01".into(),
        };
        let g2 = Grade {
            id: Id::Num(2),
            subject: "Maths".into(),
            value: 6.0,
            max: Some(10.0),
            weight: 1.0,
            title: None,
            trimester: Some("T1".into()),
            date: "2026-02-02".into(),
        };
        let avg = compute_weighted_average(&[&g1, &g2]).unwrap();
        // (16*2 + 12*1) / 3 = 44 / 3 = 14.6666...
        assert!((avg - 14.6666666).abs() < 1e-4);
    }

    #[test]
    fn generated_ids_are_unique_within_the_same_millisecond() {
        let ids: std::collections::HashSet<_> = (0..1000)
            .map(|_| Id::from_timestamp())
            .collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn weighted_average_ignores_nan_and_normalizes_invalid_max_to_20() {
        let bad_max = Grade {
            id: Id::Num(1),
            subject: "Maths".into(),
            value: 14.0,
            max: Some(0.0),
            weight: 0.0,
            title: None,
            trimester: None,
            date: String::new(),
        };
        let nan_grade = Grade {
            id: Id::Num(2),
            subject: "Maths".into(),
            value: f64::NAN,
            max: Some(20.0),
            weight: 1.0,
            title: None,
            trimester: None,
            date: String::new(),
        };
        assert_eq!(bad_max.normalized_on_20(), Some(14.0));
        assert_eq!(bad_max.effective_weight(), 1.0);
        assert_eq!(compute_weighted_average(&[&bad_max, &nan_grade]), Some(14.0));
    }
}
