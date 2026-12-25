//! CR43 (DS8 re-derivation, MC-DI8: points are places on the sheet, so they are put on the piece
//! there): stored parts remain visible, and example names use field labels.
use crate::{
    cr34_lengths::{MW, dimension_of, guides},
    cr34_parts::{MX, all_calls, line_of, parts, tables, tables_undrawn},
    cr40_cut_at_crossings::{LEG, ready_table_example},
    id2_runs::{Ill, W},
};
use psm_core::domain::illustration::IllustrationState;
use psm_research::{illustrate::lines::Side, illustrator::setup::Crossing};
use serde_json::{Value, json};

type Listed = (
    Option<u32>,
    String,
    Option<(f64, f64)>,
    Option<(f64, f64)>,
    Option<String>,
);
fn id(s: &Ill) -> i64 {
    s.view(s.front).id
}
fn ext(s: &Ill) -> i64 {
    line_of(s, MX)
}
fn none_found() -> Ill {
    tables(json!(["50", "50"]), false, Some(Vec::new()))
}
fn listed(s: &Ill, line: i64) -> Vec<Listed> {
    s.h.service
        .illustration_points_get(id(s))
        .unwrap()
        .lines
        .into_iter()
        .filter(|l| l.line_id == line)
        .map(|l| (l.part, l.name, l.a, l.b, l.origin))
        .collect()
}
fn assert_ends(actual: &Listed, part: u32, a: (f64, f64), b: (f64, f64)) {
    assert_eq!(actual.0, Some(part));
    for (got, want) in [(actual.2.unwrap(), a), (actual.3.unwrap(), b)] {
        assert!(
            (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9,
            "{actual:?}"
        );
    }
    assert_eq!(actual.4.as_deref(), Some("human"));
}
fn missing(actual: &Listed, part: u32) {
    assert_eq!(actual.0, Some(part));
    assert!(
        actual.2.is_none() && actual.3.is_none() && actual.4.is_none(),
        "{actual:?}"
    );
}
#[test]
fn cr43_c1a_one_stored_part_is_listed_while_another_is_missing() {
    let s = none_found();
    s.h.service
        .illustration_points_set(id(&s), ext(&s), Some(1), (0.2, 0.5), (0.4, 0.5))
        .unwrap();
    let lines = listed(&s, ext(&s));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].1, "Extension 1");
    assert_ends(&lines[0], 1, (0.2, 0.5), (0.4, 0.5));
    assert_eq!(lines[1].1, "Extension 2");
    missing(&lines[1], 2);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Show where each extension starts and ends")
    );
    let width = listed(&s, line_of(&s, MW));
    assert_eq!(width.len(), 1);
    assert_eq!(width[0].0, None);
    assert!(width[0].2.is_some() && width[0].3.is_some());
}
#[test]
fn cr43_c1b_count_mismatch_still_lists_stored_part() {
    let s = tables(json!(["50", "50"]), false, Some(parts(3)));
    s.h.service
        .illustration_points_set(id(&s), ext(&s), Some(2), (0.6, 0.5), (0.8, 0.5))
        .unwrap();
    let lines = listed(&s, ext(&s));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].1, "Extension 1");
    missing(&lines[0], 1);
    assert_eq!(lines[1].1, "Extension 2");
    assert_ends(&lines[1], 2, (0.6, 0.5), (0.8, 0.5));
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Found 3 extensions, the field has 2")
    );
}
#[test]
fn cr43_c1c_reset_removes_stored_part() {
    let s = none_found();
    s.h.service
        .illustration_points_set(id(&s), ext(&s), Some(1), (0.2, 0.5), (0.4, 0.5))
        .unwrap();
    s.h.service
        .illustration_points_reset(id(&s), ext(&s), Some(1))
        .unwrap();
    let lines = listed(&s, ext(&s));
    assert_eq!(lines.len(), 2);
    missing(&lines[0], 1);
    missing(&lines[1], 2);
    let humans: Value = serde_json::from_str(&s.view(s.front).human_points).unwrap();
    assert!(humans.get(format!("{}:1", ext(&s))).is_none());
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
}
#[test]
fn cr43_c1d_last_part_completes_line() {
    let s = none_found();
    s.h.service
        .illustration_points_set(id(&s), ext(&s), Some(1), (0.2, 0.5), (0.4, 0.5))
        .unwrap();
    s.h.service
        .illustration_points_set(id(&s), ext(&s), Some(2), (0.6, 0.5), (0.8, 0.5))
        .unwrap();
    let lines = listed(&s, ext(&s));
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(lines.len(), 2);
    assert_ends(&lines[0], 1, (0.2, 0.5), (0.4, 0.5));
    assert_ends(&lines[1], 2, (0.6, 0.5), (0.8, 0.5));
}
#[test]
fn cr43_c2a_crossing_uses_field_labels() {
    let s = ready_table_example();
    let before = (all_calls(&s), s.runs().len());
    assert_eq!(
        s.h.service.example_crossings(s.front, None).unwrap(),
        vec![Crossing {
            first: line_of(&s, LEG),
            second: line_of(&s, W),
            first_name: "Leg gap".into(),
            second_name: "Width".into(),
            side: Some(Side::Top),
        }]
    );
    assert_eq!((all_calls(&s), s.runs().len()), before);
}
#[test]
fn cr43_c2b_example_sum_and_parts_use_field_labels() {
    let s = tables_undrawn(json!(["50", "50"]), false, None);
    guides(&s)
        .line_sum_add(s.front, &[dimension_of(&s, MW), dimension_of(&s, MX)])
        .unwrap();
    let before = (all_calls(&s), s.runs().len());
    let lines = s.h.service.lines_on_example(s.front, None).unwrap();
    assert_eq!(
        lines
            .iter()
            .find(|l| l.line_id == line_of(&s, MW))
            .unwrap()
            .name,
        "Width"
    );
    assert_eq!(
        lines.iter().find(|l| l.line_id == ext(&s)).unwrap().name,
        "Extensions"
    );
    assert_eq!(
        lines
            .iter()
            .find(|l| l.line_id != line_of(&s, MW) && l.line_id != ext(&s))
            .unwrap()
            .name,
        "Width + Extensions"
    );
    assert!(lines.iter().all(|l| !l.name.contains("measurements.")));
    assert_eq!((all_calls(&s), s.runs().len()), before);
}
#[test]
fn cr43_c2c_published_names_use_field_labels() {
    let s = ready_table_example();
    let names: Vec<_> =
        s.h.service
            .published_labels(s.front, None)
            .unwrap()
            .into_iter()
            .map(|(n, _)| n)
            .collect();
    assert!(!names.is_empty());
    assert!(
        names
            .iter()
            .all(|n| ["Width", "Height", "Leg gap"].contains(&n.as_str())),
        "{names:?}"
    );
    assert!(names.contains(&"Width".into()) && names.contains(&"Leg gap".into()));
}
