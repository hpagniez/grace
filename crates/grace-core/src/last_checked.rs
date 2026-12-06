//! `lastChecked.ts`: `Last checked 2 minutes ago` for the time of the last successful check (app updates R2.6), in
//! the words `Intl.RelativeTimeFormat("en", { numeric: "auto" })` gives. Worked out when the section is drawn for
//! another reason, never by a timer (ADR 0030).
use chrono::DateTime;

/// `Last checked …` for the RFC 3339 time `iso` (what `toISOString()` writes) at `now`, in milliseconds since the
/// epoch; "" before the first check or for a time that is not a date.
pub fn last_checked_text(iso: Option<&str>, now: i64) -> String {
    let Some(then) = iso.and_then(|s| DateTime::parse_from_rfc3339(s).ok()) else {
        return String::new();
    };
    let minutes = ((now - then.timestamp_millis()) / 60_000).max(0);
    let plural = |n: i64, unit: &str| format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
    let ago = if minutes < 1 {
        "this minute".to_string()
    } else if minutes < 60 {
        plural(minutes, "minute")
    } else if minutes < 1440 {
        plural(minutes / 60, "hour")
    } else if minutes < 2880 {
        "yesterday".to_string()
    } else {
        plural(minutes / 1440, "day")
    };
    format!("Last checked {ago}")
}

/// `YYYY-MM-DD`, the local date of an RFC 3339 time (`SwitchDialog.tsx`'s `localDate`); "" for a time that is not one.
pub fn local_date(iso: &str) -> String {
    DateTime::parse_from_rfc3339(iso).map_or_else(
        |_| String::new(),
        |t| t.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string(),
    )
}

#[cfg(test)]
mod tests;
