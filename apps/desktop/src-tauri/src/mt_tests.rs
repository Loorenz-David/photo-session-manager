//! MT1 command rows (master_plan_tape §4.5): the measuring and tape commands through Tauri's IPC,
//! over the real `MeasuringRuntime` with the fake tape (or the development tape).
use super::*;

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        tape::{NeedsActionReason, TapeStatus},
    },
    events::AppEvent,
    services::dimension_guide::DimensionGuideService,
};
use psm_integrations::measuring::MeasuringRuntime;
use psm_testkit::{
    TestApp,
    fake_tape::{FakeTape, TapeCall},
    tape::DEVICE,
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

/// An app with item type `table` (decimal `width`, `depth`; guide Width, Depth) and its session
/// active; answers the app, the session and the item.
fn table() -> (TestApp, i64, i64) {
    let a = TestApp::new().unwrap();
    let defs = [("width", "Width"), ("depth", "Depth")]
        .into_iter()
        .map(|(key, label)| Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Decimal,
            choices: vec![],
            validations: json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect();
    a.attributes(Some("shopify"))
        .import_definitions("shopify", defs)
        .unwrap();
    let guide = DimensionGuideService::new(a.store());
    for key in ["width", "depth"] {
        guide.dimension_add("table", key).unwrap();
    }
    let (item, session) = a
        .items()
        .create_local("T-1", "Table", "table", None)
        .unwrap();
    a.store()
        .set_active_session_id(Some(session.session.id))
        .unwrap();
    (a, session.session.id, item.id)
}

/// The runtime over the app's handles (the shop integration named, as the fixture's fields are).
fn runtime(a: &TestApp, port: Arc<dyn psm_core::ports::tape::TapePort>) -> Arc<MeasuringRuntime> {
    let mut handles = a.app.handles();
    handles.settings.integration = Some(json!({"kind": "shopify"}));
    MeasuringRuntime::manual(port, Arc::new(move || Ok(handles.clone())), a.clock.clone())
}

fn stored(store: &dyn psm_core::ports::store::Store, item: i64, key: &str) -> Option<Value> {
    psm_core::services::attributes::AttributesService::new(
        store,
        &psm_core::ports::clock::SystemClock,
        Some("shopify"),
    )
    .values(item)
    .unwrap()
    .into_iter()
    .find(|v| v.key == key)
    .and_then(|v| v.json())
}

#[test]
fn mt1_c17bc_choose_and_forget_save_the_slot_and_tell_the_port() {
    let a = TestApp::new().unwrap();
    let paths = a.app.paths.clone();
    let health = a.app.handles();
    let fake = Arc::new(FakeTape::default());
    let runtime = runtime(&a, fake.clone());
    let tape = runtime.clone();
    let TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .manage(commands::measuring::MeasuringState {
            runtime,
            #[cfg(debug_assertions)]
            dev: None,
        })
        .invoke_handler(tauri::generate_handler![
            commands::measuring::tape_choose,
            commands::measuring::tape_forget
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    let settings = || -> Value {
        serde_json::from_slice(&std::fs::read(paths.root.join("settings.json")).unwrap()).unwrap()
    };
    // C17(b): Use this tape.
    let chosen = call(
        &w,
        "tape_choose",
        json!({"deviceId": DEVICE, "name": "T1M"}),
    )
    .unwrap();
    assert_eq!(
        settings()["tape"],
        json!({"device_id": DEVICE, "name": "T1M"})
    );
    assert_eq!(
        fake.calls().last(),
        Some(&TapeCall::UseDevice(Some(DEVICE.into())))
    );
    assert_eq!(chosen, serde_json::to_value(tape.tape_state()).unwrap());
    assert_eq!(chosen["device_id"], DEVICE);
    assert_eq!(chosen["name"], "T1M");
    // C17(c): the tape is not found, then forgotten.
    fake.status(TapeStatus::NeedsAction {
        reason: NeedsActionReason::NotFound,
    });
    tape.pump().unwrap();
    let has_tape = || health.health.has("tape");
    assert!(has_tape());
    let forgotten = call(&w, "tape_forget", json!({})).unwrap();
    assert_eq!(settings()["tape"], json!({"device_id": null, "name": null}));
    assert_eq!(fake.calls().last(), Some(&TapeCall::UseDevice(None)));
    assert_eq!(forgotten["status"], "disconnected");
    assert_eq!(forgotten["reason"], "not_chosen");
    assert_eq!(forgotten["device_id"], Value::Null);
    assert!(!has_tape());
}

#[test]
fn mt1_c18b_measuring_get_equals_the_latest_event() {
    let (a, session, _) = table();
    let events = a.events.clone();
    let runtime = runtime(&a, Arc::new(FakeTape::default()));
    let TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .manage(commands::measuring::MeasuringState {
            runtime,
            #[cfg(debug_assertions)]
            dev: None,
        })
        .invoke_handler(tauri::generate_handler![
            commands::measuring::measuring_get,
            commands::measuring::measuring_open,
            commands::measuring::measuring_choose,
            commands::measuring::measuring_type,
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    let run =
        call(&w, "measuring_open", json!({"sessionId": session})).unwrap()["run"]["run_id"].clone();
    call(
        &w,
        "measuring_choose",
        json!({"runId": run, "key": "depth", "entry": null}),
    )
    .unwrap();
    call(
        &w,
        "measuring_type",
        json!({"runId": run, "key": "depth", "entry": null, "text": "45"}),
    )
    .unwrap();
    let changes = events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            AppEvent::MeasuringChanged { snapshot } => Some(snapshot.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(changes.len(), 3);
    let got = call(&w, "measuring_get", json!({})).unwrap();
    assert_eq!(got, serde_json::to_value(&changes[2]).unwrap());
    assert_eq!(got["run"]["steps"][1]["value"], "45");
}

#[test]
fn mt1_c20a_every_command_answers_its_type_and_is_registered() {
    let a = TestApp::new().unwrap();
    let runtime = runtime(&a, Arc::new(FakeTape::default()));
    let TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .manage(commands::measuring::MeasuringState {
            runtime,
            #[cfg(debug_assertions)]
            dev: None,
        })
        .invoke_handler(tauri::generate_handler![
            commands::measuring::measuring_get,
            commands::measuring::measuring_open,
            commands::measuring::measuring_close,
            commands::measuring::measuring_window_loaded,
            commands::measuring::measuring_continue,
            commands::measuring::measuring_back,
            commands::measuring::measuring_choose,
            commands::measuring::measuring_type,
            commands::measuring::measuring_count,
            commands::measuring::measuring_done,
            commands::measuring::measuring_properties,
            commands::measuring::measuring_field_set,
            commands::measuring::measuring_item_type_set,
            commands::measuring::tape_get,
            commands::measuring::tape_candidates,
            commands::measuring::tape_scan,
            commands::measuring::tape_reconnect,
            commands::measuring::tape_choose,
            commands::measuring::tape_forget,
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    // Reads answer their whole state.
    let snapshot = call(&w, "measuring_get", json!({})).unwrap();
    assert!(snapshot["rev"].as_u64().is_some());
    assert_eq!(snapshot["run"], Value::Null);
    let tape = call(&w, "tape_get", json!({})).unwrap();
    assert_eq!(tape["status"], "disconnected");
    assert_eq!(tape["text"], "No tape chosen — pick one in Settings › Tape");
    assert_eq!(call(&w, "tape_candidates", json!({})).unwrap(), json!([]));
    // A session that is not the active one.
    let open = call(&w, "measuring_open", json!({"sessionId": 999})).unwrap_err();
    assert_eq!(open["code"], "session_changed");
    // No run: every run action is `run_changed`.
    for (cmd, args) in [
        ("measuring_close", json!({"runId": 1})),
        ("measuring_continue", json!({"runId": 1})),
        ("measuring_back", json!({"runId": 1})),
        (
            "measuring_choose",
            json!({"runId": 1, "key": "width", "entry": null}),
        ),
        (
            "measuring_count",
            json!({"runId": 1, "key": "width", "count": 2}),
        ),
        ("measuring_done", json!({"runId": 1})),
        (
            "measuring_field_set",
            json!({"runId": 1, "key": "width", "value": "1"}),
        ),
        (
            "measuring_item_type_set",
            json!({"runId": 1, "itemType": "table"}),
        ),
        (
            "measuring_type",
            json!({"runId": 1, "key": "width", "entry": null, "text": "1"}),
        ),
    ] {
        let error = call(&w, cmd, args).unwrap_err();
        assert_eq!(error["code"], "run_changed", "{cmd}");
    }
    assert_eq!(
        call(&w, "measuring_properties", json!({"sessionId": 999})).unwrap_err()["code"],
        "not_found"
    );
    assert_eq!(
        call(&w, "measuring_window_loaded", json!({})).unwrap(),
        Value::Null
    );
    assert_eq!(
        call(&w, "tape_scan", json!({"on": true})).unwrap(),
        Value::Null
    );
    assert_eq!(call(&w, "tape_reconnect", json!({})).unwrap(), Value::Null);
    assert_eq!(
        call(
            &w,
            "tape_choose",
            json!({"deviceId": DEVICE, "name": "T1M"})
        )
        .unwrap()["device_id"],
        DEVICE
    );
    assert_eq!(
        call(&w, "tape_forget", json!({})).unwrap()["reason"],
        "not_chosen"
    );
    // The bindings are generated from `specta_builder()`'s list.
    let bindings = include_str!("../../src/services/bindings.ts");
    for cmd in [
        "measuring_get",
        "measuring_open",
        "measuring_close",
        "measuring_window_loaded",
        "measuring_continue",
        "measuring_back",
        "measuring_choose",
        "measuring_type",
        "measuring_count",
        "measuring_done",
        "measuring_properties",
        "measuring_field_set",
        "measuring_item_type_set",
        "tape_get",
        "tape_candidates",
        "tape_scan",
        "tape_reconnect",
        "tape_choose",
        "tape_forget",
        "tape_dev_press",
        "dimension_guide_count_field_set",
        "dimension_guide_set_count_field_set",
    ] {
        assert!(
            bindings.contains(&format!("\"{cmd}\"")),
            "binding missing {cmd}"
        );
    }
    for dto in [
        "MeasuringSnapshotDto",
        "MeasuringStepDto",
        "TapeStateDto",
        "TapeCandidateDto",
        "MeasuringPropertiesDto",
    ] {
        assert!(bindings.contains(dto), "binding missing {dto}");
    }
}

#[cfg(debug_assertions)]
#[test]
fn mt1_c20b_the_development_press_writes_live_and_a_stored_one_nothing() {
    let (a, session, item) = table();
    let store = a.app.store.clone();
    let dev = Arc::new(psm_integrations::measuring::dev_tape::DevTape::default());
    let runtime = runtime(&a, dev.clone());
    runtime
        .open(psm_core::domain::measuring::View::Mac, session)
        .unwrap();
    let TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .manage(commands::measuring::MeasuringState {
            runtime: runtime.clone(),
            dev: Some(dev),
        })
        .invoke_handler(tauri::generate_handler![
            commands::measuring::tape_dev_press
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    call(
        &w,
        "tape_dev_press",
        json!({"lengthUm": 1_205_000, "stored": false}),
    )
    .unwrap();
    assert_eq!(stored(store.as_ref(), item, "width"), Some(json!("121")));
    // Choose width again so a live press would rewrite it; a stored one must not.
    let run = runtime.snapshot().run.unwrap().run_id;
    runtime.choose(run, "width", None).unwrap();
    call(
        &w,
        "tape_dev_press",
        json!({"lengthUm": 900_000, "stored": true}),
    )
    .unwrap();
    assert_eq!(stored(store.as_ref(), item, "width"), Some(json!("121")));
    assert_eq!(runtime.tape_state().status, TapeStatus::Syncing);
}

/// The `<key>…</key> <string>…</string>` pairs of a plist dictionary, in order.
fn plist_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut rest = text;
    while let Some(k) = rest.find("<key>") {
        let after = &rest[k + 5..];
        let key_end = after.find("</key>").unwrap();
        let key = after[..key_end].to_string();
        let after = &after[key_end..];
        let v = after.find("<string>").unwrap() + 8;
        let value_end = after[v..].find("</string>").unwrap();
        pairs.push((key, after[v..v + value_end].to_string()));
        rest = &after[v + value_end..];
    }
    pairs
}

#[test]
fn mt5_c7c_info_plist_bluetooth_usage_and_existing_keys() {
    let pairs = plist_pairs(include_str!("../Info.plist"));
    let pairs: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            (
                "NSAppleEventsUsageDescription",
                "Session Manager controls Capture One to manage photo sessions and receive capture events."
            ),
            (
                "NSLocalNetworkUsageDescription",
                "Session Manager talks to your camera over the local network to control it and receive photos."
            ),
            (
                "NSBluetoothAlwaysUsageDescription",
                "Session Manager connects to your Bluetooth measuring tape to fill in dimensions."
            ),
        ]
    );
}

#[test]
fn mt5_c7d_startup_without_a_saved_tape_makes_no_bluetooth_link() {
    use psm_integrations::measuring::{PortKind, bind_port, reekon::adapter::POLL_MS, startup};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let count = Arc::new(AtomicUsize::new(0));
    let script = Arc::new(std::sync::Mutex::new(psm_testkit::fake_ble::Script::good()));
    let factory = psm_testkit::fake_ble::counting_factory(script, count.clone());
    let a = TestApp::new().unwrap();
    // The binding `run()` uses, with its worker thread.
    let port = bind_port(PortKind::Reekon, factory, a.clock.clone());
    let handles = a.app.handles();
    let runtime =
        MeasuringRuntime::manual(port, Arc::new(move || Ok(handles.clone())), a.clock.clone());
    startup(&runtime, psm_core::domain::tape::TapeSettings::default()).unwrap();
    runtime.pump().unwrap();
    // Several of the worker's steps.
    std::thread::sleep(std::time::Duration::from_millis(POLL_MS * 6));
    assert_eq!(count.load(Ordering::SeqCst), 0);
}

/// DS12·C5, C6, C8 (10I MC-MT15, MC-MT19, MC-MT20) through the commands: the sequence, the refused
/// Open session with its names, and the session's "Dimensions to take".
#[test]
fn ds12_c6d_the_mac_commands_begin_the_sequence_and_refuse_open_session() {
    let (mut a, session, item) = table();
    a.app.settings.integration = Some(json!({"kind": "shopify"}));
    a.attributes(Some("shopify"))
        .set_value(
            item,
            "width",
            json!("160"),
            psm_core::domain::attribute::Provenance::Human,
        )
        .unwrap();
    // The one exported view is drawn at width × depth.
    let templates = psm_core::services::templates::TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &psm_infra::imaging::ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = templates.create("table").unwrap();
    let template = templates.container_add(template.id, None).unwrap();
    let guide = DimensionGuideService::new(a.store());
    let top = guide
        .view_add("table", "Top", Some(template.containers[0].id), None)
        .unwrap()
        .views[0]
        .id;
    let drawn_at = psm_core::domain::dimension_guide::DrawnAt {
        horizontal: vec!["width".into()],
        vertical: vec!["depth".into()],
    };
    guide.view_drawn_at_set(top, Some(drawn_at)).unwrap();
    // No session is open.
    a.store().set_active_session_id(None).unwrap();
    let runtime = runtime(&a, Arc::new(FakeTape::default()));
    let TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .manage(commands::measuring::MeasuringState {
            runtime,
            #[cfg(debug_assertions)]
            dev: None,
        })
        .invoke_handler(tauri::generate_handler![
            commands::measuring::session_sequence_begin,
            commands::measuring::measuring_get,
            commands::measuring::measuring_type,
            commands::measuring::measuring_done,
            commands::sessions::session_get,
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    let to_take = || {
        call(&w, "session_get", json!({"sessionId": session})).unwrap()["dimensions_to_take"]
            .clone()
    };
    assert_eq!(to_take(), json!(["Depth"]));
    let begun = call(
        &w,
        "session_sequence_begin",
        json!({"sessionId": session, "from": "new_session"}),
    )
    .unwrap();
    assert_eq!(begun["page"], "dimensions");
    let run = &begun["measuring"]["run"];
    assert_eq!(
        (&run["origin"], &run["blocking"], &run["position"]["key"]),
        (&json!("new_session"), &json!(["Depth"]), &json!("depth"))
    );
    let refused = call(&w, "measuring_done", json!({"runId": run["run_id"]})).unwrap_err();
    assert_eq!(refused["code"], "values_missing");
    assert_eq!(refused["data"]["labels"], "Depth");
    assert_eq!(
        call(&w, "measuring_get", json!({})).unwrap(),
        begun["measuring"]
    );
    call(
        &w,
        "measuring_type",
        json!({"runId": run["run_id"], "key": "depth", "entry": null, "text": "45"}),
    )
    .unwrap();
    let done = call(&w, "measuring_done", json!({"runId": run["run_id"]})).unwrap();
    assert_eq!(done["run"], Value::Null);
    assert_eq!(to_take(), json!([]));
}
