use crate::date_utils::parse_date;
use crate::models::{AppData, Priority};
use chrono::Local;
use notify_rust::Notification;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub fn send_notification(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    std::thread::spawn(move || {
        let _ = Notification::new()
            .summary(&title)
            .body(&body)
            .appname("HomeworkPlanner")
            .show();
    });
}

pub fn start_notification_scheduler(shared_data: Arc<Mutex<AppData>>) {
    std::thread::spawn(move || {
        // Initial check 5 seconds after launch (matching Electron main.js)
        std::thread::sleep(Duration::from_secs(5));
        check_and_notify(&shared_data, true);

        // Periodic check every 30 minutes
        loop {
            std::thread::sleep(Duration::from_secs(30 * 60));
            check_and_notify(&shared_data, false);
        }
    });
}

fn check_and_notify(shared_data: &Arc<Mutex<AppData>>, startup_only_urgent: bool) {
    let data = match shared_data.lock() {
        Ok(guard) => guard.clone(),
        Err(_) => return,
    };

    if !data.settings.notifications_enabled {
        return;
    }

    let pending: Vec<_> = data.tasks.iter().filter(|t| !t.completed).collect();
    if pending.is_empty() {
        return;
    }

    let today = Local::now().date_naive();
    let tomorrow = today + chrono::Duration::days(1);

    let urgent: Vec<_> = pending
        .iter()
        .filter(|t| {
            parse_date(&t.due_date)
                .map(|d| d >= today && d <= tomorrow)
                .unwrap_or(false)
        })
        .collect();

    let high_priority: Vec<_> = pending
        .iter()
        .filter(|t| t.priority == Priority::High)
        .collect();

    if !urgent.is_empty() {
        if startup_only_urgent {
            let preview = urgent
                .iter()
                .take(2)
                .map(|t| format!("{}: {}", t.subject, t.title))
                .collect::<Vec<_>>()
                .join(" | ");
            send_notification(
                &format!("⚠️ Rappel : {} devoir(s) à rendre dans 24h", urgent.len()),
                &preview,
            );
        } else {
            let names = urgent
                .iter()
                .take(2)
                .map(|t| t.title.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let suffix = if urgent.len() > 2 {
                format!(" et {} autres...", urgent.len() - 2)
            } else {
                String::new()
            };
            send_notification(
                &format!("⚠️ {} devoir(s) à rendre bientôt !", urgent.len()),
                &format!("{names}{suffix}"),
            );
        }
    } else if !startup_only_urgent {
        if let Some(first_high) = high_priority.first() {
            send_notification(
                &format!("📚 {} devoir(s) en attente", pending.len()),
                &format!("Priorité haute : {} — {}", first_high.title, first_high.subject),
            );
        } else if let Some(first) = pending.first() {
            send_notification(
                &format!("📝 {} devoir(s) à faire", pending.len()),
                &format!("N'oublie pas : {}", first.title),
            );
        }
    }
}
