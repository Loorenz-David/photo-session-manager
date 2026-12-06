use super::common::*;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
};
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "psm-illustrate-test-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("x")
    ));
    std::fs::create_dir_all(&p).unwrap();
    p
}
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_psm-illustrate"))
        .args(args)
        .output()
        .unwrap()
}
fn write(path: &Path, v: &Value) {
    std::fs::write(path, serde_json::to_vec(v).unwrap()).unwrap();
}
fn base_view() -> Value {
    json!({"lines":[{"id":"w","rule":"extent","side":"bottom","row":0,"direction":"straight","flip":false},{"id":"h","rule":"extent","side":"right","row":0,"direction":"straight","flip":false}]})
}
#[test]
fn id1_c14a_cli_draw_report() {
    let dir = temp();
    let view = dir.join("view.json");
    let vals = dir.join("values.json");
    let out = dir.join("x.webp");
    let report = dir.join("r.json");
    write(&view, &base_view());
    write(
        &vals,
        &json!({"w":{"value":"120","unit_dmm":100},"h":{"value":"455","unit_dmm":10}}),
    );
    let o = run(&[
        "draw",
        "--drawing",
        fixture("drawings/sideboard_front.png").to_str().unwrap(),
        "--view",
        view.to_str().unwrap(),
        "--values",
        vals.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--report",
        report.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let img = image::open(&out).unwrap();
    assert_eq!(img.width().max(img.height()), 1600);
    let r: Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(r["width"], img.width());
    assert_eq!(r["height"], img.height());
    assert_eq!(r["bytes"], std::fs::metadata(&out).unwrap().len());
    assert_eq!(r["lines"][0]["origin"], "rule");
    assert_eq!(r["lines"][1]["origin"], "rule");
    assert_eq!(r["lines"][0]["label"], "120 cm");
    assert_eq!(r["lines"][1]["label"], "45.5 cm");
}
#[test]
fn id1_c14b_bad_input_exit_two() {
    let dir = temp();
    let view = dir.join("bad_view.json");
    let out = dir.join("x.webp");
    let drawing = fixture("drawings/sideboard_front.png");
    write(
        &view,
        &json!({"lines":[{"id":"bad","rule":"gap","at":1.5,"pick":"outermost","side":"bottom"}]}),
    );
    let o = run(&[
        "draw",
        "--drawing",
        drawing.to_str().unwrap(),
        "--view",
        view.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("gap at"));
    assert!(!out.exists());
    write(&view, &base_view());
    let o = run(&[
        "draw",
        "--drawing",
        dir.join("missing.png").to_str().unwrap(),
        "--view",
        view.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("image"));
    assert!(!out.exists());
}
#[test]
fn id1_c14c_spots_without_value_no_path() {
    let dir = temp();
    let view = dir.join("view.json");
    let spots = fixture("responses/spots/dchairA_side.json");
    let out = dir.join("x.webp");
    let report = dir.join("r.json");
    write(
        &view,
        &json!({"lines":[{"id":"seat","rule":"spots","a":{"spot":"top of the seat at its front edge"},"b":"floor","side":"right","row":0,"direction":"straight","flip":false}]}),
    );
    let drawing = fixture("drawings/dchairA_side.png");
    let o = run(&[
        "draw",
        "--drawing",
        drawing.to_str().unwrap(),
        "--view",
        view.to_str().unwrap(),
        "--spots",
        spots.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--report",
        report.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let r: Value = serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
    assert_eq!(r["lines"][0]["placed"], true);
    assert_eq!(r["lines"][0]["origin"], "model");
    assert!(r["lines"][0]["label"].is_null());
    let empty = dir.join("empty.json");
    let other = dir.join("other.webp");
    write(&empty, &json!({"lines":[]}));
    let o = run(&[
        "draw",
        "--drawing",
        drawing.to_str().unwrap(),
        "--view",
        empty.to_str().unwrap(),
        "--out",
        other.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    assert_eq!(std::fs::read(out).unwrap(), std::fs::read(other).unwrap());
}
#[test]
fn id1_c14d_no_psm_dependency() {
    let s = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .unwrap();
    for line in s.lines() {
        let l = line.trim();
        if l.starts_with('[') || l.starts_with('#') {
            continue;
        }
        if let Some((name, _)) = l.split_once('=') {
            assert!(!name.trim().starts_with("psm-"), "{l}");
        }
    }
}
