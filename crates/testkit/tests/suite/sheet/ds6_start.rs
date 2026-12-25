//! DS6·C3(b) (book `08D` MC-DI12 "Start", M-DI14): a view that waits starts by itself, exactly one
//! run, whichever way its last value or its "Drawn at" is written. Each test writes through the
//! service or runtime the app's own screen or command uses, and lets only the app's runner turn.
//! The fixture is UCl's (item type "Chairs", Front on shot 1 drawn at width × height).

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance, Value},
        measuring::View,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_integrations::{item_pick, session_actions};
use psm_testkit::tape::TestTape;
use serde_json::{Value as Json, json};

use super::fixtures::{confirm, confirm_in_set};
use crate::illustrator::ucl_views::{FRONT, Fx, TYPE, fixture};

const W: &str = "custom.width";
const H: &str = "custom.height";
const D: &str = "custom.depth";
const LEAVES: &str = "custom.leaves";
const LEAF_COUNT: &str = "custom.leaf_count";

fn cm(value: &str) -> Json {
    json!({"value": value, "unit": "CENTIMETERS"})
}

/// The product form's save of one field.
fn save(f: &Fx, key: &str, value: Json) {
    f.s.a
        .attributes(Some("shopify"))
        .set_value(f.s.item, key, value, Provenance::Human)
        .unwrap();
}
fn clear(f: &Fx, key: &str) {
    f.s.a
        .attributes(Some("shopify"))
        .clear(f.s.item, key)
        .unwrap();
}

/// Adds a length field of the Chairs guide that the item has no value for, and answers its
/// dimension.
fn field(f: &Fx, key: &str, label: &str, core_type: CoreType) -> i64 {
    define(f, key, label, core_type);
    DimensionGuideService::new(f.s.a.store())
        .dimension_add(TYPE, key)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == key)
        .unwrap()
        .id
}
fn define(f: &Fx, key: &str, label: &str, core_type: CoreType) {
    let mut all: Vec<Definition> =
        f.s.a
            .attributes(Some("shopify"))
            .definitions(Some("shopify"))
            .unwrap()
            .into_iter()
            .filter(|d| d.integration == "shopify")
            .collect();
    all.push(Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations: if core_type == CoreType::Dimension {
            json!({"unit_lengths_dmm": {"CENTIMETERS": 100}, "unit_names": {"cm": "CENTIMETERS"}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    });
    f.s.a
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &all))
        .unwrap();
}

/// Front made to wait by `prepare`, its photo taken: nothing starts and nothing is paid.
fn waiting(prepare: impl FnOnce(&Fx)) -> Fx {
    let f = fixture(0);
    prepare(&f);
    f.s.styled(FRONT);
    f.shoot(1, FRONT);
    f.idle();
    assert_eq!(f.runs(), vec![], "it waits");
    assert_eq!(f.style_calls(), 0);
    f
}

/// The photo was drawn by exactly one run, which stays the only one.
fn started_once(f: &Fx) {
    f.idle();
    f.idle();
    let runs = f.runs();
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].state, "finished");
    assert_eq!(f.style_calls(), 1);
    assert_eq!(f.card(f.s.front).state, "to_check");
}

#[test]
fn ds6_c3b_product_form_saves_the_last_value() {
    let f = waiting(|f| clear(f, H));
    assert_eq!(f.card(f.s.front).reason.as_deref(), Some("Height"));
    save(&f, H, cm("80"));
    started_once(&f);
}

#[test]
fn ds6_c3b_measuring_reading_gives_the_last_value() {
    let f = waiting(|f| {
        field(f, "custom.tall", "Tall", CoreType::Decimal);
        confirm(&f.s.a, f.s.front, &[W], &["custom.tall"]);
    });
    let mut tape = TestTape::start(&f.s.a);
    f.s.a
        .store()
        .set_active_session_id(Some(f.s.session))
        .unwrap();
    let run = tape
        .runtime
        .open(View::Mac, f.s.session)
        .unwrap()
        .run
        .unwrap();
    let step = run
        .steps
        .iter()
        .position(|s| s.value.is_none())
        .expect("the empty field's step");
    tape.runtime
        .choose(run.run_id, u32::try_from(step).unwrap(), None)
        .unwrap();
    tape.press(1, 800_000);
    started_once(&f);
}

#[test]
fn ds6_c3b_count_of_zero_fills_an_empty_list() {
    let f = waiting(|f| {
        let leaves = field(f, LEAVES, "Leaves", CoreType::DecimalList);
        define(f, LEAF_COUNT, "Number of leaves", CoreType::Integer);
        DimensionGuideService::new(f.s.a.store())
            .dimension_count_field(leaves, Some(LEAF_COUNT), Some("shopify"))
            .unwrap();
        confirm(&f.s.a, f.s.front, &[W, LEAVES], &[H]);
    });
    assert_eq!(f.card(f.s.front).reason.as_deref(), Some("Leaves"));
    save(&f, LEAF_COUNT, json!(0));
    started_once(&f);
}

/// `dimension_guide_view_drawn_at_set` and `dimension_guide_set_view_drawn_at_set` are the service
/// call and then the guide-saved note.
#[test]
fn ds6_c3b_confirming_drawn_at_starts_it() {
    let f = waiting(|f| {
        DimensionGuideService::new(f.s.a.store())
            .view_drawn_at_set(f.s.front, None)
            .unwrap();
    });
    assert_eq!(f.card(f.s.front).state, "not_set_up");
    confirm(&f.s.a, f.s.front, &[W], &[H]);
    f.guide_saved();
    started_once(&f);
}

#[test]
fn ds6_c3b_a_sets_own_drawn_at_starts_it() {
    let mut set = 0;
    let f = waiting(|f| {
        field(f, D, "Depth", CoreType::Dimension);
        confirm(&f.s.a, f.s.front, &[D], &[H]);
        set = f.matching_rule();
    });
    confirm_in_set(&f.s.a, set, f.s.front, &[W], &[H]);
    f.guide_saved();
    started_once(&f);
}

/// The session's template moves to a set in which the view can be sized: the width makes the rule
/// match, and the Original's view still lacks its depth.
#[test]
fn ds6_c3b_moving_to_another_set_starts_it() {
    let f = waiting(|f| {
        field(f, D, "Depth", CoreType::Dimension);
        confirm(&f.s.a, f.s.front, &[D], &[H]);
        save(f, W, cm("30"));
        let set = f.matching_rule();
        confirm_in_set(&f.s.a, set, f.s.front, &[W], &[H]);
    });
    assert_eq!(f.card(f.s.front).reason.as_deref(), Some("Depth"));
    save(&f, W, cm("45"));
    started_once(&f);
}

/// The two writers that send no change message (the shop read and the item's type): the value is
/// put in the store behind the app's back, so only the writer's own note can start the drawing.
#[test]
fn ds6_c3b_silent_writers_note_the_session() {
    let shop_read = |f: &Fx| {
        item_pick::refresh(&f.s.a.app.handles(), f.s.item).unwrap();
    };
    let type_choice = |f: &Fx| {
        session_actions::set_type(&f.s.a.app.handles(), f.s.item, TYPE).unwrap();
    };
    for writer in [&shop_read as &dyn Fn(&Fx), &type_choice] {
        let f = waiting(|f| clear(f, H));
        let row = Value {
            item_id: f.s.item,
            key: H.into(),
            value: cm("80").to_string(),
            valid: true,
            provenance: Provenance::Human,
            ai_evidence: None,
            ai_confidence: None,
            ai_status: None,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            updated_at: 1,
        };
        f.s.a
            .store()
            .transaction(&mut |tx| tx.put_attribute_value(&row))
            .unwrap();
        f.idle();
        assert_eq!(f.runs(), vec![], "nobody said so yet");
        writer(&f);
        started_once(&f);
    }
}
