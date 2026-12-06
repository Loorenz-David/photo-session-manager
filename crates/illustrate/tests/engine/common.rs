use std::path::PathBuf;
pub fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(path)
}
pub fn drawing(name: &str) -> image::RgbImage {
    image::open(fixture(&format!("drawings/{name}.png")))
        .unwrap()
        .to_rgb8()
}
#[allow(dead_code)]
pub fn expected() -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(fixture("expected.json")).unwrap()).unwrap()
}
pub fn near(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() <= t, "{a} differs from {b} by more than {t}");
}
