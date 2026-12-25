use crate::id2_runs::{H, Ill, SEAT, confirm, ill};
use psm_core::{
    domain::dimension_guide::{GuideLine, GuideLineSpec},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::illustrator::place;
use serde_json::json;
use std::sync::{Arc, Mutex};
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged(f: impl FnOnce()) -> String {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(lines.0.lock().unwrap().clone()).unwrap()
}
fn spec(value: serde_json::Value) -> GuideLineSpec {
    serde_json::from_value(value).unwrap()
}
fn gap(placement: Option<&str>, height: Option<f64>) -> GuideLineSpec {
    let mut v = json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0});
    if let Some(p) = placement {
        v["placement"] = json!(p);
    }
    if let Some(h) = height {
        v["across_height"] = json!(h);
    }
    spec(v)
}
fn line(spec: GuideLineSpec) -> GuideLine {
    GuideLine {
        id: 7,
        view_id: 3,
        dimension_id: 2,
        position: 0,
        spec,
    }
}
#[test]
fn cr36_c8a_engine_gets_resolved_placement() {
    use psm_research::illustrate::lines::LinePlacement;
    let cases = [
        (gap(None, None), LinePlacement::Across, 0.5),
        (gap(Some("outside"), None), LinePlacement::Outside, 0.5),
        (gap(None, Some(0.3)), LinePlacement::Across, 0.3),
    ];
    for (s, p, h) in cases {
        let engine = place::line_spec(&line(s));
        assert_eq!(engine.placement, p);
        assert_eq!(engine.across_height, h);
    }
}
#[test]
fn cr36_c8b_old_snapshot_keeps_stored_shape() {
    let s = gap(None, None);
    let current = place::lines_snapshot(&[line(s)]);
    assert_eq!(
        current,
        "[{\"dimension_id\":2,\"line_id\":7,\"spec\":{\"at\":0.1,\"direction\":\"straight\",\"flip\":false,\"pick\":\"outermost\",\"row\":0,\"rule\":\"gap\",\"side\":\"bottom\"}}]"
    );
    assert!(!current.contains("placement"));
    assert!(!current.contains("across_height"));
    assert!(!current.contains("sum_of"));
}
fn drawn() -> (Ill, i64) {
    let s = ill();
    let g = DimensionGuideService::new(s.h.app.store());
    let height = g
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == crate::id2_runs::H)
        .unwrap()
        .id;
    g.line_set(s.front, height, gap(None, None)).unwrap();
    s.styled(1, "sideboard_front");
    s.draw();
    (s, height)
}
fn calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}
fn changed(s: &Ill, height: i64, spec: GuideLineSpec) {
    let before = s.view(s.front);
    s.h.service.illustration_approve(before.id).unwrap();
    let approved = s.view(s.front);
    assert!(approved.approved);
    let before_calls = calls(s);
    let runs = s.runs().len();
    let log = logged(|| {
        DimensionGuideService::new(s.h.app.store())
            .line_set(s.front, height, spec)
            .unwrap();
        s.h.service.illustrator_noted(s.h.session_id);
        s.h.tick(1_100);
    });
    let after = s.view(s.front);
    assert_ne!(after.webp_sha, approved.webp_sha);
    assert!(after.approved);
    assert_eq!(s.runs().len(), runs);
    assert_eq!(calls(s), before_calls);
    assert_eq!(
        log.lines()
            .filter(|l| l.contains(&format!(
                "illustrator.redrawn illustration={} reason=lines calls=0",
                before.id
            )))
            .count(),
        1,
        "{log}"
    );
}
#[test]
fn cr36_c9a_placement_change_redraws() {
    let (s, h) = drawn();
    changed(&s, h, gap(Some("outside"), None));
}
#[test]
fn cr36_c9b_height_change_redraws() {
    let (s, h) = drawn();
    changed(&s, h, gap(None, Some(0.3)));
}

fn with_sum(width: Option<&str>, ext: Option<&[&str]>, members: Option<Vec<&str>>) -> (Ill, i64) {
    use crate::{
        cr34_lengths::{MW, dimension_of, guides, put_json},
        cr34_parts::{DRAWING, MX, parts, tables_undrawn},
    };
    let entries = ext.map(|v| json!(v)).unwrap_or(json!([]));
    let s = tables_undrawn(entries, false, Some(parts(2)));
    match width {
        Some(w) => put_json(&s, MW, json!(w)),
        None => {
            clear(&s, MW);
            // DS6 (MC-DI12): the width is no size of this view, only a line without a value.
            confirm(&guides(&s), s.front, &[SEAT], &[H]);
        }
    };
    if ext.is_none() {
        clear(&s, MX)
    }
    let members = members.unwrap_or(vec![MW, MX]);
    let ids = members
        .iter()
        .map(|k| dimension_of(&s, k))
        .collect::<Vec<_>>();
    let g = guides(&s).line_sum_add(s.front, &ids).unwrap();
    let slot = g
        .lines
        .iter()
        .find(|l| l.view_id == s.front && l.spec.is_sum())
        .unwrap()
        .dimension_id;
    s.styled(1, DRAWING);
    s.draw();
    (s, slot)
}
fn clear(s: &Ill, key: &str) {
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![s.h.item_id, key],
        )
        .unwrap();
    });
}
fn sum_line(s: &Ill, slot: i64) -> Option<psm_research::illustrate::layer::DrawnLine> {
    use crate::{cr34_lengths::guides, cr34_parts::drawn};
    let id = guides(s)
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.dimension_id == slot)?
        .id;
    drawn(s).into_iter().find(|l| l.spec.id == id.to_string())
}
fn card(s: &Ill) -> psm_research::illustrator::api::IllustrationCard {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == s.front)
        .unwrap()
}
#[test]
fn cr36_c11a_width_plus_extensions() {
    let (s, slot) = with_sum(Some("126.8"), Some(&["47.5", "47.5"]), None);
    let lines = crate::cr34_parts::drawn(&s);
    let labels = lines
        .iter()
        .filter_map(|l| l.label.as_deref())
        .collect::<Vec<_>>();
    assert!(labels.contains(&"126.8 cm"));
    assert_eq!(labels.iter().filter(|l| **l == "47.5 cm").count(), 2);
    assert_eq!(
        sum_line(&s, slot).unwrap().label.as_deref(),
        Some("221.8 cm")
    );
}
#[test]
fn cr36_c11b_dimension_member_converts_inches() {
    use crate::cr34_lengths::put_json;
    let (s, slot) = with_sum(
        Some("126.8"),
        Some(&["47.5", "47.5"]),
        Some(vec![crate::id2_runs::H, crate::cr34_lengths::MW]),
    );
    put_json(
        &s,
        crate::id2_runs::H,
        json!({"value":"10","unit":"INCHES"}),
    );
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(
        sum_line(&s, slot).unwrap().label.as_deref(),
        Some("152.2 cm")
    );
}
#[test]
fn cr36_c11c_unknown_unit_has_no_number() {
    use crate::cr34_lengths::put_json;
    let (s, slot) = with_sum(
        Some("126.8"),
        Some(&["47.5", "47.5"]),
        Some(vec![crate::id2_runs::H, crate::cr34_lengths::MW]),
    );
    // DS6 (MC-DI12): the height is no size of this view, so its unknown unit does not make it wait.
    let guides = crate::cr34_lengths::guides(&s);
    confirm(&guides, s.front, &[crate::cr34_lengths::MW], &[SEAT]);
    put_json(&s, crate::id2_runs::H, json!({"value":"10","unit":"FEET"}));
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(sum_line(&s, slot).unwrap().label, None);
    assert_eq!(s.view(s.front).reason.as_deref(), Some("unknown unit"));
}
#[test]
fn cr36_c11d_missing_width_names_it() {
    let (s, slot) = with_sum(None, Some(&["47.5", "47.5"]), None);
    assert!(sum_line(&s, slot).is_none());
    assert_eq!(
        card(&s).captions,
        [
            "Extensions: 47.5 cm, 47.5 cm",
            "Width + Extensions: Width has no value"
        ]
    );
}
#[test]
fn cr36_c11e_two_missing_members_named() {
    let (s, slot) = with_sum(None, None, None);
    assert!(sum_line(&s, slot).is_none());
    assert_eq!(
        card(&s).captions,
        ["Width + Extensions: Width and Extensions have no value"]
    );
}
#[test]
fn cr36_c12a_width_change_redraws_sum() {
    use crate::{
        cr34_lengths::{MW, put_json},
        cr34_parts::{all_calls, logged, value_event},
    };
    let (s, slot) = with_sum(Some("126.8"), Some(&["47.5", "47.5"]), None);
    let row = s.view(s.front);
    s.h.service.illustration_approve(row.id).unwrap();
    let runs = s.runs().len();
    let calls = all_calls(&s);
    let log = logged(|| {
        put_json(&s, MW, json!("130"));
        value_event(&s);
    });
    assert_eq!(sum_line(&s, slot).unwrap().label.as_deref(), Some("225 cm"));
    assert!(s.view(s.front).approved);
    assert_eq!(s.runs().len(), runs);
    assert_eq!(all_calls(&s), calls);
    assert_eq!(
        log.lines()
            .filter(|l| l.contains(&format!(
                "illustrator.redrawn illustration={} reason=values calls=0",
                row.id
            )))
            .count(),
        1
    );
}
#[test]
fn cr36_c12b_list_entry_change_redraws_sum() {
    use crate::{
        cr34_lengths::put_json,
        cr34_parts::{MX, all_calls, value_event},
    };
    let (s, slot) = with_sum(Some("126.8"), Some(&["47.5", "47.5"]), None);
    let runs = s.runs().len();
    let calls = all_calls(&s);
    put_json(&s, MX, json!(["47.5", "50"]));
    value_event(&s);
    assert_eq!(
        sum_line(&s, slot).unwrap().label.as_deref(),
        Some("224.3 cm")
    );
    assert_eq!(s.runs().len(), runs);
    assert_eq!(all_calls(&s), calls);
}
#[test]
fn cr36_c12c_field_change_rekeys_sum_view() {
    use crate::{
        cr34_lengths::{MW, decimal, dimension_of, guides, put_json, with_definitions},
        cr34_parts::{all_calls, value_event},
    };
    use psm_core::domain::attribute::CoreType;
    let (s, slot) = with_sum(Some("126.8"), Some(&["47.5", "47.5"]), None);
    let before = s.view(s.front).webp_sha;
    let calls = all_calls(&s);
    with_definitions(
        &s,
        vec![
            decimal(MW, "Width", CoreType::Decimal),
            decimal("measurements.width_2", "Width 2", CoreType::Decimal),
            decimal(crate::cr34_parts::MX, "Extensions", CoreType::DecimalList),
        ],
    );
    put_json(&s, "measurements.width_2", json!("126.8"));
    guides(&s)
        .dimension_field(dimension_of(&s, MW), "measurements.width_2")
        .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).webp_sha, before);
    put_json(&s, "measurements.width_2", json!("130"));
    value_event(&s);
    assert_eq!(sum_line(&s, slot).unwrap().label.as_deref(), Some("225 cm"));
    assert_eq!(all_calls(&s), calls);
}
#[test]
fn cr36_c13a_sum_name_in_place_points() {
    let (s, slot) = with_sum(Some("126.8"), Some(&["47.5", "47.5"]), None);
    let sum = crate::cr34_lengths::guides(&s)
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.dimension_id == slot)
        .unwrap();
    let placed =
        s.h.service
            .illustration_points_get(s.view(s.front).id)
            .unwrap();
    assert_eq!(
        placed
            .lines
            .iter()
            .find(|l| l.line_id == sum.id)
            .unwrap()
            .name,
        "Width + Extensions"
    );
}
#[test]
fn cr36_c13b_unplaced_sum_name() {
    use crate::{
        cr34_lengths::{MW, dimension_of, guides},
        cr34_parts::{DRAWING, parts, tables_undrawn},
    };
    let s = tables_undrawn(json!(["47.5", "47.5"]), false, Some(parts(2)));
    let g = guides(&s)
        .line_sum_add(
            s.front,
            &[dimension_of(&s, MW), dimension_of(&s, crate::id2_runs::H)],
        )
        .unwrap();
    let sum = g.lines.iter().find(|l| l.spec.is_sum()).unwrap();
    let slot = sum.dimension_id;
    let spec=serde_json::from_value(json!({"rule":"spots","a":{"spot":"left end of the top"},"b":"floor","side":"left","row":0,"sum_of":sum.spec.sum_of})).unwrap();
    guides(&s).line_set(s.front, slot, spec).unwrap();
    s.styled(1, DRAWING);
    s.draw();
    assert!(card(&s).unplaced.contains(&"Width + Height".to_string()));
}

// ---- CR36·U5 (C20–C21): the one recompose of unpublished drawings (LA6 (f)-(h)) ----------------

mod recompose {
    use crate::{
        cr34_lengths::{guides, put_json},
        cr34_parts::{MX, all_calls, drawn, labels, line_of, logged, parts, tables, value_event},
        id2_runs::{Ill, TYPE},
    };
    use psm_core::{
        domain::illustration::IllustrationState, mechanisms::dimension_guide::SUM_SLOT_BASE,
    };
    use psm_research::illustrator::place;
    use rusqlite::params;
    use serde_json::json;

    fn publish(s: &Ill) {
        let (session, now) = (s.h.session_id, s.h.now());
        s.h.query(|c| {
            c.execute(
                "UPDATE sessions SET published_at=?2, published_seq=change_seq WHERE id=?1",
                params![session, now],
            )
            .unwrap()
        });
    }
    fn seq(s: &Ill) -> (i64, i64) {
        let session = s.h.app.store().session(s.h.session_id).unwrap().session;
        (session.change_seq, session.published_seq)
    }
    fn changes_past(s: &Ill, from: i64) -> Vec<String> {
        s.h.query(|c| {
            c.prepare(
                "SELECT kind FROM session_changes WHERE session_id=?1 AND seq>?2 ORDER BY seq",
            )
            .unwrap()
            .query_map(params![s.h.session_id, from], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
        })
    }
    fn all_changes(s: &Ill) -> i64 {
        s.h.query(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM session_changes WHERE session_id=?1",
                [s.h.session_id],
                |r| r.get(0),
            )
            .unwrap()
        })
    }
    fn layout_version(s: &Ill) -> Option<i64> {
        let (session, view) = (s.h.session_id, s.front);
        s.h.query(|c| place::stored_layout_version(c, session, view).unwrap())
    }
    /// "Composed before CR36": the row's layout version back to 0, no sheet key (DS7: NULL says
    /// "never on the sheet", which is what asks for the recomposition), and its WebP one the old layout
    /// made (the fixture's drawing is composed by today's engine, so a stand-in file of other bytes
    /// takes the old WebP's place; a recompose then shows as a new `webp_sha`).
    fn old_layout(s: &Ill) {
        let (session, view) = (s.h.session_id, s.front);
        let old = psm_research::illustrator::files::IllustrationFiles::new(&s.h.app.app.paths.root)
            .put_webp(b"a WebP composed in the layout before CR36")
            .unwrap();
        s.h.query(|c| {
            c.execute(
                "UPDATE illustrations SET layout_version=0, webp_sha=?3, file_format='webp', sheet_key=NULL WHERE session_id=?1 AND view_id=?2",
                params![session, view, old],
            )
            .unwrap()
        });
    }
    /// "Before the update": Extensions' Front line shows its total and the switch's flag is gone.
    fn old_total(s: &Ill) {
        let l = line_of(s, MX);
        s.h.query(|c| {
            c.execute(
                "UPDATE dimension_guide_lines SET spec=json_set(spec,'$.total',json('true')) WHERE id=?1",
                [l],
            )
            .unwrap();
            c.execute("DELETE FROM settings WHERE key='guide_lines_e19'", [])
                .unwrap()
        });
    }
    /// Front delivered from `tables(["42","50"])` and approved.
    fn delivered() -> Ill {
        let s = tables(json!(["42", "50"]), false, Some(parts(2)));
        let row = s.view(s.front);
        s.h.service.illustration_approve(row.id).unwrap();
        assert!(s.view(s.front).approved);
        s
    }
    fn sum_drawn(s: &Ill) -> Option<psm_research::illustrate::layer::DrawnLine> {
        let id = guides(s)
            .get(TYPE)
            .unwrap()
            .lines
            .into_iter()
            .find(|l| l.view_id == s.front && l.dimension_id >= SUM_SLOT_BASE)?
            .id;
        drawn(s).into_iter().find(|l| l.spec.id == id.to_string())
    }

    #[test]
    fn cr36_c20a_an_unpublished_drawing_is_recomposed_once_with_no_call() {
        let mut s = delivered();
        old_layout(&s);
        let row = s.view(s.front);
        let (calls, runs, changes, (change_seq, _)) =
            (all_calls(&s), s.runs().len(), all_changes(&s), seq(&s));
        let log = logged(|| {
            s.h.restart();
            s.h.tick(1_100);
        });
        let after = s.view(s.front);
        assert_ne!(after.webp_sha, row.webp_sha);
        assert!(after.approved);
        assert_eq!(after.state, IllustrationState::ToCheck);
        assert_eq!(s.runs().len(), runs);
        assert_eq!(all_calls(&s), calls);
        assert_eq!(all_changes(&s), changes);
        assert_eq!(seq(&s).0, change_seq);
        assert_eq!(
            log.matches(&format!(
                "illustrator.redrawn illustration={} reason=layout calls=0",
                row.id
            ))
            .count(),
            1,
            "{log}"
        );
        assert_eq!(layout_version(&s), Some(place::LAYOUT_VERSION));
        const { assert!(place::LAYOUT_VERSION >= 1) };
    }

    #[test]
    fn cr36_c20b_a_published_drawing_is_kept() {
        let mut s = delivered();
        publish(&s);
        old_layout(&s);
        let row = s.view(s.front);
        let published_seq = seq(&s).1;
        s.h.restart();
        s.h.tick(1_100);
        s.h.tick(1_100);
        assert_eq!(s.view(s.front).webp_sha, row.webp_sha);
        assert!(changes_past(&s, published_seq).is_empty());
    }

    #[test]
    fn cr36_c20c_idempotent() {
        let mut s = delivered();
        old_layout(&s);
        s.h.restart();
        s.h.tick(1_100);
        let sha = s.view(s.front).webp_sha;
        let log = logged(|| {
            s.h.restart();
            s.h.tick(1_100);
            s.h.tick(1_100);
        });
        assert_eq!(s.view(s.front).webp_sha, sha);
        assert!(!log.contains("reason=layout"), "{log}");
    }

    #[test]
    fn cr36_c21a_a_converted_total_is_drawn_as_a_sum_with_no_call() {
        let mut s = delivered();
        old_total(&s);
        old_layout(&s);
        let (calls, runs, changes) = (all_calls(&s), s.runs().len(), all_changes(&s));
        s.h.restart();
        s.h.tick(1_100);
        let all = drawn(&s);
        let text = labels(&all);
        for label in ["42 cm", "50 cm", "92 cm"] {
            assert!(text.contains(&label.to_string()), "{text:?}");
        }
        let sum = sum_drawn(&s).expect("the new sum line is drawn");
        assert_eq!(sum.label.as_deref(), Some("92 cm"));
        let ext = line_of(&s, MX).to_string();
        let segment = all
            .iter()
            .find(|l| l.group.as_deref() == Some(ext.as_str()))
            .unwrap();
        assert!(sum.spec.row > segment.spec.row);
        assert!(s.view(s.front).approved);
        assert_eq!(s.runs().len(), runs);
        assert_eq!(all_calls(&s), calls);
        assert_eq!(all_changes(&s), changes);
    }

    #[test]
    fn cr36_c21b_a_published_converted_view_then_a_value_change() {
        let mut s = delivered();
        publish(&s);
        old_total(&s);
        old_layout(&s);
        let row = s.view(s.front);
        let calls = all_calls(&s);
        let published_seq = seq(&s).1;
        s.h.restart();
        s.h.tick(1_100);
        assert_eq!(s.view(s.front).webp_sha, row.webp_sha);
        put_json(&s, MX, json!(["45", "50"]));
        value_event(&s);
        assert!(labels(&drawn(&s)).contains(&"95 cm".to_string()));
        assert_eq!(sum_drawn(&s).unwrap().label.as_deref(), Some("95 cm"));
        assert_eq!(all_calls(&s), calls);
        assert_eq!(changes_past(&s, published_seq), ["drawing_redrawn"]);
    }
}
