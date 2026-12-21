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
        // NE12 (MC-ND14 §3): the native photo's own develop, queued by its first resolve, lands
        // first; the interactive render then saves nothing.
        drain(&t);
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

// --- NE10 (book `10K` §Design 4, MC-ND7; `10M` MC-ND8 §1, §4, MC-ND9 §1, §6, MC-ND10 §2):
// Settings › Looks' commands, the look of a template shot through the template commands, and
// Settings' looks through `settings_set`, through Tauri's IPC ---

mod ne10 {
    use crate::{commands, state::AppState};
    use psm_core::{
        domain::{
            develop::{LanePurpose, LaneRequest, LookId, RecipeLayers, RenderPurpose, RenderSpec},
            photo::{NewPhoto, PhotoSource},
        },
        events::AppEvent,
        mechanisms::hash::sha256_file,
        ports::{
            clock::Clock,
            develop::{DevelopLane, DevelopStore},
        },
        services::{develop::ShadowStart, looks::LooksService, templates::TemplatesService},
    };
    use psm_infra::{imaging::ImageOpsImpl, sqlite::store::SqliteStore};
    use psm_integrations::develop::DevelopRuntime;
    use psm_testkit::{
        TestApp,
        fake_develop::{FakeDevelopEngine, SyntheticScene},
        test_app::CollectingEventSink,
    };
    use serde_json::{Value, json};
    use std::sync::Arc;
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

    /// What a test keeps once the app is handed to Tauri.
    struct Ipc {
        _app: tauri::App<tauri::test::MockRuntime>,
        w: Window,
        lane: Arc<DevelopRuntime>,
        events: Arc<CollectingEventSink>,
        engine: Arc<FakeDevelopEngine>,
        store: Arc<SqliteStore>,
    }

    fn mock(app: psm_integrations::App) -> (tauri::App<tauri::test::MockRuntime>, Window) {
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![
                commands::looks::looks_list,
                commands::looks::look_get,
                commands::looks::look_save,
                commands::looks::look_rename,
                commands::looks::look_duplicate,
                commands::looks::look_remove,
                commands::settings::settings_set,
                commands::settings::settings_get,
                commands::templates::template_container_look_set,
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
            .build()
            .unwrap();
        (tauri_app, w)
    }

    /// Hands `a`'s app to Tauri (the temp folder is returned to keep it alive).
    fn ipc(a: TestApp) -> (tempfile::TempDir, Ipc) {
        let (lane, events, engine, store) = (
            a.app.develop.clone(),
            a.events.clone(),
            a.fake_engine.clone(),
            a.app.store.clone(),
        );
        let TestApp { dir, app, .. } = a;
        let (tauri_app, w) = mock(app);
        (
            dir,
            Ipc {
                _app: tauri_app,
                w,
                lane,
                events,
                engine,
                store,
            },
        )
    }

    fn contrast(value: i64) -> RecipeLayers {
        RecipeLayers {
            global: [("contrast".to_string(), json!(value))].into(),
            ..Default::default()
        }
    }

    fn look(a: &TestApp, name: &str, value: i64, matched: Option<&[f64]>) -> LookId {
        LooksService::new(a.app.store.as_ref())
            .create(name, &contrast(value), matched, a.clock.now_ms())
            .unwrap()
            .id
    }

    /// A photo of a synthetic scene in a new session, native (no shadow preview queued),
    /// resolved; stamped with Settings' main look as any new photo.
    fn photo(a: &TestApp, name: &str) -> i64 {
        let session = a
            .items()
            .create_local(name, name, "object", None)
            .unwrap()
            .1
            .session
            .id;
        let raw = SyntheticScene::new(64, 48)
            .with_field(8, 8, 20, 20, [200, 40, 40])
            .write(&a.capture_root().join(format!("ne10-{name}")), name)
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

    fn templates(a: &TestApp) -> TemplatesService<'_> {
        TemplatesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            a.app.paths.root.join("templates"),
        )
    }

    /// Template "Chair" with one shot named "Front"; the shot's container id.
    fn chair_front(a: &TestApp) -> i64 {
        let t = templates(a).create("Chair").unwrap();
        templates(a).container_add(t.id, None).unwrap();
        let front = templates(a).get("Chair").unwrap().unwrap().containers[0].id;
        templates(a)
            .container_label_set(front, "Front", "")
            .unwrap();
        front
    }

    fn listed(t: &Ipc, id: LookId) -> Option<Value> {
        call(&t.w, "looks_list", json!({}))
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == json!(id))
            .cloned()
    }

    fn looks_changed(t: &Ipc) -> usize {
        t.events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, AppEvent::LooksChanged))
            .count()
    }

    // NE10·C1 — the looks list, save, rename and duplicate

    #[test]
    fn ne10_c1a_looks_list_says_where_a_look_is_used() {
        let mut a = TestApp::with_fake_document().unwrap();
        let a_look = look(&a, "A", 10, None);
        let front = chair_front(&a);
        templates(&a)
            .container_look_set(front, Some(a_look))
            .unwrap();
        a.settings_set(&json!({"development": {"main_look": a_look}}))
            .unwrap();
        for name in ["P1", "P2", "P3"] {
            photo(&a, name);
        }
        let (_dir, t) = ipc(a);
        let entry = listed(&t, a_look).unwrap();
        assert_eq!(
            entry["where_used"],
            json!({
                "places": [
                    {"kind": "template_shot", "label": "Chair · Front"},
                    {"kind": "settings", "label": "Settings: main look"},
                ],
                "photos": 3,
            })
        );
    }

    #[test]
    fn ne10_c1b_look_save_makes_a_revision_announces_once_and_re_resolves_followers() {
        let mut a = TestApp::with_fake_document().unwrap();
        let a_look = look(&a, "A", 10, None);
        a.settings_set(&json!({"development": {"main_look": a_look}}))
            .unwrap();
        let follower = photo(&a, "F");
        let (_dir, t) = ipc(a);
        let before = t.store.photo_develop(follower).unwrap().unwrap();
        assert_eq!(before.look_id, Some(a_look));
        let announced = looks_changed(&t);
        let answer = call(
            &t.w,
            "look_save",
            json!({"id": a_look, "layer": "global", "changes": {"contrast": 20}}),
        )
        .unwrap();
        assert_eq!(answer["revision"]["rev"], json!(2));
        assert_eq!(answer["revision"]["global"], json!({"contrast": 20}));
        assert_eq!(looks_changed(&t), announced + 1);
        let after = t.store.photo_develop(follower).unwrap().unwrap();
        assert_eq!(after.look_rev, Some(2));
        assert_eq!(after.adjusted_gen, before.adjusted_gen + 1);
        let recipe: Value = serde_json::from_str(after.resolved_json.as_deref().unwrap()).unwrap();
        assert_eq!(recipe["develop"]["contrast"], json!(20));
    }

    #[test]
    fn ne10_c1c_rename_makes_no_revision_and_duplicate_copies_layers_and_matched() {
        let a = TestApp::with_fake_document().unwrap();
        let matched: Vec<f64> = (0..30).map(|k| f64::from(k) / 64.0).collect();
        let a_look = look(&a, "A", 10, Some(&matched));
        let (_dir, t) = ipc(a);
        let renamed = call(&t.w, "look_rename", json!({"id": a_look, "name": "Main"})).unwrap();
        assert_eq!(renamed["name"], json!("Main"));
        assert_eq!(renamed["revision"]["rev"], json!(1));
        let copy = call(&t.w, "look_duplicate", json!({"id": a_look})).unwrap();
        let copy_id = copy["id"].as_i64().unwrap();
        assert_ne!(copy_id, a_look);
        assert_eq!(copy["name"], json!("Main copy"));
        assert_eq!(copy["revision"]["rev"], json!(1));
        assert_eq!(copy["revision"]["global"], renamed["revision"]["global"]);
        assert_eq!(copy["matched"], renamed["matched"]);
        let original = t.store.look(a_look, None).unwrap().unwrap().revision;
        let duplicate = t.store.look(copy_id, None).unwrap().unwrap().revision;
        assert_eq!(duplicate.layers, original.layers);
        assert_eq!(duplicate.matched, original.matched);
        assert!(duplicate.matched.is_some());
    }

    // NE10·C2 — remove

    #[test]
    fn ne10_c2a_a_used_look_is_not_removed_an_unused_one_is() {
        let a = TestApp::with_fake_document().unwrap();
        let by_shot = look(&a, "Shot", 10, None);
        let by_photo = look(&a, "Photo", 20, None);
        let unused = look(&a, "Unused", 30, None);
        let front = chair_front(&a);
        templates(&a)
            .container_look_set(front, Some(by_shot))
            .unwrap();
        let p = photo(&a, "P");
        a.app.develop_service.set_look(p, Some(by_photo)).unwrap();
        let (_dir, t) = ipc(a);
        for id in [by_shot, by_photo] {
            let error = call(&t.w, "look_remove", json!({"id": id})).unwrap_err();
            assert_eq!(error["code"], json!("look_in_use"));
            assert!(listed(&t, id).is_some());
        }
        call(&t.w, "look_remove", json!({"id": unused})).unwrap();
        assert!(listed(&t, unused).is_none());
        let kept = t.store.look(unused, Some(1)).unwrap().unwrap();
        assert_eq!(kept.revision.layers, contrast(30));
    }

    // NE10·C3 — the look of a template shot and Settings' looks

    #[test]
    fn ne10_c3a_the_shot_look_set_through_the_command_stamps_the_next_arrival() {
        let mut a = TestApp::with_camera().unwrap();
        let main = look(&a, "Main", 10, None);
        let b = look(&a, "B", 20, None);
        a.settings_set(&json!({"development": {"main_look": main}}))
            .unwrap();
        let front = chair_front(&a);
        // The command runs on a second app over the same data folder; `a` then shoots.
        let side = psm_integrations::App::open_with_adapter(
            a.app.paths.clone(),
            a.fake.clone(),
            a.clock.clone(),
            false,
            None,
            a.secrets.clone(),
        )
        .unwrap();
        let (tauri_app, w) = mock(side);
        let answer = call(
            &w,
            "template_container_look_set",
            json!({"containerId": front, "lookId": b, "requestId": null}),
        )
        .unwrap();
        assert_eq!(answer["containers"][0]["presets"]["look"], json!(b));
        drop(w);
        drop(tauri_app);
        let stored = templates(&a).get("Chair").unwrap().unwrap();
        assert_eq!(stored.containers[0].presets.look, Some(b));
        let (_, opened) = a.items().create_local("C3A", "C3A", "Chair", None).unwrap();
        a.sessions().activate(opened.session.id).unwrap();
        let path = a.arrival_photo(opened.session.id, "DSC00001.ARW").unwrap();
        let arrived = a
            .store()
            .photos_in_session(opened.session.id)
            .unwrap()
            .into_iter()
            .find(|p| p.raw_path == path)
            .unwrap();
        let slot = a.store().photo_place_row(arrived.id).unwrap().unwrap().slot;
        assert_eq!(slot, Some(1));
        let row = a.app.store.photo_develop(arrived.id).unwrap().unwrap();
        assert_eq!(row.look_id, Some(b));
    }

    #[test]
    fn ne10_c3b_settings_refuse_a_main_look_that_does_not_exist() {
        let mut a = TestApp::with_fake_document().unwrap();
        let main = look(&a, "Main", 10, None);
        a.settings_set(&json!({"development": {"main_look": main}}))
            .unwrap();
        let (_dir, t) = ipc(a);
        let error = call(
            &t.w,
            "settings_set",
            json!({"patch": {"development": {"main_look": 987654}}}),
        )
        .unwrap_err();
        assert_eq!(error["code"], json!("invalid_data"));
        let stored = call(&t.w, "settings_get", json!({})).unwrap();
        assert_eq!(stored["development"]["main_look"], json!(main));
    }

    // NE10·C7 — the reference photo's Before / After

    #[test]
    fn ne10_c7a_look_get_asks_the_lane_for_before_and_after_and_announces_both() {
        let a = TestApp::with_fake_document().unwrap();
        let matched: Vec<f64> = (0..30).map(|k| f64::from(k) / 32.0).collect();
        let id = look(&a, "A", 20, Some(&matched));
        let reference = photo(&a, "REF");
        a.app
            .develop_service
            .look_set_reference(id, Some(reference))
            .unwrap();
        // A full-size background render of the photo waits on the lane first.
        let ShadowStart::Render { spec, .. } =
            a.app.develop_service.shadow_start(reference).unwrap()
        else {
            panic!("nothing to render");
        };
        let (_dir, t) = ipc(a);
        while t.lane.pump().unwrap() {}
        let mut background = LaneRequest::new(
            reference,
            LanePurpose::Background,
            RenderSpec {
                purpose: RenderPurpose::Output,
                ..*spec
            },
            Box::new(|_| {}),
        );
        background.durable = true;
        t.lane.request(background);
        let (calls, events) = (t.engine.calls().len(), t.events.0.lock().unwrap().len());
        let detail = call(&t.w, "look_get", json!({"id": id})).unwrap();
        let reference_dto = &detail["reference"];
        assert_eq!(reference_dto["photo_id"], json!(reference));
        assert_eq!(t.engine.calls().len(), calls, "answered before any render");
        while t.lane.pump().unwrap() {}
        let served = t.engine.calls()[calls..].to_vec();
        // `visible_preview` is served before the background render queued earlier.
        assert_eq!(
            served.iter().map(|(_, f)| f.purpose).collect::<Vec<_>>(),
            [
                RenderPurpose::Preview,
                RenderPurpose::Preview,
                RenderPurpose::Output
            ]
        );
        let asked: Vec<_> = served[..2]
            .iter()
            .map(|(_, finish)| finish.recipe.clone())
            .collect();
        // Before: the baseline only (no look: contrast at its default, no matched).
        assert_eq!(asked[0].develop["contrast"], json!(0));
        assert_eq!(asked[0].matched, None);
        // After: the look's newest revision, matched included.
        assert_eq!(asked[1].develop["contrast"], json!(20));
        assert_eq!(asked[1].matched.as_ref().map(Vec::len), Some(30));
        let rendered: Vec<(i64, String, String)> = t.events.0.lock().unwrap()[events..]
            .iter()
            .filter_map(|e| match e {
                AppEvent::DevelopRendered {
                    photo_id,
                    render12,
                    url,
                } => Some((*photo_id, render12.clone(), url.clone())),
                _ => None,
            })
            .collect();
        let address = |which: &str| {
            (
                reference,
                reference_dto[which]["render12"]
                    .as_str()
                    .unwrap()
                    .to_owned(),
                reference_dto[which]["url"].as_str().unwrap().to_owned(),
            )
        };
        assert_eq!(rendered, vec![address("before"), address("after")]);
        for (_, render12, url) in &rendered {
            assert!(url.ends_with(render12.as_str()));
        }
        assert_ne!(rendered[0].1, rendered[1].1);
    }
}

// --- NE16 (book `10M` MC-ND13 §2, §6–§8, `10D` MC-29): `perspective_set` and
// `perspective_clear` through Tauri's IPC ---

mod ne16 {
    use crate::{commands, state::AppState};
    use psm_core::{
        domain::{
            composition::{Flip, Frame, Perspective, Rect, Shape},
            photo::Classification,
        },
        mechanisms::{
            canon::canon,
            composition::refit_rect_in,
            perspective::{
                default_rect_in, map_rect_corners, perspective_frame, turned_point, turned_region,
            },
        },
    };
    use psm_testkit::{TestApp, fake_develop::SyntheticScene};
    use serde_json::{Value, json};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
    use tauri::{
        ipc::{CallbackFn, InvokeBody, InvokeResponseBody},
        webview::InvokeRequest,
    };

    type Window = tauri::WebviewWindow<tauri::test::MockRuntime>;

    /// The scene's size and the fake camera's 35 mm focal length.
    const SOURCE: Frame = Frame { w: 600, h: 400 };
    const F35: f64 = 35.0;
    /// A convex point set §2 accepts (a sideboard front seen from the left and above).
    const POINTS: [[f64; 2]; 4] = [[0.2, 0.25], [0.8, 0.2], [0.78, 0.75], [0.25, 0.72]];
    /// The same set with the top-left point moved.
    const MOVED: [[f64; 2]; 4] = [[0.15, 0.22], [0.8, 0.2], [0.78, 0.75], [0.25, 0.72]];

    struct Ipc {
        _dir: tempfile::TempDir,
        _app: tauri::App<tauri::test::MockRuntime>,
        window: Window,
        photo: i64,
        session: i64,
    }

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

    /// One Main photo in session `K`, developed natively (`native`) or by Capture One; framed by
    /// hand (`hand`: a free rect) or left at its default; the session published (`published`).
    fn setup(native: bool, hand: bool, published: bool) -> Ipc {
        let mut a = TestApp::with_fake_document().unwrap();
        if native {
            a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
                .unwrap();
        }
        let session = a
            .items()
            .create_local("K", "K", "Sideboard", None)
            .unwrap()
            .1
            .session
            .id;
        let path = SyntheticScene::new(SOURCE.w as u32, SOURCE.h as u32)
            .write(&a.capture_root().join("K"), "A")
            .unwrap();
        let raw = canon(&path).unwrap();
        a.fake.add_image(&raw, &["A"], true);
        a.watcher_event(&path).unwrap();
        a.tick(1000).unwrap();
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        let photo: i64 = conn
            .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
                r.get(0)
            })
            .unwrap();
        a.review().classify(photo, Classification::Main).unwrap();
        if hand {
            let mut values = a.composition(photo).unwrap().values().unwrap();
            values.shape = Shape::Free;
            values.rect = Rect {
                x: 0.3,
                y: 0.3,
                w: 0.4,
                h: 0.4,
            };
            a.app.compositions.set(photo, values).unwrap();
        }
        if published {
            a.mark_published(session).unwrap();
        }
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![
                commands::compositions::perspective_set,
                commands::compositions::perspective_clear,
                commands::history::history_undo,
                commands::sessions::session_get,
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
            .build()
            .unwrap();
        Ipc {
            _dir: dir,
            _app: tauri_app,
            window,
            photo,
            session,
        }
    }
    fn view(t: &Ipc) -> Value {
        call(&t.window, "session_get", json!({"sessionId": t.session})).unwrap()
    }
    fn stored(t: &Ipc) -> Value {
        view(t)["photos"][0]["composition"].clone()
    }
    fn revision(c: &Value) -> i64 {
        c["revision"].as_i64().unwrap()
    }
    fn set(t: &Ipc, points: [[f64; 2]; 4], revision: i64) -> Result<Value, Value> {
        call(
            &t.window,
            "perspective_set",
            json!({"photoId": t.photo, "points": points, "aspect": 1.0, "revision": revision}),
        )
        .map(|answer| answer["composition"].clone())
    }
    fn clear(t: &Ipc, revision: i64) -> Value {
        call(
            &t.window,
            "perspective_clear",
            json!({"photoId": t.photo, "revision": revision}),
        )
        .unwrap()["composition"]
            .clone()
    }
    fn rect_of(c: &Value) -> Rect {
        serde_json::from_value(c["rect"].clone()).unwrap()
    }
    /// Equal to 1e-12: the IPC's JSON parse is not always the shortest round trip of an `f64`.
    fn same(a: Rect, b: Rect) -> bool {
        [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)]
            .iter()
            .all(|(p, q)| (p - q).abs() <= 1e-12)
    }
    fn frame(points: [[f64; 2]; 4]) -> psm_core::mechanisms::perspective::PerspectiveFrame {
        perspective_frame(
            &Perspective {
                points,
                aspect: 1.0,
            },
            SOURCE,
            Some(F35),
        )
        .unwrap()
    }
    /// The default 1:1 framing of `points`' perspective frame (MC-ND13 §6).
    fn default_in(points: [[f64; 2]; 4]) -> Rect {
        let pf = frame(points);
        default_rect_in(
            psm_core::domain::composition::CompositionKind::Normal,
            Shape::Square,
            psm_core::domain::composition::Orientation::Named,
            pf.frame,
            &turned_region(&pf.valid, pf.frame, 0, Flip::None),
            turned_point(pf.rectangle_centre(), pf.frame, 0, Flip::None),
        )
    }
    /// §7 row 1's proposal for the hand framing `before` carried from `old` to `new`.
    fn proposal(before: &Value, old: Option<[[f64; 2]; 4]>, new: Option<[[f64; 2]; 4]>) -> Rect {
        let (old, new) = (old.map(frame), new.map(frame));
        let mut values = psm_core::domain::composition::CompositionValues {
            kind: psm_core::domain::composition::CompositionKind::Normal,
            shape: Shape::Free,
            orientation: psm_core::domain::composition::Orientation::Named,
            quarter_turns: 0,
            flip: Flip::None,
            straighten: 0.0,
            rect: rect_of(before),
        };
        values.rect = map_rect_corners(&values, old.as_ref(), new.as_ref(), SOURCE).unwrap();
        let target = new.as_ref().map_or(SOURCE, |pf| pf.frame);
        refit_rect_in(&values, target, new.as_ref().map(|pf| pf.valid.as_slice()))
    }
    /// A composition without the members every save moves (revision, time).
    fn unversioned(c: &Value) -> Value {
        let mut c = c.clone();
        let o = c.as_object_mut().unwrap();
        o.remove("revision");
        o.remove("updated_at");
        c
    }

    #[test]
    fn ne16_c5a_set_on_a_default_framing_remakes_the_default_and_undoes_in_one_step() {
        let t = setup(true, false, false);
        let before = stored(&t);
        let after = set(&t, POINTS, revision(&before)).unwrap();
        assert_eq!(revision(&after), revision(&before) + 1);
        assert_eq!(after["state"], "ok");
        assert_eq!(after["origin"], "default");
        assert_eq!(after["perspective"]["points"], json!(POINTS));
        let pf = frame(POINTS);
        assert_eq!(after["frame"], json!({"w": pf.frame.w, "h": pf.frame.h}));
        assert!(same(rect_of(&after), default_in(POINTS)), "{after}");
        call(&t.window, "history_undo", json!({"sessionId": t.session})).unwrap();
        let undone = stored(&t);
        assert_eq!(unversioned(&undone), unversioned(&before));
        assert_eq!(revision(&undone), revision(&after) + 1);
    }

    #[test]
    fn ne16_c5b_set_on_a_hand_framing_asks_for_review_with_the_mapped_proposal() {
        let t = setup(true, true, false);
        let before = stored(&t);
        let after = set(&t, POINTS, revision(&before)).unwrap();
        assert_eq!(after["state"], "needs_review");
        assert_eq!(after["review_reason"], "geometry");
        assert_eq!(after["origin"], "user");
        assert!(
            same(rect_of(&after), proposal(&before, None, Some(POINTS))),
            "{after}"
        );
    }

    #[test]
    fn ne16_c5c_changing_and_clearing_follow_the_same_row() {
        // origin = default: the default is made again in each new frame.
        let t = setup(true, false, false);
        let first = set(&t, POINTS, revision(&stored(&t))).unwrap();
        let moved = set(&t, MOVED, revision(&first)).unwrap();
        assert_eq!(moved["state"], "ok");
        assert!(same(rect_of(&moved), default_in(MOVED)), "{moved}");
        let cleared = clear(&t, revision(&moved));
        assert!(cleared.get("perspective").is_none());
        assert_eq!(cleared["frame"], json!({"w": SOURCE.w, "h": SOURCE.h}));
        assert_eq!(cleared["state"], "ok");
        let default = psm_core::mechanisms::composition::default_rect(
            psm_core::domain::composition::CompositionKind::Normal,
            Shape::Square,
            psm_core::domain::composition::Orientation::Named,
            SOURCE,
        );
        assert!(same(rect_of(&cleared), default), "{cleared}");
        // origin = user: each change asks for review with its own proposal.
        let t = setup(true, true, false);
        let first = set(&t, POINTS, revision(&stored(&t))).unwrap();
        let moved = set(&t, MOVED, revision(&first)).unwrap();
        assert_eq!(moved["state"], "needs_review");
        assert_eq!(moved["review_reason"], "geometry");
        assert!(
            same(rect_of(&moved), proposal(&first, Some(POINTS), Some(MOVED))),
            "{moved}"
        );
        let cleared = clear(&t, revision(&moved));
        assert_eq!(cleared["state"], "needs_review");
        assert_eq!(cleared["review_reason"], "geometry");
        assert!(
            same(rect_of(&cleared), proposal(&moved, Some(MOVED), None)),
            "{cleared}"
        );
    }

    #[test]
    fn ne16_c5d_refused_points_and_a_capture_one_photo_change_nothing() {
        let t = setup(true, false, false);
        let before = stored(&t);
        // C1(b)'s self-crossing set: two points swapped.
        let crossed = [[0.2, 0.25], [0.78, 0.75], [0.8, 0.2], [0.25, 0.72]];
        let refused = set(&t, crossed, revision(&before)).unwrap_err();
        assert_eq!(refused["code"], "perspective_invalid");
        assert_eq!(stored(&t), before);

        let c1 = setup(false, false, false);
        let before = stored(&c1);
        let refused = set(&c1, POINTS, revision(&before)).unwrap_err();
        assert_eq!(refused["code"], "invalid_value");
        assert_eq!(stored(&c1), before);
    }

    #[test]
    fn ne16_c5e_a_perspective_change_makes_a_published_session_dirty() {
        let t = setup(true, false, true);
        assert_eq!(view(&t)["session"]["dirty"], false);
        set(&t, POINTS, revision(&stored(&t))).unwrap();
        assert_eq!(view(&t)["session"]["dirty"], true);
    }
}

// --- SC1 (master plan §4.8; book `10M` MC-SR7 §1, `10L` SR17): the studio commands through Tauri's
// IPC: Retake wide plate (`plate_arm`), `studio_get`, the sets ---

#[cfg(test)]
mod sc1 {
    use crate::{commands, state::AppState};
    use psm_core::events::AppEvent;
    use psm_testkit::{TestApp, test_app::CollectingEventSink};
    use serde_json::{Value, json};
    use std::{path::PathBuf, sync::Arc};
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

    struct Ipc {
        _dir: tempfile::TempDir,
        _app: tauri::App<tauri::test::MockRuntime>,
        w: Window,
        events: Arc<CollectingEventSink>,
        db: PathBuf,
        /// The active session and another one.
        s: i64,
        other: i64,
    }
    impl Ipc {
        fn studio_changed(&self) -> usize {
            self.events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, AppEvent::StudioChanged))
                .count()
        }
        /// (open arms, every arm's `ended_by` in id order).
        fn arms(&self) -> (i64, Vec<Option<String>>) {
            let conn = rusqlite::Connection::open(&self.db).unwrap();
            let open = conn
                .query_row(
                    "SELECT COUNT(*) FROM plate_arms WHERE ended_at IS NULL",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            let mut statement = conn
                .prepare("SELECT ended_by FROM plate_arms ORDER BY id")
                .unwrap();
            let ended = statement
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            (open, ended)
        }
    }

    fn setup() -> Ipc {
        let a = TestApp::new().unwrap();
        let session = |sku: &str| {
            a.items()
                .create_local(sku, sku, "Chair", None)
                .unwrap()
                .1
                .session
                .id
        };
        let other = session("SC1-OTHER");
        let s = session("SC1-S");
        a.sessions().activate(s).unwrap();
        let (events, db) = (a.events.clone(), a.app.paths.db());
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![
                commands::studio::studio_get,
                commands::studio::plate_arm,
                commands::studio::plate_arm_cancel,
                commands::studio::studio_set_name,
                commands::studio::studio_set_active,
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
            events,
            db,
            s,
            other,
        }
    }

    #[test]
    fn sc1_c1a_retake_wide_plate_arms_the_active_set_once() {
        let t = setup();
        let before = call(&t.w, "studio_get", json!({})).unwrap();
        assert_eq!(before["armed"], false);
        assert_eq!(before["armed_session_id"], Value::Null);
        assert_eq!(before["set"]["name"], "Studio");
        assert_eq!(before["set"]["active"], true);
        assert_eq!(
            before["wide_plate"],
            json!({"state": "missing", "taken_at": null, "preview_path": null})
        );
        let changed = t.studio_changed();
        let answer = call(&t.w, "plate_arm", json!({"sessionId": t.s})).unwrap();
        assert_eq!(t.studio_changed(), changed + 1);
        let view = call(&t.w, "studio_get", json!({})).unwrap();
        assert_eq!(answer, view);
        assert_eq!(view["armed"], true);
        assert_eq!(view["armed_session_id"], json!(t.s));
        assert_eq!(t.arms(), (1, vec![None]));
    }

    #[test]
    fn sc1_c1a_arming_another_session_is_refused() {
        let t = setup();
        let refused = call(&t.w, "plate_arm", json!({"sessionId": t.other})).unwrap_err();
        assert_eq!(refused["code"], "invalid_value");
        assert_eq!(t.arms(), (0, vec![]));
        assert_eq!(call(&t.w, "studio_get", json!({})).unwrap()["armed"], false);
    }

    #[test]
    fn sc1_c1a_a_rename_persists_and_one_set_is_active() {
        let t = setup();
        let first = call(&t.w, "studio_get", json!({})).unwrap()["set"]["id"]
            .as_i64()
            .unwrap();
        call(
            &t.w,
            "studio_set_name",
            json!({"setId": first, "name": "Wall"}),
        )
        .unwrap();
        assert_eq!(
            call(&t.w, "studio_get", json!({})).unwrap()["set"]["name"],
            "Wall"
        );
        // L15: a second set, written by the test.
        let conn = rusqlite::Connection::open(&t.db).unwrap();
        conn.execute(
            "INSERT INTO studio_sets(name,active,rev,created_at) VALUES ('Table',0,0,0)",
            [],
        )
        .unwrap();
        let second = conn.last_insert_rowid();
        let view = call(&t.w, "studio_set_active", json!({"setId": second})).unwrap();
        assert_eq!(view["set"]["id"], json!(second));
        let active: Vec<i64> = view["sets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|set| set["active"] == true)
            .map(|set| set["id"].as_i64().unwrap())
            .collect();
        assert_eq!(active, vec![second]);
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM studio_sets WHERE active=1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(rows, 1);
        assert_eq!(
            view["sets"]
                .as_array()
                .unwrap()
                .iter()
                .find(|set| set["id"] == json!(first))
                .unwrap()["name"],
            "Wall"
        );
    }

    #[test]
    fn sc1_c1b_a_second_arm_ends_the_first() {
        let t = setup();
        call(&t.w, "plate_arm", json!({"sessionId": t.s})).unwrap();
        let view = call(&t.w, "plate_arm", json!({"sessionId": t.s})).unwrap();
        assert_eq!(view["armed"], true);
        let (open, ended) = t.arms();
        assert_eq!(open, 1);
        assert_eq!(ended, vec![Some("cancel".to_owned()), None]);
        // Cancel ends it.
        let view = call(&t.w, "plate_arm_cancel", json!({})).unwrap();
        assert_eq!(view["armed"], false);
        assert_eq!(t.arms().0, 0);
    }
}

/// SC3 (`plans/SC3_finders_and_methods.md`; book `10M` MC-SR9 §6–§7, `10L` §Domain model, SR17):
/// rows C1(a) and C6(a) through Tauri's IPC — the roller kinds and the set's method order, each
/// change announced by `studio_changed` and read back by `studio_get`.
mod sc3 {
    use crate::{commands, state::AppState};
    use psm_core::events::AppEvent;
    use psm_testkit::{TestApp, test_app::CollectingEventSink};
    use serde_json::{Value, json};
    use std::sync::Arc;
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

    struct Ipc {
        _dir: tempfile::TempDir,
        _app: tauri::App<tauri::test::MockRuntime>,
        w: Window,
        events: Arc<CollectingEventSink>,
        db: std::path::PathBuf,
    }
    impl Ipc {
        /// The active set's stored `(methods, rev)`.
        fn stored_order(&self) -> (String, i64) {
            rusqlite::Connection::open(&self.db)
                .unwrap()
                .query_row(
                    "SELECT methods, rev FROM studio_sets WHERE active=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap()
        }
        fn studio_changed(&self) -> usize {
            self.events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, AppEvent::StudioChanged))
                .count()
        }
    }

    fn setup() -> Ipc {
        let a = TestApp::new().unwrap();
        let (events, db) = (a.events.clone(), a.app.paths.db());
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![
                commands::studio::studio_get,
                commands::studio::studio_set_methods,
                commands::studio::roller_kind_create,
                commands::studio::roller_kind_save,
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
            events,
            db,
        }
    }

    /// SC3·C1(a): a kind "Violet roller", 60 mm, finders `[colour, location]`; then its hue band
    /// saved → `role = roller`, `threshold = 0.8`, `rev` 1 then 2; `studio_changed` each time.
    #[test]
    fn sc3_c1a_roller_kind_create_then_save() {
        let t = setup();
        let created = call(
            &t.w,
            "roller_kind_create",
            json!({"kind": {"name": "Violet roller", "height_mm": 60.0, "finders": ["colour", "location"]}}),
        )
        .unwrap();
        assert_eq!(t.studio_changed(), 1);
        let kind = &created["roller_kinds"][0];
        assert_eq!(created["roller_kinds"].as_array().unwrap().len(), 1);
        assert_eq!(kind["name"], "Violet roller");
        assert_eq!(kind["height_mm"], 60.0);
        assert_eq!(kind["finders"], json!(["colour", "location"]));
        assert_eq!(kind["role"], "roller");
        assert_eq!(kind["threshold"], 0.8);
        assert_eq!(kind["rev"], 1);

        let id = kind["id"].clone();
        call(
            &t.w,
            "roller_kind_save",
            json!({"kindId": id, "kind": {
                "name": "Violet roller", "height_mm": 60.0, "finders": ["colour", "location"],
                "params": {"colour": {"hue_from": 270.0, "hue_to": 290.0, "min_saturation": 0.3}}
            }}),
        )
        .unwrap();
        assert_eq!(t.studio_changed(), 2);
        let read = call(&t.w, "studio_get", json!({})).unwrap();
        let kind = &read["roller_kinds"][0];
        assert_eq!(kind["rev"], 2);
        assert_eq!(kind["role"], "roller");
        assert_eq!(kind["threshold"], 0.8);
        assert_eq!(
            kind["params"]["colour"],
            json!({"hue_from": 270.0, "hue_to": 290.0, "min_saturation": 0.3})
        );
    }

    /// SC3·C6(a): a new set's order is `["surround"]`; `["plate", "surround"]` is refused
    /// (`invalid_data`: `plate` is reserved), so are `["surround", "surround"]` and `["magic"]`;
    /// `["surround"]` is stored.
    #[test]
    fn sc3_c6a_studio_set_methods_refuses_plate_repeats_and_unknown_names() {
        let t = setup();
        let fresh = call(&t.w, "studio_get", json!({})).unwrap();
        assert_eq!(fresh["set"]["methods"], json!(["surround"]));
        for order in [
            json!(["plate", "surround"]),
            json!(["surround", "surround"]),
            json!(["magic"]),
        ] {
            let refused = call(&t.w, "studio_set_methods", json!({"order": order})).unwrap_err();
            assert_eq!(refused["code"], "invalid_data", "{order}: {refused}");
        }
        let refused = call(
            &t.w,
            "studio_set_methods",
            json!({"order": ["plate", "surround"]}),
        )
        .unwrap_err();
        assert!(
            refused.to_string().contains("plate is reserved"),
            "{refused}"
        );
        assert_eq!(t.studio_changed(), 0, "a refused order announces nothing");
        assert_eq!(
            t.stored_order(),
            (r#"["surround"]"#.to_owned(), 1),
            "nothing written"
        );
        let stored = call(&t.w, "studio_set_methods", json!({"order": ["surround"]})).unwrap();
        assert_eq!(stored["set"]["methods"], json!(["surround"]));
        assert_eq!(
            t.stored_order(),
            (r#"["surround"]"#.to_owned(), 2),
            "written: rev 2"
        );
        assert_eq!(t.studio_changed(), 1);
        let read = call(&t.w, "studio_get", json!({})).unwrap();
        assert_eq!(read["set"]["methods"], json!(["surround"]));
    }
}

// --- SC4·C8(a): `cleanup_get` through Tauri's IPC ---
mod sc4 {
    use crate::{commands, state::AppState};
    use psm_core::{
        domain::studio::{ColourParams, LocationParams, RollerKindDraft, RollerParams},
        mechanisms::canon::canon,
        ports::{clock::Clock, studio::StudioStore},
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

    /// SC3's two-roller scene (a table on two violet rollers, 1280 × 800) shot natively, a violet
    /// kind in the active set, clean-up switched on (SC4 interim rule) and decided.
    fn two_roller_photo() -> (TestApp, i64) {
        let mut a = TestApp::with_fake_document().unwrap();
        a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
            .unwrap();
        let s = a
            .items()
            .create_local("SC4-IPC", "SC4-IPC", "Table", None)
            .unwrap()
            .1
            .session
            .id;
        a.sessions().activate(s).unwrap();
        let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
        a.app
            .store
            .roller_kind_insert(
                set.id,
                &RollerKindDraft {
                    name: "Violet roller".into(),
                    height_mm: 60.0,
                    finders: vec!["colour".into(), "location".into()],
                    params: RollerParams {
                        colour: Some(ColourParams {
                            hue_from: 270.0,
                            hue_to: 290.0,
                            min_saturation: 0.3,
                        }),
                        location: Some(LocationParams { radius_px: 30.0 }),
                        ..RollerParams::default()
                    },
                    threshold: None,
                },
            )
            .unwrap();
        let red = [250, 20, 20];
        let violet = [137, 54, 179];
        let path = SyntheticScene::new(1280, 800)
            .with_field(400, 300, 480, 260, red)
            .with_field(420, 560, 24, 80, red)
            .with_field(836, 560, 24, 80, red)
            .with_field(412, 640, 40, 24, violet)
            .with_field(828, 640, 40, 24, violet)
            .write(&a.capture_root().join("SC4-IPC"), "PHOTO")
            .unwrap();
        let raw = canon(&path).unwrap();
        a.fake.add_image(&raw, &["PHOTO"], true);
        a.watcher_event(&path).unwrap();
        a.tick(1000).unwrap();
        let id: i64 = rusqlite::Connection::open(a.app.paths.db())
            .unwrap()
            .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
                r.get(0)
            })
            .unwrap();
        a.app
            .store
            .cleanup_enable(id, set.id, true, a.clock.now_ms())
            .unwrap();
        a.tick(0).unwrap();
        (a, id)
    }

    /// SC4·C8(a): `cleanup_get` on the two-roller scene → `status = applied`; two found regions,
    /// each with its finders, confidence and method, as fractions of the frame; the summary counts
    /// 2 rollers, both rebuilt.
    #[test]
    fn sc4_c8a_cleanup_get_shows_the_two_rollers() {
        let (a, id) = two_roller_photo();
        let TestApp { dir, app, .. } = a;
        let tauri_app = mock_builder()
            .manage(AppState::new(app))
            .invoke_handler(tauri::generate_handler![commands::studio::cleanup_get])
            .build(mock_context(noop_assets()))
            .unwrap();
        let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
            .build()
            .unwrap();
        let view = call(&w, "cleanup_get", json!({"photoId": id})).unwrap();
        assert_eq!(view["photo_id"], json!(id));
        assert_eq!(view["enabled"], true);
        assert_eq!(view["status"], "applied", "{view}");
        assert_eq!(view["reasons"], json!([]));
        let found = view["found"].as_array().unwrap();
        assert_eq!(found.len(), 2, "{view}");
        for (region, x) in found.iter().zip([412.0 / 1280.0, 828.0 / 1280.0]) {
            assert_eq!(region["finders"], json!(["colour"]));
            assert!(region["confidence"].as_f64().unwrap() >= 0.8, "{region}");
            assert_eq!(region["method"], "surround@1");
            let fx = region["x"].as_f64().unwrap();
            assert!((fx - x).abs() < 0.01, "{region}");
            assert!(
                (region["y"].as_f64().unwrap() - 0.8).abs() < 0.01,
                "{region}"
            );
            assert!(region["w"].as_f64().unwrap() > 0.02, "{region}");
        }
        assert_eq!(
            view["summary"],
            json!({"rollers": 2, "rebuilt": 2, "unresolved": 0})
        );
        let missing = call(&w, "cleanup_get", json!({"photoId": 999_999})).unwrap_err();
        assert_eq!(missing["code"], "not_found", "{missing}");
        drop(dir);
    }
}
