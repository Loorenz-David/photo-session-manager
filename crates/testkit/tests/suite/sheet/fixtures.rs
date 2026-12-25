//! Shared by the suite's guide fixtures (master plan sheet §4.6).
use psm_core::{
    domain::dimension_guide::DrawnAt, services::dimension_guide::DimensionGuideService,
};
use psm_testkit::TestApp;

/// `horizontal` × `vertical` as the attribute keys of a view's size (08D §32B point 1).
pub(crate) fn drawn_at(horizontal: &[&str], vertical: &[&str]) -> DrawnAt {
    let keys = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
    DrawnAt {
        horizontal: keys(horizontal),
        vertical: keys(vertical),
    }
}

/// DS6: the size of a set's view (added by the set, or the set's own size of an Original view).
pub(crate) fn confirm_in_set(
    a: &TestApp,
    set: i64,
    view: i64,
    horizontal: &[&str],
    vertical: &[&str],
) {
    DimensionGuideService::new(a.store())
        .set_view_drawn_at_set(set, view, Some(drawn_at(horizontal, vertical)))
        .unwrap();
}

/// DS6: the view's size confirmed on the Original: a view without it is not set up and waits.
pub(crate) fn confirm(a: &TestApp, view: i64, horizontal: &[&str], vertical: &[&str]) {
    DimensionGuideService::new(a.store())
        .view_drawn_at_set(view, Some(drawn_at(horizontal, vertical)))
        .unwrap();
}

/// DS9: the publish just confirmed froze the files the session's illustrations name now. One
/// confirmed by this build puts the drawings on the sheet first (08D MC-DI13), so a test of a
/// publish from before the sheet confirms, sets its old files, and calls this.
pub(crate) fn frozen_as_they_are(a: &TestApp, session: i64) {
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let (publish, text): (i64, String) = conn
        .query_row(
            "SELECT id,frozen_illustrations FROM publish_items WHERE session_id=?1 \
             ORDER BY id DESC LIMIT 1",
            [session],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let mut frozen: serde_json::Value = serde_json::from_str(&text).unwrap();
    for entry in frozen.as_array_mut().unwrap() {
        let (sha, format): (String, String) = conn
            .query_row(
                "SELECT webp_sha,file_format FROM illustrations WHERE id=?1",
                [entry["illustration_id"].as_i64().unwrap()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        entry["webp_sha"] = sha.into();
        entry["format"] = format.into();
    }
    conn.execute(
        "UPDATE publish_items SET frozen_illustrations=?1 WHERE id=?2",
        rusqlite::params![frozen.to_string(), publish],
    )
    .unwrap();
}
