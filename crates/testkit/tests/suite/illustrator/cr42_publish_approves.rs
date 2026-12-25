//! CR42 publish approval at the store and wired publish boundaries.
use super::id4_publish::{front_side_preview, setup, three_views};
use psm_core::{
    Error,
    domain::attribute::Provenance,
    domain::publish::{FrozenIllustration, ShownSuggestions},
};
use rusqlite::Connection;
use serde_json::json;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged(f: impl FnOnce()) -> String {
    let output = LogBytes::default();
    let buffer = output.0.clone();
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
}

/// `by(p, i)`: view `i`'s (approved, approved_by, changed_at).
pub(super) fn by(p: &super::id4_publish::Pub, i: usize) -> (bool, Option<String>, i64) {
    Connection::open(p.a.app.paths.db()).unwrap().query_row(
        "SELECT approved,approved_by,changed_at FROM illustrations WHERE session_id=?1 AND view_id=?2",
        [p.session, p.views[i]],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    ).unwrap()
}
/// Every stored column of view `i`'s row, as text.
fn whole_row(p: &super::id4_publish::Pub, i: usize) -> Vec<Option<String>> {
    let conn = Connection::open(p.a.app.paths.db()).unwrap();
    let mut stmt = conn
        .prepare("SELECT * FROM illustrations WHERE session_id=?1 AND view_id=?2")
        .unwrap();
    let n = stmt.column_count();
    stmt.query_row([p.session, p.views[i]], |r| {
        (0..n)
            .map(|c| {
                r.get_ref(c).map(|v| match v {
                    rusqlite::types::ValueRef::Null => None,
                    rusqlite::types::ValueRef::Integer(n) => Some(n.to_string()),
                    rusqlite::types::ValueRef::Real(f) => Some(f.to_string()),
                    rusqlite::types::ValueRef::Text(t) | rusqlite::types::ValueRef::Blob(t) => {
                        Some(String::from_utf8_lossy(t).into_owned())
                    }
                })
            })
            .collect()
    })
    .unwrap()
}
fn state(p: &super::id4_publish::Pub, i: usize, state: &str) {
    Connection::open(p.a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE illustrations SET state=?3 WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![p.session, p.views[i], state],
        )
        .unwrap();
}
fn counts(p: &super::id4_publish::Pub) -> (usize, usize, usize, usize) {
    let item = p.preview();
    (
        item.drawings_sent,
        item.drawings_approved_now,
        item.drawings_flagged_now,
        item.drawings_not_ready,
    )
}

#[test]
fn cr42_c2c_not_ready_removed_and_waiting() {
    let p = setup(&["Front", "Side", "Back", "Top"], true);
    for n in 1..=3 {
        p.draw(n, "sideboard_front", "sideboard_front", "sideboard_front");
    }
    state(&p, 1, "needs_points");
    p.api().remove(p.id(2)).unwrap();
    assert_eq!(counts(&p), (1, 1, 0, 1));
    p.confirm();
    assert_eq!(
        p.latest().frozen_illustrations,
        [FrozenIllustration {
            illustration_id: p.id(0),
            webp_sha: p.webp_sha(0),
            format: psm_core::domain::illustration::DeliveredFormat::Png,
        }]
    );
    assert_eq!(
        (by(&p, 0).0, by(&p, 0).1.as_deref()),
        (true, Some("publish"))
    );
    assert!(!by(&p, 1).0);
    assert!(!by(&p, 2).0);
}

#[test]
fn cr42_c3a_confirmation_approves_only_side() {
    let p = three_views();
    let before = p.a.events.0.lock().unwrap().len();
    let log = logged(|| p.confirm());
    assert_eq!(
        p.latest().frozen_illustrations,
        (0..3)
            .map(|i| FrozenIllustration {
                illustration_id: p.id(i),
                webp_sha: p.webp_sha(i),
                format: psm_core::domain::illustration::DeliveredFormat::Png,
            })
            .collect::<Vec<_>>()
    );
    assert_eq!((by(&p, 0).0, by(&p, 0).1.as_deref()), (true, Some("hand")));
    assert_eq!(
        (by(&p, 1).0, by(&p, 1).1.as_deref()),
        (true, Some("publish"))
    );
    assert_eq!((by(&p, 2).0, by(&p, 2).1.as_deref()), (true, Some("hand")));
    assert!(
        log.contains(&format!(
            "publish.drawings_approved session={} approved=1 flagged=1",
            p.session
        )),
        "{log}"
    );
    assert!(card(&p, 1).approved);
    assert!(p.a.events.0.lock().unwrap()[before..].iter().any(|e| matches!(e, psm_core::events::AppEvent::IllustrationsChanged { session_id } if *session_id == p.session)));
}

#[test]
fn cr42_c3b_approval_setting_off_still_approves() {
    let p = setup(&["Front"], false);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    let log = logged(|| p.confirm());
    assert_eq!(
        (by(&p, 0).0, by(&p, 0).1.as_deref()),
        (true, Some("publish"))
    );
    assert_eq!(
        p.latest().frozen_illustrations,
        [FrozenIllustration {
            illustration_id: p.id(0),
            webp_sha: p.webp_sha(0),
            format: psm_core::domain::illustration::DeliveredFormat::Png,
        }]
    );
    assert!(
        log.contains(&format!(
            "publish.drawings_approved session={} approved=1 flagged=0",
            p.session
        )),
        "{log}"
    );
}

#[test]
fn cr42_c3d_refused_confirmation_writes_no_approval() {
    let p = front_side_preview(true);
    let mut result = None;
    let log = logged(|| {
        result = Some(p.a.app.publish.as_ref().unwrap().confirm(
            &[p.session],
            "Publish images",
            &[ShownSuggestions {
                session_id: p.session,
                n_withheld: 1,
                conflict_keys: vec![],
            }],
        ));
    });
    assert!(matches!(result, Some(Err(Error::SuggestionsChanged))));
    assert!(!by(&p, 0).0);
    assert!(!by(&p, 1).0);
    let count: i64 = Connection::open(p.a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM publish_items WHERE session_id=?1",
            [p.session],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
    assert!(!log.contains("publish.drawings_approved"), "{log}");
}

#[test]
fn cr42_c4a_c4b_store_rechecks_and_writes_only_kept() {
    let p = setup(&["A", "B", "C", "D"], true);
    for n in 1..=4 {
        p.draw(n, "sideboard_front", "sideboard_front", "sideboard_front");
    }
    state(&p, 1, "needs_check");
    p.api().approve(p.id(1)).unwrap();
    state(&p, 3, "out_of_date");
    let before_b = by(&p, 1).2;
    let before_c = whole_row(&p, 2);
    let before_d = whole_row(&p, 3);
    let sent = (0..4)
        .map(|i| FrozenIllustration {
            illustration_id: p.id(i),
            webp_sha: if i == 2 { "old".into() } else { p.webp_sha(i) },
            format: psm_core::domain::illustration::DeliveredFormat::Png,
        })
        .chain([FrozenIllustration {
            illustration_id: i64::MAX,
            webp_sha: "missing".into(),
            format: psm_core::domain::illustration::DeliveredFormat::Png,
        }])
        .collect::<Vec<_>>();
    let mut result = None;
    p.a.store()
        .transaction(&mut |tx| {
            result = Some(tx.illustrations_approve_for_publish(&sent, 77)?);
            Ok(())
        })
        .unwrap();
    let result = result.unwrap();
    assert_eq!(result.kept, sent[..2]);
    assert_eq!(result.approved_now, [p.id(0)]);
    assert_eq!(result.flagged_now, 0);
    assert_eq!(by(&p, 0), (true, Some("publish".into()), 77));
    assert_eq!(by(&p, 1), (true, Some("hand".into()), before_b));
    assert!(!by(&p, 2).0 && !by(&p, 3).0);
    assert_eq!(whole_row(&p, 2), before_c);
    assert_eq!(whole_row(&p, 3), before_d);
}

#[test]
fn cr42_c4c_store_approval_rolls_back_with_caller() {
    let p = setup(&["Front"], true);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    let sent = [FrozenIllustration {
        illustration_id: p.id(0),
        webp_sha: p.webp_sha(0),
        format: psm_core::domain::illustration::DeliveredFormat::Png,
    }];
    let result = p.a.store().transaction(&mut |tx| {
        tx.illustrations_approve_for_publish(&sent, 77)?;
        Err(Error::InvalidData("stop".into()))
    });
    assert!(result.is_err());
    assert!(!by(&p, 0).0);
    assert_eq!(by(&p, 0).1, None);
}

#[test]
fn cr42_c6e_publish_makes_no_research_call() {
    let p = three_views();
    let count = |sql: &str| -> i64 {
        Connection::open(p.a.app.paths.db())
            .unwrap()
            .query_row(sql, [], |r| r.get(0))
            .unwrap()
    };
    let calls = "SELECT COUNT(*) FROM research_calls";
    let runs = "SELECT COUNT(*) FROM research_runs WHERE trigger='illustrate'";
    let (calls_before, runs_before) = (count(calls), count(runs));
    p.publish();
    assert_eq!((count(calls), count(runs)), (calls_before, runs_before));
}

fn card(p: &super::id4_publish::Pub, i: usize) -> psm_research::illustrator::api::IllustrationCard {
    p.api()
        .list(p.session)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == p.views[i])
        .unwrap()
}

#[test]
fn cr42_c8a_card_reports_the_confirmation_approval() {
    let p = three_views();
    p.confirm();
    assert!(card(&p, 1).approved);
    assert!(card(&p, 1).approved_by_publish);
    for i in [0, 2] {
        assert!(card(&p, i).approved);
        assert!(!card(&p, i).approved_by_publish);
    }
}

#[test]
fn cr42_c8b_hand_approval_after_unapprove() {
    let p = three_views();
    p.confirm();
    p.api().unapprove(p.id(1)).unwrap();
    p.api().approve(p.id(1)).unwrap();
    assert!(card(&p, 1).approved);
    assert!(!card(&p, 1).approved_by_publish);
    assert_eq!(by(&p, 1).1.as_deref(), Some("hand"));
}

#[test]
fn cr42_c8c_no_call_redraw_preserves_approval_origin() {
    let p = three_views();
    p.confirm();
    let before = p.webp_sha(1);
    p.a.attributes(Some("shopify"))
        .set_value(
            p.item,
            "custom.height",
            json!({"value":"80","unit":"CENTIMETERS"}),
            Provenance::Human,
        )
        .unwrap();
    // DS7 re-derivation (MC-DI11): a session with a publish under way is left until that publish
    // ends; it was redrawn at once.
    p.research_tick(0);
    assert_eq!(p.webp_sha(1), before);
    p.drain();
    p.research_tick(0);
    assert_ne!(p.webp_sha(1), before);
    assert!(card(&p, 1).approved);
    assert!(card(&p, 1).approved_by_publish);
}
