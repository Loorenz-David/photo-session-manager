//! UCc·C14 (master plan uc illustrator §6 MV.5): `guide-advice --data-dir <dir>` through the tool's
//! test seam (`run_with`): one advice line per line that does not follow the setup suggestions,
//! in the guide's order, or the no-advice sentence; the guide's rows are never changed.

use super::Stub;
use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition},
    services::templates::TemplatesService,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research_tool::run_with;
use psm_testkit::TestApp;
use serde_json::{Value, json};

const KIND: &str = "Dining Chairs";

fn definition(key: &str, label: &str, core_type: CoreType) -> Definition {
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

/// A data dir with the three fields and a Dining Chairs template of one shot.
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let definitions = vec![
        definition("measurements.width", "Width", CoreType::Decimal),
        definition("measurements.seat_depth", "Seat depth", CoreType::Decimal),
        definition(
            "measurements.extensions",
            "Extensions",
            CoreType::DecimalList,
        ),
    ];
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &definitions))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(KIND).unwrap();
    templates.container_add(t.id, None).unwrap();
    a
}

fn call(a: &TestApp, args: &[&str]) -> (i32, String) {
    let mut all: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    all.extend(["--data-dir".into(), a.app.paths.root.display().to_string()]);
    let mut output = Vec::new();
    let code = run_with(&all, &Stub::default(), &|_| None, &mut output);
    (code, String::from_utf8(output).unwrap())
}

fn set(a: &TestApp, guide: &Value) {
    let path = a.app.paths.root.join("guide.json");
    std::fs::write(&path, serde_json::to_vec(guide).unwrap()).unwrap();
    let path = path.display().to_string();
    let (code, out) = call(a, &["guide-set", "--item-type", KIND, "--file", &path]);
    assert_eq!(code, 0, "{out}");
}

fn guide(width: Value, seat_depth: Value, part: &str) -> Value {
    let line = |dimension: &str, rule: Value, side: &str| {
        let mut line = json!({"dimension": dimension, "side": side, "row": 0,
                              "direction": "straight", "flip": false});
        for (k, v) in rule.as_object().unwrap() {
            line[k] = v.clone();
        }
        line
    };
    json!({
        "dimensions": [
            {"key": "measurements.width", "required": true},
            {"key": "measurements.seat_depth", "required": true},
            {"key": "measurements.extensions", "required": true}
        ],
        "views": [{"name": "Front", "shot": 1, "lines": [
            line("measurements.width", width, "bottom"),
            line("measurements.seat_depth", seat_depth, "left"),
            line("measurements.extensions",
                 json!({"rule": "parts", "part": part, "total": false}), "top")
        ]}]
    })
}

fn shown(a: &TestApp) -> Value {
    let (code, out) = call(a, &["guide-show", "--item-type", KIND]);
    assert_eq!(code, 0, "{out}");
    serde_json::from_str(&out).unwrap()
}

#[test]
fn ucc_c14a_guide_advice_lists_the_lines_that_differ() {
    let a = app();
    set(
        &a,
        &guide(
            json!({"rule": "spots", "a": {"spot": "outermost left"}, "b": {"spot": "outermost right"}}),
            json!({"rule": "spots", "a": {"spot": "back edge of seat"}, "b": "floor"}),
            "extensions",
        ),
    );
    let before = shown(&a);
    let (code, out) = call(&a, &["guide-advice"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "Dining Chairs · Front · Width: use Extent (outermost left to outermost right of the silhouette)\n\
         Dining Chairs · Front · Seat depth: name both ends: \"front edge of the seat\" → \"where the seat meets the backrest\"\n\
         Dining Chairs · Front · Extensions: name the parts (e.g. \"leaf\"), not the field\n"
    );
    assert_eq!(shown(&a), before, "the guide's rows are unchanged");
}

#[test]
fn ucc_c14b_a_guide_that_follows_the_advice_has_none() {
    let a = app();
    set(
        &a,
        &guide(
            json!({"rule": "extent"}),
            json!({"rule": "spots", "a": {"spot": "front edge of the seat"},
                   "b": {"spot": "where the seat meets the backrest"}}),
            "leaf",
        ),
    );
    let (code, out) = call(&a, &["guide-advice"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "No advice: every line already follows the suggestions.\n"
    );
}
