//! CR34·U2: a decimal field in a Dimensions guide is a length in centimetres, and changing a
//! dimension's field never redraws a drawing by itself (`master_plan_corrections.md` §5 LC4 (e),
//! LC5; book `08D` §19 rules 1–2), through the research engine harness: rows CR34·C8, C11.

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance, Value},
        illustration::{Illustration, IllustrationState},
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    illustrator::place::{self, LineLabel},
    store as rstore,
};
use rusqlite::params;
use serde_json::{Value as Json, json};

use crate::id2_runs::{Ill, TYPE, W, definitions, ill};

/// The owner's width field: a decimal, in centimetres.
pub(crate) const MW: &str = "measurements.width";

/// The `illus` definitions plus `extra`.
pub(crate) fn with_definitions(s: &Ill, extra: Vec<Definition>) {
    let mut defs = definitions();
    defs.extend(extra);
    s.h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &defs))
        .unwrap();
}

pub(crate) fn decimal(key: &str, label: &str, core_type: CoreType) -> Definition {
    Definition {
        integration: "illus".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations: if core_type == CoreType::DecimalList {
            json!({"min": "0"})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

/// Stores `value` (canonical JSON) for the item's `key`.
pub(crate) fn put_json(s: &Ill, key: &str, value: Json) {
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: key.into(),
        value: value.to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
}

pub(crate) fn guides(s: &Ill) -> DimensionGuideService<'_> {
    DimensionGuideService::new(s.h.app.store())
}

/// The id of the guide's dimension showing `key`.
pub(crate) fn dimension_of(s: &Ill, key: &str) -> i64 {
    guides(s)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == key)
        .unwrap()
        .id
}

fn snapshot(s: &Ill, view: i64) -> Json {
    serde_json::from_str(&s.view(view).values_snapshot).unwrap()
}

fn geometry(s: &Ill, view: i64) -> Json {
    serde_json::from_str(&s.view(view).geometry).unwrap()
}

fn line_of(s: &Ill, dimension: i64, view: i64) -> i64 {
    guides(s)
        .get(TYPE)
        .unwrap()
        .lines
        .iter()
        .find(|l| l.dimension_id == dimension && l.view_id == view)
        .unwrap()
        .id
}

/// Front drawn with Width's field the decimal `measurements.width` = `cm`.
fn front_with_decimal_width(cm: &str) -> Ill {
    let s = ill();
    with_definitions(&s, vec![decimal(MW, "Width", CoreType::Decimal)]);
    guides(&s).dimension_field(dimension_of(&s, W), MW).unwrap();
    put_json(&s, MW, json!(cm));
    s.styled(1, "sideboard_front");
    s.draw();
    s
}

#[test]
fn cr34_c8a_a_decimal_width_is_drawn_in_centimetres() {
    let s = front_with_decimal_width("120");
    let front = s.view(s.front);
    assert_eq!(
        (front.state, front.reason.as_deref()),
        (IllustrationState::ToCheck, None)
    );
    let snap = snapshot(&s, s.front);
    assert_eq!(
        place::label_for(Some(&snap[MW]), &Json::Null),
        LineLabel::Label("120 cm".into())
    );
    let width_line = line_of(&s, dimension_of(&s, MW), s.front);
    let entry = &geometry(&s, s.front)[width_line.to_string()];
    assert!(
        entry["a"].is_array() && entry["b"].is_array(),
        "the width line is placed: {entry}"
    );
}

#[test]
fn cr34_c8b_a_decimal_is_rounded_to_one_decimal() {
    let s = front_with_decimal_width("45.55");
    let snap = snapshot(&s, s.front);
    assert_eq!(
        place::label_for(Some(&snap[MW]), &Json::Null),
        LineLabel::Label("45.6 cm".into())
    );
}

// ---- C11: a field change alone never redraws -------------------------------------------------

/// The parts of a drawing a field change must leave as they were.
fn kept(i: &Illustration) -> (Option<String>, IllustrationState, bool, String, String, i64) {
    (
        i.webp_sha.clone(),
        i.state,
        i.approved,
        i.geometry.clone(),
        i.human_points.clone(),
        i.changed_at,
    )
}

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

fn run_count(s: &Ill) -> usize {
    let item = s.h.item_id;
    s.h.query(|c| rstore::illustrate_runs_of_item(c, item).unwrap())
        .len()
}

fn all_calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}

fn changes_past_publish(s: &Ill) -> i64 {
    let session = s.h.session_id;
    s.h.query(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM session_changes WHERE session_id=?1 AND seq > (SELECT published_seq FROM sessions WHERE id=?1)",
            [session],
            |r| r.get(0),
        )
        .unwrap()
    })
}

/// Front delivered from the old Dimension width (120 cm) while `measurements.width` = "120".
fn delivered_with_both_widths() -> Ill {
    let s = ill();
    with_definitions(&s, vec![decimal(MW, "Width", CoreType::Decimal)]);
    put_json(&s, W, json!({"value": "120", "unit": "CENTIMETERS"}));
    put_json(&s, MW, json!("120"));
    s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    s
}

#[test]
fn cr34_c11a_the_field_change_alone_redraws_nothing() {
    let mut s = delivered_with_both_widths();
    publish(&s);
    let before = kept(&s.view(s.front));
    let (runs, calls) = (run_count(&s), all_calls(&s));
    guides(&s).dimension_field(dimension_of(&s, W), MW).unwrap();
    s.h.tick(1_100);
    s.h.tick(1_100);
    s.h.relaunch();
    s.h.tick(1_100);
    s.h.tick(1_100);
    assert_eq!(run_count(&s), runs, "no illustrate run");
    assert_eq!(all_calls(&s), calls, "no call");
    assert_eq!(kept(&s.view(s.front)), before);
    assert_eq!(changes_past_publish(&s), 0);
    assert_eq!(
        s.h.app.store().session(s.h.session_id).unwrap().changes,
        None
    );
}

#[test]
fn cr34_c11b_the_next_value_change_redraws_with_the_new_field() {
    let s = delivered_with_both_widths();
    guides(&s).dimension_field(dimension_of(&s, W), MW).unwrap();
    s.h.tick(1_100);
    let before = s.view(s.front).webp_sha.clone();
    let (runs, calls) = (run_count(&s), all_calls(&s));
    put_json(&s, MW, json!("121"));
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(run_count(&s), runs, "no new illustrate run");
    assert_eq!(all_calls(&s), calls, "no style, check or spots call");
    assert_ne!(s.view(s.front).webp_sha, before, "the WebP changed");
    let snap = snapshot(&s, s.front);
    assert_eq!(
        place::label_for(Some(&snap[MW]), &Json::Null),
        LineLabel::Label("121 cm".into())
    );
}
