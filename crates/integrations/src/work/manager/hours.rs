//! Manager's always-awake hours, Europe/Stockholm (wake §1; MC-MG12 §6): Mon–Fri 07:00–20:00,
//! Sat–Sun 10:00–20:00 local. Computed in Stockholm's zone, whatever the Mac's zone is.
use chrono::{Datelike, NaiveDate, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Europe::Stockholm;
use psm_core::domain::work::AwakeHours;

/// The hour the awake window opens on `date` (local).
fn opening_hour(date: NaiveDate) -> u32 {
    match date.weekday() {
        Weekday::Sat | Weekday::Sun => 10,
        _ => 7,
    }
}

/// The instant (UTC ms) of `date`'s opening in Stockholm.
fn opening_ms(date: NaiveDate) -> i64 {
    let local = date
        .and_hms_opt(opening_hour(date), 0, 0)
        .expect("a whole hour is a valid time");
    // 07:00 and 10:00 never fall in a daylight-saving gap or fold (those are at 02:00–03:00).
    Stockholm
        .from_local_datetime(&local)
        .earliest()
        .map(|t| t.timestamp_millis())
        .unwrap_or_default()
}

/// Inside the hours, and the start of the current window (inside) or of the next one strictly
/// after `now_ms` (outside).
pub fn awake_hours(now_ms: i64) -> AwakeHours {
    let Some(utc) = Utc.timestamp_millis_opt(now_ms).single() else {
        return AwakeHours {
            inside: false,
            next_start_ms: now_ms,
        };
    };
    let now = utc.with_timezone(&Stockholm);
    let today = now.date_naive();
    let opens = opening_hour(today);
    let inside = now.hour() >= opens && now.hour() < 20;
    let next_start_ms = if inside || now.hour() < opens {
        opening_ms(today)
    } else {
        opening_ms(today.succ_opt().unwrap_or(today))
    };
    AwakeHours {
        inside,
        next_start_ms,
    }
}
