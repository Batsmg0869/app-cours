use chrono::{Datelike, Local, NaiveDate};

pub fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn parse_date(date_str: &str) -> Option<NaiveDate> {
    let trimmed = date_str.trim();
    if trimmed.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()
}

pub fn task_date_after(days: i64) -> String {
    (Local::now().date_naive() + chrono::Duration::days(days))
        .format("%d/%m/%Y")
        .to_string()
}

pub fn format_task_date_input(date_str: &str) -> String {
    parse_date(date_str)
        .map(|date| date.format("%d/%m/%Y").to_string())
        .unwrap_or_else(|| date_str.to_string())
}

pub fn normalize_task_date_input(date_str: &str) -> Result<String, ()> {
    let trimmed = date_str.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    let date = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(trimmed, "%d/%m/%Y"))
        .map_err(|_| ())?;
    Ok(date.format("%Y-%m-%d").to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelativeDateInfo {
    pub text: String,
    pub is_overdue: bool,
    pub is_today: bool,
    pub diff_days: Option<i64>,
}

pub fn get_relative_date_info(date_str: &str) -> RelativeDateInfo {
    get_relative_date_info_from(date_str, Local::now().date_naive())
}

pub fn get_relative_date_info_from(date_str: &str, today: NaiveDate) -> RelativeDateInfo {
    let Some(target) = parse_date(date_str) else {
        return RelativeDateInfo {
            text: "Sans date".to_string(),
            is_overdue: false,
            is_today: false,
            diff_days: None,
        };
    };

    let diff = (target - today).num_days();
    let (text, is_overdue, is_today) = match diff {
        0 => ("Aujourd'hui".to_string(), false, true),
        1 => ("Demain".to_string(), false, false),
        2 => ("Après-demain".to_string(), false, false),
        d if d < 0 => (format!("En retard ({} j)", d.abs()), true, false),
        d => (format!("Dans {d} jours"), false, false),
    };

    RelativeDateInfo {
        text,
        is_overdue,
        is_today,
        diff_days: Some(diff),
    }
}

pub fn french_weekday_name(weekday: chrono::Weekday) -> &'static str {
    match weekday {
        chrono::Weekday::Mon => "Lundi",
        chrono::Weekday::Tue => "Mardi",
        chrono::Weekday::Wed => "Mercredi",
        chrono::Weekday::Thu => "Jeudi",
        chrono::Weekday::Fri => "Vendredi",
        chrono::Weekday::Sat => "Samedi",
        chrono::Weekday::Sun => "Dimanche",
    }
}

pub fn french_month_name(month: u32) -> &'static str {
    match month {
        1 => "janvier",
        2 => "février",
        3 => "mars",
        4 => "avril",
        5 => "mai",
        6 => "juin",
        7 => "juillet",
        8 => "août",
        9 => "septembre",
        10 => "octobre",
        11 => "novembre",
        12 => "décembre",
        _ => "",
    }
}

pub fn french_short_month_name(month: u32) -> &'static str {
    match month {
        1 => "janv.",
        2 => "févr.",
        3 => "mars",
        4 => "avr.",
        5 => "mai",
        6 => "juin",
        7 => "juil.",
        8 => "août",
        9 => "sept.",
        10 => "oct.",
        11 => "nov.",
        12 => "déc.",
        _ => "",
    }
}

pub fn today_french_full() -> String {
    let now = Local::now().date_naive();
    format!(
        "{} {} {} {}",
        french_weekday_name(now.weekday()),
        now.day(),
        french_month_name(now.month()),
        now.year()
    )
}

pub fn today_french_weekday() -> &'static str {
    french_weekday_name(Local::now().date_naive().weekday())
}

pub fn format_iso_date_short_fr(iso_str: &str) -> String {
    let date_part = iso_str.split('T').next().unwrap_or(iso_str);
    if let Some(d) = parse_date(date_part) {
        format!("{} {} {}", d.day(), french_short_month_name(d.month()), d.year())
    } else {
        iso_str.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relative_dates() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        assert_eq!(
            get_relative_date_info_from("2026-12-12", today).text,
            "Aujourd'hui"
        );
        assert!(get_relative_date_info_from("2026-12-12", today).is_today);
        assert_eq!(
            get_relative_date_info_from("2026-12-13", today).text,
            "Demain"
        );
        assert_eq!(
            get_relative_date_info_from("2026-12-14", today).text,
            "Après-demain"
        );
        let overdue = get_relative_date_info_from("2026-12-10", today);
        assert!(overdue.is_overdue);
        assert_eq!(overdue.text, "En retard (2 j)");
        assert_eq!(
            get_relative_date_info_from("2026-12-17", today).text,
            "Dans 5 jours"
        );
    }

    #[test]
    fn task_date_input_accepts_french_dates_and_keeps_storage_format() {
        assert_eq!(
            normalize_task_date_input("19/12/2026").unwrap(),
            "2026-12-19"
        );
        assert_eq!(
            normalize_task_date_input("2026-12-19").unwrap(),
            "2026-12-19"
        );
        assert_eq!(normalize_task_date_input("").unwrap(), "");
        assert!(normalize_task_date_input("32/13/2026").is_err());
        assert_eq!(format_task_date_input("2026-12-19"), "19/12/2026");
    }
}
