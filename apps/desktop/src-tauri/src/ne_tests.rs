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

// --- NE5 (book `10K` §Design 3, `10M` MC-ND10 §2, §4): `develop_get` through Tauri's IPC ---

mod ne5 {
    use crate::{commands, state::AppState};
    use psm_core::{
        domain::develop::RecipeLayers, mechanisms::canon::canon, ports::clock::Clock,
        services::looks::LooksService,
    };
    use psm_testkit::{TestApp, fake_develop::SyntheticScene};
    use serde_json::{Value, json};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
    use tauri::{
        ipc::{CallbackFn, InvokeBody, InvokeResponseBody},
        webview::InvokeRequest,
    };

    type Window = tauri::WebviewWindow<tauri::test::MockRuntime>;

    fn call(w: &Window, cmd: &str, args: Value) -> Result<Value, Value> {
        get_ipc_response(
            w,
            InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "tauri://localhost".parse().unwrap(),
                body: InvokeBody::Json(args),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
        .map(|body| match body {
            InvokeResponseBody::Json(s) => serde_json::from_str(&s).unwrap(),
            InvokeResponseBody::Raw(_) => panic!("raw"),
        })
    }

    /// A Capture One photo shot into session `K1`: Capture One's Adjusted preview taken in and the
    /// shadow native preview rendered by the fake engine. Answers the app and the photo's id.
    fn shot_with_both() -> (TestApp, i64, i64) {
        let a = TestApp::with_fake_document().unwrap();
        let session = a
            .items()
            .create_local("K1", "K1", "object", None)
            .unwrap()
            .1
            .session
            .id;
        let path = SyntheticScene::new(1000, 800)
            .with_field(100, 100, 300, 200, [200, 40, 40])
            .write(&a.capture_root().join("K1"), "A")
            .unwrap();
        let raw = canon(&path).unwrap();
        a.fake.add_image(&raw, &["A"], true);
        a.watcher_event(&path).unwrap();
        a.tick(1000).unwrap();
        a.complete_all_renders().unwrap();
        a.tick(0).unwrap();
        let photo_id: i64 = rusqlite::Connection::open(a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
                [raw],
                |r| r.get(0),
            )
            .unwrap();
        (a, session, photo_id)
    }

    fn window(
        a: TestApp,
    ) -> (
        tempfile::TempDir,
        tauri::App<tauri::test::MockRuntime>,
        Window,
    ) {
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![commands::develop::develop_get])
            .build(mock_context(noop_assets()))
            .unwrap();
        let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
            .build()
            .unwrap();
        (dir, tauri_app, w)
    }

    #[test]
    fn ne5_c1a_capture_one_photo_with_its_shadow_preview_offers_both() {
        let (a, _, photo_id) = shot_with_both();
        let row = a.app.develop_service.get(photo_id).unwrap();
        let photo = a.store().photo(photo_id).unwrap();
        let native = row.preview_path.clone().unwrap();
        let capture_one = photo.adjusted_preview_path.clone().unwrap();
        let render12 = row.render_key.as_deref().unwrap()[..12].to_string();
        assert!(native.ends_with(&format!("-{render12}.jpg")));
        let (_dir, _app, w) = window(a);
        let view = call(&w, "develop_get", json!({"photoId": photo_id})).unwrap();
        assert_eq!(
            view,
            json!({
                "photo_id": photo_id,
                "source": "capture_one",
                "native_preview": native,
                "capture_one_preview": capture_one,
                "render12": render12,
                "stale": false,
            })
        );
    }

    #[test]
    fn ne5_c1b_stale_native_preview_is_never_offered() {
        let (a, session, photo_id) = shot_with_both();
        let mut layers = RecipeLayers::default();
        layers.global.insert("exposure".into(), json!(30));
        LooksService::new(a.app.store.as_ref())
            .set_session_layer(session, &layers, a.clock.now_ms())
            .unwrap();
        // The recipe moves (adjusted_gen 2); its render is queued and not run.
        let row = a.app.develop_service.resolve(photo_id).unwrap();
        assert_eq!((row.adjusted_gen, row.rendered_gen), (2, 1));
        assert!(row.preview_path.is_some(), "the old file is still recorded");
        let capture_one = a.store().photo(photo_id).unwrap().adjusted_preview_path;
        let (_dir, _app, w) = window(a);
        let view = call(&w, "develop_get", json!({"photoId": photo_id})).unwrap();
        assert_eq!(view["native_preview"], Value::Null);
        assert_eq!(view["render12"], Value::Null);
        assert_eq!(view["stale"], json!(true));
        assert_eq!(view["source"], json!("capture_one"));
        assert_eq!(view["capture_one_preview"], json!(capture_one));
    }
}
