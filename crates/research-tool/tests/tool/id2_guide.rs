use super::Stub;
use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition},
    services::templates::TemplatesService,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research_tool::run_with;
use psm_testkit::TestApp;
use serde_json::{Value, json};

fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let definitions = ["custom.width","custom.height","custom.seat_height"].into_iter().map(|key| Definition {
        integration: "shopify".into(), key: key.into(), label: key.into(), core_type: CoreType::Dimension,
        choices: vec![], validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100},"unit_names":{"cm":"CENTIMETERS"}}),
        group: AttributeGroup::Details, description: None, writable: true,
    }).collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    for kind in ["Dining chairs", "Sideboards"] {
        let templates = TemplatesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            a.app.paths.root.join("templates"),
        );
        let t = templates.create(kind).unwrap();
        let t = templates.container_add(t.id, None).unwrap();
        templates.container_add(t.id, None).unwrap();
    }
    a
}
fn call(a: &TestApp, command: &str, kind: &str, file: Option<&std::path::Path>) -> (i32, String) {
    let mut args = vec![
        command.into(),
        "--data-dir".into(),
        a.app.paths.root.display().to_string(),
        "--item-type".into(),
        kind.into(),
    ];
    if let Some(file) = file {
        args.extend(["--file".into(), file.display().to_string()]);
    }
    let mut output = Vec::new();
    let code = run_with(&args, &Stub::default(), &|_| None, &mut output);
    (code, String::from_utf8(output).unwrap())
}
fn input() -> Value {
    json!({"dimensions":[{"key":"custom.width","required":true},{"key":"custom.height","required":true}],"views":[
        {"name":"Front","shot":1,"lines":[
            {"dimension":"custom.width","rule":"extent","side":"bottom","row":0,"direction":"straight","flip":false},
            {"dimension":"custom.height","rule":"extent","side":"right","row":0,"direction":"straight","flip":false}]},
        {"name":"Side","shot":2,"lines":[
            {"dimension":"custom.width","rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0,"direction":"straight","flip":false}]}
    ]})
}
fn file(a: &TestApp, name: &str, contents: &Value) -> std::path::PathBuf {
    let path = a.app.paths.root.join(name);
    std::fs::write(&path, serde_json::to_vec(contents).unwrap()).unwrap();
    path
}

#[test]
fn id2_c6a_guide_set_and_show_round_trip() {
    let a = app();
    let value = input();
    let path = file(&a, "guide.json", &value);
    let (code, set) = call(&a, "guide-set", "Dining chairs", Some(&path));
    assert_eq!(code, 0, "{set}");
    let (code, shown) = call(&a, "guide-show", "Dining chairs", None);
    assert_eq!(code, 0, "{shown}");
    assert_eq!(serde_json::from_str::<Value>(&shown).unwrap(), value);
}

#[test]
fn ds1_c8b_drawn_at_round_trip_and_old_file_unconfirms() {
    let a = app();
    let mut confirmed = input();
    confirmed["views"][0]["drawn_at"] =
        json!({"horizontal":["custom.width"],"vertical":["custom.height"]});
    let path = file(&a, "drawn-at.json", &confirmed);
    assert_eq!(call(&a, "guide-set", "Dining chairs", Some(&path)).0, 0);
    let (_, shown) = call(&a, "guide-show", "Dining chairs", None);
    assert_eq!(serde_json::from_str::<Value>(&shown).unwrap(), confirmed);
    let old = input();
    let path = file(&a, "old.json", &old);
    assert_eq!(call(&a, "guide-set", "Dining chairs", Some(&path)).0, 0);
    let (_, shown) = call(&a, "guide-show", "Dining chairs", None);
    assert_eq!(serde_json::from_str::<Value>(&shown).unwrap(), old);
}

#[test]
fn id2_c6b_bad_key_or_shot_rejects_whole_file() {
    let a = app();
    let baseline = input();
    let path = file(&a, "guide.json", &baseline);
    assert_eq!(call(&a, "guide-set", "Dining chairs", Some(&path)).0, 0);
    let mut bad = baseline.clone();
    bad["dimensions"][0]["key"] = json!("custom.unknown");
    let path = file(&a, "bad-key.json", &bad);
    let (code, message) = call(&a, "guide-set", "Dining chairs", Some(&path));
    assert_eq!(code, 1);
    assert!(message.contains("custom.unknown"));
    let mut bad = baseline.clone();
    bad["views"][1]["shot"] = json!(9);
    let path = file(&a, "bad-shot.json", &bad);
    let (code, message) = call(&a, "guide-set", "Dining chairs", Some(&path));
    assert_eq!(code, 1);
    assert!(message.contains("shot 9"));
    let (_, shown) = call(&a, "guide-show", "Dining chairs", None);
    assert_eq!(serde_json::from_str::<Value>(&shown).unwrap(), baseline);
}

#[test]
fn id2_c6c_replacement_only_changes_its_item_type() {
    let a = app();
    let initial = input();
    let path = file(&a, "guide.json", &initial);
    assert_eq!(call(&a, "guide-set", "Dining chairs", Some(&path)).0, 0);
    assert_eq!(call(&a, "guide-set", "Sideboards", Some(&path)).0, 0);
    let next = json!({"dimensions":[{"key":"custom.seat_height","required":true}],"views":[{"name":"Front","shot":1,"lines":[]}]});
    let path = file(&a, "next.json", &next);
    assert_eq!(call(&a, "guide-set", "Dining chairs", Some(&path)).0, 0);
    let (_, chairs) = call(&a, "guide-show", "Dining chairs", None);
    let (_, sideboards) = call(&a, "guide-show", "Sideboards", None);
    assert_eq!(serde_json::from_str::<Value>(&chairs).unwrap(), next);
    assert_eq!(serde_json::from_str::<Value>(&sideboards).unwrap(), initial);
}

/// IC1·C8(d) (SL.5, orchestrator 2026-12-07): two lines on one side and row in a view are refused at
/// the tool boundary; the message names the view, side and row; the stored guide is unchanged.
#[test]
fn ic1_c8d_guide_set_refuses_two_lines_on_one_place() {
    let a = app();
    let baseline = input();
    let path = file(&a, "guide.json", &baseline);
    assert_eq!(call(&a, "guide-set", "Sideboards", Some(&path)).0, 0);
    let mut bad = baseline.clone();
    bad["views"][0]["lines"][1]["side"] = json!("bottom");
    let path = file(&a, "taken.json", &bad);
    let (code, message) = call(&a, "guide-set", "Sideboards", Some(&path));
    assert_eq!(code, 1, "{message}");
    assert!(message.contains("Front"), "{message}");
    assert!(message.to_lowercase().contains("bottom"), "{message}");
    assert!(message.contains("row 0"), "{message}");
    let (_, shown) = call(&a, "guide-show", "Sideboards", None);
    assert_eq!(serde_json::from_str::<Value>(&shown).unwrap(), baseline);
}
