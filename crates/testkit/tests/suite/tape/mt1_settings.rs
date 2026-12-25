use super::{counted, round_rule, table};
use psm_core::domain::{
    measuring::{Page, View},
    tape::{DisconnectedReason, NeedsActionReason, TapeSettings, TapeStatus},
};
use psm_core::ports::clock::Clock;
use psm_integrations::measuring::{self, MeasuringRuntime, no_tape::NoTape};
use psm_testkit::{
    fake_tape::TapeCall,
    tape::{DEVICE, TestTape},
};
use serde_json::json;
use std::sync::{Arc, Mutex};

#[test]
fn mt1_c16a_rebuild_keeps_the_run_and_writes_through_new_handles() {
    let (a, old_t, session, item) = table();
    drop(old_t);
    let app = Arc::new(Mutex::new(a));
    let mut t = TestTape::start_following(app.clone());
    t.runtime.open(View::Mac, session).unwrap();
    t.press(1, 1_205_000);
    app.lock().unwrap().clock.advance(500);
    t.wake();
    let before = t.runtime.snapshot().run.unwrap();
    let old_store = app.lock().unwrap().app.handles().store;
    app.lock()
        .unwrap()
        .settings_set(&json!({"sku_prefix":"TB"}))
        .unwrap();
    let new_store = app.lock().unwrap().app.handles().store;
    assert!(!Arc::ptr_eq(&old_store, &new_store));
    let after = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (after.run_id, after.page, after.position.clone()),
        (before.run_id, before.page, before.position.clone())
    );
    // The whole run, its steps and values included, is the one before the rebuild.
    assert_eq!(after, before);
    assert_eq!(after.steps[0].value.as_deref(), Some("121"));
    t.press(2, 455_000);
    assert_eq!(
        app.lock()
            .unwrap()
            .attributes(Some("shopify"))
            .values(item)
            .unwrap()
            .into_iter()
            .find(|v| v.key == "depth")
            .unwrap()
            .value,
        "\"46\""
    );
    assert_eq!(
        app.lock().unwrap().history().state(session).undo.as_deref(),
        Some("Measure Depth")
    );
}

#[test]
fn mt1_c16b_tape_status_never_moves_the_run() {
    let (a, mut t, session, _) = table();
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    let before = t.runtime.snapshot();
    let count = t
        .events()
        .iter()
        .filter(|e| matches!(e, psm_core::events::AppEvent::MeasuringChanged { .. }))
        .count();
    t.fake.status(TapeStatus::Reconnecting);
    t.pump();
    t.fake.status(TapeStatus::Disconnected {
        reason: DisconnectedReason::Away,
    });
    t.pump();
    t.fake.sync();
    t.pump();
    a.clock.advance(2_000);
    t.wake();
    t.fake.status(TapeStatus::Connected);
    t.pump();
    let after = t.runtime.snapshot();
    assert_eq!(after.run, before.run);
    assert_eq!(
        t.events()
            .iter()
            .filter(|e| matches!(e, psm_core::events::AppEvent::MeasuringChanged { .. }))
            .count(),
        count
    );
    assert_eq!(id, after.run.unwrap().run_id);
}

#[test]
fn mt1_c16c_no_tape_still_allows_typed_measurements() {
    let (a, _, session, item) = table();
    let mut handles = a.app.handles();
    handles.settings.integration = Some(json!({"kind":"shopify"}));
    let runtime = MeasuringRuntime::manual(
        Arc::new(NoTape::default()),
        Arc::new(move || Ok(handles.clone())),
        a.clock.clone(),
    );
    let id = runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    let run = runtime
        .type_value(id, "width", None, "88")
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.page, Page::Dimensions);
    assert_eq!(
        a.attributes(Some("shopify"))
            .values(item)
            .unwrap()
            .into_iter()
            .find(|v| v.key == "width")
            .unwrap()
            .value,
        "\"88\""
    );
    assert_eq!(
        runtime.tape_state().text,
        "No tape chosen — pick one in Settings › Tape"
    );
}

#[test]
fn mt1_c16d_reload_drops_the_mac_view() {
    let (_a, t, session, _) = table();
    t.runtime.open(View::Mac, session).unwrap();
    assert_eq!(
        t.runtime.window_loaded().unwrap().closed.unwrap().why,
        psm_core::domain::measuring::CloseReason::ViewsLeft
    );
}

#[test]
fn mt1_c17a_tape_setting_is_saved_without_rebuilding() {
    let (mut a, _, _, _) = table();
    let before = a.app.handles().store;
    a.settings_set(&json!({"tape":{"device_id":DEVICE,"name":"T1M"}}))
        .unwrap();
    assert!(Arc::ptr_eq(&before, &a.app.handles().store));
    let file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(a.app.paths.root.join("settings.json")).unwrap())
            .unwrap();
    assert_eq!(file["tape"], json!({"device_id":DEVICE,"name":"T1M"}));
}

#[test]
fn mt1_c17d_startup_tells_the_port_only_for_a_saved_choice() {
    let (a, t, _, _) = table();
    measuring::startup(&t.runtime, TapeSettings::default()).unwrap();
    assert!(t.fake.calls().is_empty());
    measuring::startup(
        &t.runtime,
        TapeSettings {
            device_id: Some(DEVICE.into()),
            name: Some("T1M".into()),
        },
    )
    .unwrap();
    assert_eq!(
        t.fake.calls(),
        vec![TapeCall::UseDevice(Some(DEVICE.into()))]
    );
    drop(a);
}

#[test]
fn mt1_c16e_health_reapplies_after_a_rebuild() {
    let (a, old_t, _, _) = table();
    drop(old_t);
    let app = Arc::new(Mutex::new(a));
    let mut t = TestTape::start_following(app.clone());
    t.fake.status(TapeStatus::NeedsAction {
        reason: NeedsActionReason::BluetoothOff,
    });
    t.pump();
    app.lock()
        .unwrap()
        .settings_set(&json!({"sku_prefix":"TB"}))
        .unwrap();
    t.wake();
    let report = app.lock().unwrap().app.health_check().unwrap();
    assert!(
        report
            .items
            .iter()
            .any(|i| i.code == "tape" && i.detail == "Measuring tape: Turn Bluetooth on")
    );
}

#[cfg(debug_assertions)]
#[test]
fn mt1_c20c_dev_tape_connects_scans_and_reconnects() {
    let (a, _, _, _) = table();
    let handles = a.app.handles();
    let dev = Arc::new(psm_integrations::measuring::dev_tape::DevTape::default());
    let runtime =
        MeasuringRuntime::manual(dev, Arc::new(move || Ok(handles.clone())), a.clock.clone());
    runtime
        .use_device(TapeSettings {
            device_id: Some(psm_integrations::measuring::dev_tape::DEV_ID.into()),
            name: Some("Development tape".into()),
        })
        .unwrap();
    assert_eq!(runtime.tape_state().status, TapeStatus::Connected);
    assert_eq!(runtime.tape_state().battery, Some(100));
    assert_eq!(
        runtime.tape_state().name.as_deref(),
        Some("Development tape")
    );
    runtime.scan(true);
    runtime.pump().unwrap();
    let candidates = runtime.candidates();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].device_id.as_deref(), Some("00000000000000d1"));
    assert_eq!(candidates[0].model.as_deref(), Some("T1M 16 ft"));
    assert_eq!(candidates[0].name, "Development tape");
    let seen = a.events.0.lock().unwrap().len();
    runtime.reconnect();
    runtime.pump().unwrap();
    assert_eq!(runtime.tape_state().status, TapeStatus::Connected);
    let statuses = a.events.0.lock().unwrap()[seen..]
        .iter()
        .filter_map(|e| match e {
            psm_core::events::AppEvent::TapeChanged { state } => Some(state.status),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        statuses,
        vec![TapeStatus::Reconnecting, TapeStatus::Connected]
    );
}

#[test]
fn mt1_c18a_every_run_change_emits_one_whole_increasing_snapshot() {
    let (a, mut t, session, _) = table();
    counted(&a);
    let seed = a.clock.now_ms().max(1) as u64 * 1_000;
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.runtime.continue_to_dimensions(id).unwrap();
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    t.press(2, 600_000);
    t.runtime.choose(id, "width", None).unwrap();
    t.runtime.done(id).unwrap();
    let snapshots = t
        .events()
        .into_iter()
        .filter_map(|e| {
            if let psm_core::events::AppEvent::MeasuringChanged { snapshot } = e {
                Some(*snapshot)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    // UCf: the count field no longer opens Properties. Continue is a no-op here.
    // open, press, the pause's move, press, choose, Done: one each.
    assert_eq!(snapshots.len(), 6);
    assert!(
        snapshots[..5]
            .iter()
            .all(|s| s.run.is_some() && s.closed.is_none())
    );
    assert_eq!(snapshots[0].run.as_ref().unwrap().page, Page::Dimensions);
    assert_eq!(
        snapshots[4].run.as_ref().unwrap().steps[1].value.as_deref(),
        Some("60")
    );
    assert!(snapshots[0].rev > seed);
    assert!(snapshots.windows(2).all(|pair| pair[0].rev < pair[1].rev));
    assert_eq!(
        snapshots.last().unwrap().closed.as_ref().unwrap().why,
        psm_core::domain::measuring::CloseReason::Done
    );
}

#[test]
fn mt1_c19ab_properties_adds_count_field_and_rejects_unrelated_field() {
    let (a, t, session, item) = table();
    round_rule(&a);
    counted(&a);
    let props = t.runtime.properties(session).unwrap();
    assert_eq!(props.item_type, "table");
    // The rule keys in rule order, then the count field (not a rule key).
    assert_eq!(
        props
            .fields
            .iter()
            .map(|f| f.key.as_str())
            .collect::<Vec<_>>(),
        vec!["shape", "material", "extensions"]
    );
    assert_eq!(props.fields[2].kind, "integer");
    // The item-type picker's own list (no shop here, so none).
    let mut handles = a.app.handles();
    handles.settings.integration = Some(json!({"kind":"shopify"}));
    assert_eq!(
        props.item_types,
        psm_integrations::session_actions::item_types(&handles).unwrap_or_default()
    );
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.runtime
        .field_set(id, "extensions", Some(json!(2)))
        .unwrap();
    assert_eq!(
        a.attributes(Some("shopify"))
            .values(item)
            .unwrap()
            .into_iter()
            .find(|v| v.key == "extensions")
            .unwrap()
            .value,
        "2"
    );
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Edit Extension count")
    );
    assert_eq!(
        t.runtime
            .field_set(id, "price", Some(json!(1)))
            .unwrap_err()
            .code(),
        "invalid_value"
    );
}

#[test]
fn mt1_c19d_header_uses_barcode_when_sku_is_empty() {
    let (a, t, session, item) = table();
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    assert_eq!(t.runtime.snapshot().run.unwrap().header.id_line, "T-1");
    t.runtime.done(id).unwrap();
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    conn.execute(
        "UPDATE items SET sku = '', barcode = '4006381333931' WHERE id = ?1",
        [item],
    )
    .unwrap();
    assert_eq!(
        t.runtime
            .open(View::Mac, session)
            .unwrap()
            .run
            .unwrap()
            .header
            .id_line,
        "4006381333931"
    );
}

#[test]
fn mt1_c19c_item_type_set_populates_properties_after_an_untyped_item() {
    let (a, t, session, item) = table();
    let guide = psm_core::services::dimension_guide::DimensionGuideService::new(a.store());
    let list_id = guide.get("table").unwrap().dimensions[3].id;
    guide
        .dimension_count_field(list_id, Some("extensions"), Some("shopify"))
        .unwrap();
    a.items().set_type(item, "").unwrap();
    let before = t.runtime.properties(session).unwrap();
    assert_eq!(before.item_type, "");
    assert!(before.fields.is_empty());
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    let after = t.runtime.item_type_set(id, "table").unwrap();
    assert_eq!(after.item_type, "table");
    assert_eq!(
        after
            .fields
            .iter()
            .map(|f| f.key.as_str())
            .collect::<Vec<_>>(),
        vec!["extensions"]
    );
}
