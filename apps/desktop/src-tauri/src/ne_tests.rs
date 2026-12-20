//! NE3·C8(a) (book `10K` MC-ND5, MC-ND15 §5): the desktop app's start binds the platform engine
//! to the process's develop lane.

use psm_testkit::TestApp;

#[cfg(target_os = "macos")]
#[test]
fn ne3_c8a_start_binds_the_platform_engine() {
    let app = TestApp::without_engine().unwrap();
    let engine_entry = |app: &TestApp| {
        app.app
            .health
            .report("", false, false)
            .items
            .into_iter()
            .find(|item| item.code == "engine")
    };
    assert!(engine_entry(&app).is_some(), "no engine before the binding");
    crate::bind_platform_engine(&app.app.develop);
    let identity = app.app.develop.identity().unwrap();
    assert_eq!(
        identity["adapter"],
        psm_apple_engine::DEVELOP_ENGINE_VERSION
    );
    assert_eq!(identity["raw_decoder"], "8");
    assert!(engine_entry(&app).is_none());
}
