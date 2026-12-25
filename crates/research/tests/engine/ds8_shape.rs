//! DS8 (book `08D` §32 point 1, MC-DI13 "Exported shape"): the setting has no effect, is never
//! refused, and leaves the settings file at the next save. Row C5 of
//! `plans/DS8_sheet_in_the_app.md` (it takes over `cr35_c3a` to `c3d` of `config.rs`).

use psm_infra::settings_file::Settings;
use psm_research::illustrator::config::IllustratorSettings;
use psm_testkit::TestApp;
use serde_json::json;

#[test]
fn ds8_c5_the_exported_shape_is_ignored_and_dropped_at_the_next_save() {
    for export in [
        json!({"shape": "16:9"}),
        json!({"shape": "4:5"}),
        json!({"shape": 7}),
        json!(12),
    ] {
        let mut a = TestApp::with_research().unwrap();
        let mut file = Settings::open(&a.app.paths).unwrap();
        file.illustrator = Some(json!({
            "defaults_version": 3, "export": export, "auto": false, "max_corrections": 3
        }));
        Settings::set(&a.app.paths, &file).unwrap();

        let expected = IllustratorSettings {
            auto: false,
            max_corrections: 3,
            ..IllustratorSettings::default()
        };
        let read = || a.app.illustrator.as_ref().unwrap().settings();
        assert_eq!(read(), expected, "read past {export}");

        a.settings_set(&json!({"illustrator": {"needs_approval": false}}))
            .unwrap();
        assert_eq!(
            Settings::open(&a.app.paths).unwrap().illustrator,
            Some(json!({
                "defaults_version": 3, "auto": false, "max_corrections": 3,
                "needs_approval": false
            }))
        );

        // The screen still sends the shape until DS10: taken without an error, not kept.
        a.settings_set(&json!({"illustrator": {"export": export}}))
            .unwrap();
        assert!(
            Settings::open(&a.app.paths)
                .unwrap()
                .illustrator
                .unwrap()
                .get("export")
                .is_none()
        );
    }
}
