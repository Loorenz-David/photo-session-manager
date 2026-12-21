//! SC8·C7(b) (`plans/SC8_studio_set_page.md`, orchestrator note 1; master plan §4.7; book `10M`
//! MC-SR8 §2, MC-SR9 §6): the Advanced fields of Settings › Studio set reach the app — a
//! registration threshold and the surrounding floor's texture limit are saved by `settings_set`
//! and read back by `settings_get`; a value that is not a finite number above 0 is refused and
//! nothing changes.
use psm_core::Error;
use psm_testkit::TestApp;
use serde_json::json;

#[test]
fn sc8_c7b_studio_thresholds_saved_and_read_back_bad_values_refused() {
    let mut a = TestApp::new().unwrap();
    a.settings_set(&json!({"studio": {"registration": {"max_rms_px": 0.8}}}))
        .unwrap();
    a.settings_set(&json!({"studio": {"surround": {"max_texture": 0.05}}}))
        .unwrap();
    let shown = a.app.settings_get().unwrap();
    assert_eq!(shown["studio"]["registration"]["max_rms_px"], json!(0.8));
    assert_eq!(shown["studio"]["surround"]["max_texture"], json!(0.05));
    // The other registration thresholds keep their defaults (master plan §4.7).
    assert_eq!(shown["studio"]["registration"]["min_inliers"], json!(40));

    for bad in [
        json!({"studio": {"surround": {"max_texture": 0}}}),
        json!({"studio": {"surround": {"max_texture": -0.01}}}),
        // A non-finite number reaches JSON as `null`.
        json!({"studio": {"surround": {"max_texture": f64::NAN}}}),
        json!({"studio": {"registration": {"max_rms_px": 0}}}),
        json!({"studio": {"registration": {"max_rms_px": -1.0}}}),
        json!({"studio": {"registration": {"max_rms_px": null}}}),
    ] {
        let refused = a.settings_set(&bad);
        assert!(
            matches!(refused, Err(Error::InvalidValue(_))),
            "{bad} was not refused: {refused:?}"
        );
    }
    let after = a.app.settings_get().unwrap();
    assert_eq!(after["studio"], shown["studio"]);
}
