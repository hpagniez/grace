//! `lastChecked.test.ts`, test for test.
use super::*;

const NOW: i64 = 1_793_275_200_000; // 2026-10-29T12:00:00Z
fn ago(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(NOW - ms)
        .unwrap()
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[test]
fn says_how_long_ago_the_last_successful_check_was() {
    assert_eq!(
        last_checked_text(Some(&ago(2 * 60_000)), NOW),
        "Last checked 2 minutes ago"
    );
    assert_eq!(
        last_checked_text(Some(&ago(3 * 3_600_000)), NOW),
        "Last checked 3 hours ago"
    );
    assert_eq!(
        last_checked_text(Some(&ago(2 * 86_400_000)), NOW),
        "Last checked 2 days ago"
    );
}

#[test]
fn uses_plain_words_where_english_has_them() {
    assert_eq!(last_checked_text(Some(&ago(86_400_000)), NOW), "Last checked yesterday");
    assert_eq!(last_checked_text(Some(&ago(10_000)), NOW), "Last checked this minute");
    // and the singular `Intl` writes
    assert_eq!(last_checked_text(Some(&ago(60_000)), NOW), "Last checked 1 minute ago");
    assert_eq!(last_checked_text(Some(&ago(3_600_000)), NOW), "Last checked 1 hour ago");
}

#[test]
fn never_says_the_future() {
    assert_eq!(
        last_checked_text(Some(&ago(-5 * 60_000)), NOW),
        "Last checked this minute"
    );
}

#[test]
fn says_nothing_before_a_first_successful_check() {
    assert_eq!(last_checked_text(None, NOW), "");
    assert_eq!(last_checked_text(Some("not a date"), NOW), "");
}

#[test]
fn local_date_is_the_local_day_of_the_time() {
    use chrono::TimeZone;
    // local noon, so the date is the same in every time zone
    let noon = chrono::Local
        .with_ymd_and_hms(2026, 10, 29, 12, 0, 0)
        .unwrap()
        .to_rfc3339();
    assert_eq!(local_date(&noon), "2026-10-29");
    assert_eq!(local_date("not a date"), "");
}
