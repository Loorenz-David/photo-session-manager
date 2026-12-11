use chrono::{Datelike,TimeZone,Timelike,Utc,Weekday};
use chrono_tz::Europe::Stockholm;
use psm_core::domain::work::AwakeHours;

pub fn awake_hours(now_ms:i64)->AwakeHours {
 let now=Utc.timestamp_millis_opt(now_ms).single().expect("valid clock instant").with_timezone(&Stockholm);
 let start_hour=if matches!(now.weekday(),Weekday::Sat|Weekday::Sun){10}else{7};
 let inside=now.hour()>=start_hour&&now.hour()<20;
 let mut date=now.date_naive();
 if now.hour()>=start_hour { date=date.succ_opt().expect("next day"); }
 let hour=if matches!(date.weekday(),Weekday::Sat|Weekday::Sun){10}else{7};
 let start=Stockholm.from_local_datetime(&date.and_hms_opt(hour,0,0).expect("hour")).single().expect("civil start").timestamp_millis();
 AwakeHours{inside,next_start_ms:if inside {Stockholm.from_local_datetime(&now.date_naive().and_hms_opt(start_hour,0,0).expect("hour")).single().expect("civil start").timestamp_millis()} else {start}}
}
