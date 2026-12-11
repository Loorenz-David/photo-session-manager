//! CR34·U6: research and the writer with lengths in centimetres (`master_plan_corrections.md` §5
//! LC9; book `08D` §19 rules 3, 5): rows CR34·C26(a), C27(a)–(d), C28(a)–(c) at the crate's
//! boundaries (`field_class`, `map_output`, the writer's input on the research harness).
//! C26(b)–(c) sit with `descriptor` in the crate's `stages` tests (it is crate-private).

use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition, Provenance},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::FieldClass,
    rules::{
        confidence::field_class,
        value_map::{Mapped, map_output},
    },
    service::form_snapshot,
    writer::{config::WriterSettings, input},
};
use serde_json::{Value as Json, json};

use crate::{
    harness::{Harness, INTEGRATION},
    w1_note::{add_definitions, definition, layout},
    w2_writer_run::{put, writer_harness},
};

const WIDTH: &str = "measurements.width";
const PLAIN: &str = "custom.fx";
const EXT: &str = "measurements.extensions";
const SLATS: &str = "custom.slats";

fn marked(mut d: Definition) -> Definition {
    d.validations = json!({"length_cm": true});
    d
}
fn width() -> Definition {
    marked(definition(
        WIDTH,
        "Width",
        CoreType::Decimal,
        AttributeGroup::Details,
    ))
}
fn plain() -> Definition {
    definition(PLAIN, "Fx", CoreType::Decimal, AttributeGroup::Details)
}
fn ext() -> Definition {
    marked(definition(
        EXT,
        "Extensions",
        CoreType::DecimalList,
        AttributeGroup::Details,
    ))
}

fn value_of(mapped: Mapped) -> Json {
    match mapped {
        Mapped::Value { value, .. } => value,
        Mapped::Fail(reason) => panic!("expected a value, got the fail {reason:?}"),
    }
}

#[test]
fn cr34_c26a_a_guide_length_is_measured() {
    let fills = vec![WIDTH.to_owned(), PLAIN.to_owned()];
    assert_eq!(
        (
            field_class(&width(), false, &[], &fills, ""),
            field_class(&plain(), false, &[], &fills, ""),
        ),
        (FieldClass::Measured, FieldClass::Visible)
    );
}

#[test]
fn cr34_c27a_inches_are_converted_to_centimetres() {
    assert_eq!(
        value_of(map_output(&width(), &json!({"value": 47, "unit": "in"}))),
        json!("119.4")
    );
}

#[test]
fn cr34_c27b_other_units_are_converted_too() {
    let mapped: Vec<Json> = [
        json!({"value": 1.2, "unit": "m"}),
        json!({"value": 455, "unit": "mm"}),
        json!({"value": "45.5", "unit": "cm"}),
    ]
    .iter()
    .map(|answer| value_of(map_output(&width(), answer)))
    .collect();
    assert_eq!(mapped, vec![json!("120"), json!("45.5"), json!("45.5")]);
}

#[test]
fn cr34_c27c_a_bare_number_or_another_unit_fails() {
    for answer in [json!(47), json!({"value": 47, "unit": "ft"})] {
        let mapped = map_output(&width(), &answer);
        assert!(matches!(mapped, Mapped::Fail(_)), "{answer} → {mapped:?}");
    }
}

#[test]
fn cr34_c27d_a_list_is_never_filled() {
    assert_eq!(
        map_output(&ext(), &json!(["50", "50"])),
        Mapped::Fail("research does not fill this kind of field".into())
    );
}

/// The writer harness with Width and Extensions in the Writer type's Dimensions guide, the list
/// `custom.slats` in no guide, all three in the Details step; Width `"120"`, Extensions
/// `["50","50"]`, slats `["1","2"]`.
fn lengths_harness() -> Harness {
    let h = writer_harness();
    add_definitions(
        &h,
        vec![
            definition(WIDTH, "Width", CoreType::Decimal, AttributeGroup::Details),
            Definition {
                validations: json!({"min": "0"}),
                ..definition(
                    EXT,
                    "Extensions",
                    CoreType::DecimalList,
                    AttributeGroup::Details,
                )
            },
            definition(
                SLATS,
                "Slats",
                CoreType::DecimalList,
                AttributeGroup::Details,
            ),
        ],
    );
    layout(&h, "Writer", AttributeGroup::Details, &[WIDTH, EXT, SLATS]);
    let guides = DimensionGuideService::new(h.app.store());
    guides.dimension_add("Writer", WIDTH).unwrap();
    guides.dimension_add("Writer", EXT).unwrap();
    put(&h, WIDTH, json!("120"), Provenance::Human, None, None);
    put(&h, EXT, json!(["50", "50"]), Provenance::Human, None, None);
    put(&h, SLATS, json!(["1", "2"]), Provenance::Human, None, None);
    h
}

fn facts(h: &Harness) -> Vec<Json> {
    input::build(&h.service, h.session_id, &WriterSettings::default()).unwrap()["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| [WIDTH, EXT, SLATS].contains(&f["key"].as_str().unwrap()))
        .cloned()
        .collect()
}

#[test]
fn cr34_c28a_the_writer_reads_lengths_with_cm() {
    let h = lengths_harness();
    let values: Vec<(String, Json)> = facts(&h)
        .iter()
        .map(|f| (f["key"].as_str().unwrap().to_owned(), f["value"].clone()))
        .collect();
    assert_eq!(
        values,
        vec![
            (WIDTH.to_owned(), json!("120 cm")),
            (EXT.to_owned(), json!("50 cm, 50 cm")),
            (SLATS.to_owned(), json!("1, 2")),
        ]
    );
}

#[test]
fn cr34_c28b_the_three_are_visible_by_default() {
    let h = lengths_harness();
    let form = form_snapshot(
        h.store(),
        h.app.clock.as_ref(),
        Some(INTEGRATION),
        h.item_id,
    )
    .unwrap();
    let visible = input::visible_of(&form, &WriterSettings::default());
    for key in [WIDTH, EXT, SLATS] {
        assert!(
            visible.iter().any(|k| k == key),
            "{key} is visible: {visible:?}"
        );
    }
}

#[test]
fn cr34_c28c_the_extensions_fact_carries_the_fields_label() {
    let h = lengths_harness();
    let extensions = facts(&h)
        .into_iter()
        .find(|f| f["key"] == json!(EXT))
        .unwrap();
    assert_eq!(extensions["label"], json!("Extensions"));
}
