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
        assert_eq!(view["photo_id"], json!(photo_id));
        assert_eq!(view["source"], json!("capture_one"));
        assert_eq!(view["native_preview"], json!(native));
        assert_eq!(view["capture_one_preview"], json!(capture_one));
        assert_eq!(view["render12"], json!(render12));
        assert_eq!(view["stale"], json!(false));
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

// --- NE8 (book `10K` §What the photographer gets 2, NS7; `10M` MC-ND9 §2, MC-ND10 §2,
// MC-ND15 §2, §6): the Look section's commands through Tauri's IPC, the interactive render on the
// lane and its events, and the `psm-img` scheme ---

mod ne8 {
    use crate::{commands, psm_img_response, state::AppState};
    use psm_core::{
        domain::{
            develop::Layer,
            photo::{NewPhoto, PhotoSource},
        },
        events::AppEvent,
        mechanisms::{
            develop::{CONTROLS, merge},
            hash::sha256_file,
        },
        ports::{
            clock::Clock,
            develop::{DevelopEngine, DevelopLane, DevelopStore},
        },
    };
    use psm_infra::sqlite::store::SqliteStore;
    use psm_integrations::develop::DevelopRuntime;
    use psm_testkit::{
        TestApp,
        fake_develop::{FakeDevelopEngine, SyntheticScene},
        test_app::CollectingEventSink,
    };
    use serde_json::{Value, json};
    use std::{
        sync::{Arc, mpsc},
        time::Duration,
    };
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

    /// What a test keeps of the app once it is handed to Tauri.
    struct Ipc {
        _dir: tempfile::TempDir,
        _app: tauri::App<tauri::test::MockRuntime>,
        w: Window,
        lane: Arc<DevelopRuntime>,
        events: Arc<CollectingEventSink>,
        engine: Arc<FakeDevelopEngine>,
        store: Arc<SqliteStore>,
    }

    /// A native photo of a `width` × `height` synthetic scene, resolved (`following`).
    fn native_photo(a: &TestApp, width: u32, height: u32) -> i64 {
        let session = a
            .items()
            .create_local("NE8", "NE8", "object", None)
            .unwrap()
            .1
            .session
            .id;
        let raw = SyntheticScene::new(width, height)
            .with_field(0, 0, width / 2, height, [200, 40, 40])
            .write(&a.capture_root().join("ne8"), "one")
            .unwrap();
        let photo = a
            .store()
            .photo_insert_or_get(NewPhoto {
                session_id: session,
                raw_path: raw.to_string_lossy().into_owned(),
                raw_hash: Some(sha256_file(&raw).unwrap()),
                captured_at: None,
                source: PhotoSource::Capture,
                created_at: a.clock.now_ms(),
            })
            .unwrap();
        rusqlite::Connection::open(a.app.paths.db())
            .unwrap()
            .execute(
                "UPDATE photo_develop SET source='native' WHERE photo_id=?1",
                [photo.id],
            )
            .unwrap();
        a.app.develop_service.resolve(photo.id).unwrap();
        photo.id
    }

    fn ipc(a: TestApp) -> Ipc {
        let (lane, events, engine, store) = (
            a.app.develop.clone(),
            a.events.clone(),
            a.fake_engine.clone(),
            a.app.store.clone(),
        );
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![
                commands::develop::develop_get,
                commands::develop::develop_controls,
                commands::develop::develop_adjust,
                commands::develop::develop_interactive,
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
            .build()
            .unwrap();
        Ipc {
            _dir: dir,
            _app: tauri_app,
            w,
            lane,
            events,
            engine,
            store,
        }
    }

    fn setup(width: u32, height: u32) -> (Ipc, i64) {
        let a = TestApp::with_fake_document().unwrap();
        let photo = native_photo(&a, width, height);
        (ipc(a), photo)
    }

    fn adjust(w: &Window, photo: i64, changes: Value) -> Result<Value, Value> {
        call(
            w,
            "develop_adjust",
            json!({"photoId": photo, "layer": "global", "changes": changes, "gestureId": null}),
        )
    }

    fn interactive(t: &Ipc, photo: i64, exposure: i64) -> (String, String) {
        let answer = call(
            &t.w,
            "develop_interactive",
            json!({"photoId": photo, "layer": "global", "changes": {"exposure": exposure}}),
        )
        .unwrap();
        (
            answer["render12"].as_str().unwrap().to_owned(),
            answer["url"].as_str().unwrap().to_owned(),
        )
    }

    fn rendered(t: &Ipc) -> Vec<(i64, String, String)> {
        t.events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match e {
                AppEvent::DevelopRendered {
                    photo_id,
                    render12,
                    url,
                } => Some((*photo_id, render12.clone(), url.clone())),
                _ => None,
            })
            .collect()
    }

    fn drain(t: &Ipc) {
        while t.lane.pump().unwrap() {}
    }

    fn stored(t: &Ipc, photo: i64) -> Value {
        call(&t.w, "develop_get", json!({"photoId": photo})).unwrap()
    }

    #[test]
    fn ne8_c1a_adjust_returns_the_held_value_and_one_develop_changed() {
        let (t, photo) = setup(64, 48);
        let before = t.events.0.lock().unwrap().len();
        let view = adjust(&t.w, photo, json!({"exposure": 10})).unwrap();
        assert_eq!(view["by_hand"], json!(true));
        assert_eq!(view["pin_state"], json!("look_pinned"));
        assert_eq!(
            view["controls"]["global"]["exposure"],
            json!({"value": 10, "held_by_photo": true})
        );
        let changed = t.events.0.lock().unwrap()[before..]
            .iter()
            .filter(|e| matches!(e, AppEvent::DevelopChanged { .. }))
            .count();
        assert_eq!(changed, 1);
    }

    #[test]
    fn ne8_c1b_out_of_range_exposure_is_refused_and_changes_nothing() {
        let (t, photo) = setup(64, 48);
        let before = stored(&t, photo);
        let error = adjust(&t.w, photo, json!({"exposure": 501})).unwrap_err();
        assert_eq!(error["code"], json!("control_out_of_range"));
        assert_eq!(stored(&t, photo), before);
    }

    #[test]
    fn ne8_c1c_adjust_returns_while_the_engine_is_held() {
        let (t, photo) = setup(64, 48);
        t.engine.hold();
        let (send, receive) = mpsc::channel();
        let w = &t.w;
        std::thread::scope(|scope| {
            scope.spawn(move || {
                send.send(adjust(w, photo, json!({"exposure": 10})))
                    .unwrap()
            });
            let answer = receive.recv_timeout(Duration::from_secs(10));
            let renders_finished = t.engine.calls().len();
            t.engine.release();
            let view = answer.expect("the command waited for the engine").unwrap();
            assert_eq!(view["controls"]["global"]["exposure"]["value"], json!(10));
            assert_eq!(renders_finished, 0);
        });
    }

    #[test]
    fn ne8_c5a_interactive_answers_its_key_then_one_develop_rendered_nothing_saved() {
        let (t, photo) = setup(64, 48);
        let before = t.store.photo_develop(photo).unwrap();
        let (render12, url) = interactive(&t, photo, 25);
        assert_eq!(render12.len(), 12);
        assert_eq!(url, format!("psm-img://photo/{photo}/{render12}"));
        assert!(rendered(&t).is_empty(), "answered before the render");
        drain(&t);
        assert_eq!(rendered(&t), vec![(photo, render12, url)]);
        assert_eq!(t.store.photo_develop(photo).unwrap(), before);
    }

    #[test]
    fn ne8_c5b_three_requests_while_the_engine_is_held_announce_only_the_last() {
        let (t, photo) = setup(64, 48);
        t.engine.hold();
        let first = interactive(&t, photo, 10);
        std::thread::scope(|scope| {
            let lane = t.lane.clone();
            let serving = scope.spawn(move || lane.pump().unwrap());
            while t.engine.started().is_empty() {
                std::thread::sleep(Duration::from_millis(5));
            }
            let _second = interactive(&t, photo, 20);
            let third = interactive(&t, photo, 30);
            t.engine.release();
            serving.join().unwrap();
            drain(&t);
            assert_ne!(first.0, third.0);
            assert_eq!(rendered(&t), vec![(photo, third.0, third.1)]);
        });
    }

    #[test]
    fn ne8_c5c_the_scheme_answers_the_jpeg_for_its_key_and_404_for_another() {
        // A scene wider than the preview's long edge, so the preview size is the scaled one.
        let a = TestApp::with_fake_document().unwrap();
        let photo = native_photo(&a, 2600, 100);
        let raw = a.store().photo(photo).unwrap().raw_path;
        let preview = a
            .fake_engine
            .raw_info(std::path::Path::new(&raw))
            .unwrap()
            .preview_size();
        let t = ipc(a);
        let (_, url) = interactive(&t, photo, 10);
        drain(&t);
        let cache = t.lane.image_cache();
        let answer = psm_img_response(&cache, "main", &url.parse().unwrap());
        assert_eq!(answer.status(), 200);
        assert_eq!(answer.headers()["Content-Type"], "image/jpeg");
        assert_eq!(answer.headers()["Cache-Control"], "immutable");
        let image = image::load_from_memory(answer.body()).unwrap();
        assert_eq!((image.width(), image.height()), preview);
        let other = format!("psm-img://photo/{photo}/0123456789ab");
        assert_eq!(
            psm_img_response(&cache, "main", &other.parse().unwrap()).status(),
            404
        );
    }

    #[test]
    fn ne8_c5d_the_same_changes_later_have_the_same_key_and_address() {
        let (t, photo) = setup(64, 48);
        let first = interactive(&t, photo, 40);
        drain(&t);
        interactive(&t, photo, 15);
        drain(&t);
        let again = interactive(&t, photo, 40);
        assert_eq!(again, first);
    }

    #[test]
    fn ne8_c8b_develop_controls_lists_every_registered_control() {
        let (t, _) = setup(64, 48);
        let list = call(&t.w, "develop_controls", json!({})).unwrap();
        let list = list.as_array().unwrap();
        assert_eq!(list.len(), CONTROLS.len());
        // The registry's own default: the value a control resolves to when no layer holds it.
        let defaults = merge(&Layer::new(), &Layer::new(), &Layer::new(), false);
        for (dto, spec) in list.iter().zip(CONTROLS) {
            assert_eq!(
                dto,
                &json!({
                    "id": spec.id,
                    "unit": spec.unit,
                    "min": spec.min,
                    "max": spec.max,
                    "default": defaults[spec.id],
                })
            );
        }
    }
}
