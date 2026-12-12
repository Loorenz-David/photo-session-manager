//! MGCb U2: the search and Settings boundaries after removing the swatch.
use super::mg3_inputs::{activity_calls, report, session};
use super::mg6_phone::Phone;
use super::mg6_pick::{jpeg, with_images};
use super::mg6_search::{SEARCH, ask, keyed};
use psm_core::{
    domain::work::{PauseReasonChoice, Photographer, TrackerState},
    services::work::{SupplierSearch, WorkSettingsPatch},
};
use psm_infra::settings_file::Settings;
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, MANAGER_KEY, REASON, REASON_NAME, WORKER_A, WORKER_B},
};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

fn keys(value: &Json) -> BTreeSet<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}
fn photographer(id: &str) -> Photographer {
    Photographer {
        worker_id: id.into(),
        username: format!("name-{id}"),
    }
}
fn reason() -> PauseReasonChoice {
    PauseReasonChoice {
        id: REASON.into(),
        name: REASON_NAME.into(),
    }
}
fn slot(a: &TestApp) -> Json {
    Settings::open(&a.app.paths).unwrap().work_tracker.unwrap()
}
fn setup(a: &TestApp, people: Vec<Photographer>, current: Option<&str>, enabled: bool) {
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(people),
            current: Some(current.map(str::to_owned)),
            pause_reason: Some(Some(reason())),
            enabled: Some(enabled),
            ..Default::default()
        })
        .unwrap();
}

#[test]
fn mgcb_c6a_search_view_keeps_identity_and_ignores_upholstery() {
    let a = keyed();
    // The fake's real-shape ARMCHAIR has upholstery; parsing still yields a hit.
    let answer = ask(&a, "PSMT");
    let SupplierSearch::Hits { hits, .. } = answer else {
        panic!("expected hits")
    };
    assert_eq!(hits[0].sku.as_deref(), Some("PSMT-01"));
    for hit in &hits {
        let shown = serde_json::to_value(hit).unwrap();
        assert_eq!(
            keys(&shown),
            BTreeSet::from([
                "barcode",
                "category",
                "has_preview",
                "proposed_type",
                "sku",
                "supplier_id"
            ])
        );
    }
}

#[test]
fn mgcb_c6b_phone_hit_has_only_the_new_shape() {
    let a = keyed();
    let phone = Phone::new(&a);
    let body = phone.search("PSMT");
    let items = body["items"].as_array().unwrap();
    assert_eq!(items[0]["sku"], "PSMT-01");
    for item in items {
        assert_eq!(
            keys(item),
            BTreeSet::from([
                "barcode",
                "category",
                "folded",
                "kind",
                "proposed_type",
                "sku",
                "supplier_id"
            ])
        );
    }
}

#[test]
fn mgcb_c6c_generated_binding_has_only_preview() {
    let file = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/desktop/src/services/bindings.ts"
    ))
    .unwrap();
    for side in ["Deserialize", "Serialize"] {
        let hit = file
            .split(&format!("export type SupplierHitDto_{side} = {{"))
            .nth(1)
            .unwrap()
            .split("};")
            .next()
            .unwrap();
        assert!(hit.contains("has_preview"), "{hit}");
        assert!(
            !hit.contains("upholstery") && !hit.contains("has_swatch"),
            "{hit}"
        );
    }
    assert!(!file.contains("SupplierUpholsteryDto"));
    assert!(file.contains("export type SupplierImageDto = \"preview\";"));
}

#[test]
fn mgcb_c7b_phone_refuses_swatch_like_any_unknown_kind() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let phone = Phone::new(&a);
    phone.search("PSMT");
    let path = |which| {
        format!("/api/phone/v1/items/search/manager/image?q=PSMT&supplier_id=itm_1&which={which}")
    };
    let swatch = phone.send("GET", &path("swatch"), None);
    let other = phone.send("GET", &path("other"), None);
    assert_eq!(swatch, other);
    assert_ne!(swatch.0, 200);
    assert!(a.fake_manager().calls_to("/s1.png").is_empty());
    let preview = phone.send("GET", &path("preview"), None);
    assert_eq!(preview.0, 200);
    assert!(
        preview.1["data_url"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
}

#[test]
fn mgcb_c8a_legacy_one_photographer_reads_as_shooting() {
    let a = TestApp::with_manager().unwrap();
    setup(&a, vec![photographer(WORKER_A)], None, false);
    let mut stored = Settings::open(&a.app.paths).unwrap();
    stored.work_tracker.as_mut().unwrap()["current"] = Json::Null;
    Settings::set(&a.app.paths, &stored).unwrap();
    assert_eq!(
        a.app.work.settings().unwrap().current.as_deref(),
        Some(WORKER_A)
    );
}

#[test]
fn mgcb_c8b_two_need_choice_but_one_selects_itself() {
    let a = TestApp::with_manager().unwrap();
    setup(
        &a,
        vec![photographer(WORKER_A), photographer(WORKER_B)],
        None,
        false,
    );
    assert_eq!(a.app.work.settings().unwrap().current, None);
    a.tick(5_000).unwrap();
    assert_eq!(
        a.app.work.state(),
        TrackerState::Off(psm_core::domain::work::OffReason::NotConfigured)
    );
    a.app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(vec![photographer(WORKER_A)]),
            ..Default::default()
        })
        .unwrap();
    let result = a.app.work.photographer(None).unwrap();
    assert_eq!(result.current.as_deref(), Some(WORKER_A));
}

#[test]
fn mgcb_c8c_one_save_enables_tracking_and_persists_choice() {
    let a = TestApp::with_manager().unwrap();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    let answer = a
        .app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(vec![photographer(WORKER_A)]),
            pause_reason: Some(Some(reason())),
            enabled: Some(true),
            ..Default::default()
        })
        .unwrap();
    assert!(answer.enabled);
    assert_eq!(answer.current.as_deref(), Some(WORKER_A));
    assert_eq!(
        (&slot(&a)["enabled"], &slot(&a)["current"]),
        (&json!(true), &json!(WORKER_A))
    );
}

#[test]
fn mgcb_c8d_removing_other_photographer_selects_the_only_one() {
    let a = TestApp::with_manager().unwrap();
    setup(
        &a,
        vec![photographer(WORKER_A), photographer(WORKER_B)],
        Some(WORKER_B),
        true,
    );
    let view = a
        .app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(vec![photographer(WORKER_A)]),
            ..Default::default()
        })
        .unwrap();
    assert!(view.enabled);
    assert_eq!(view.current.as_deref(), Some(WORKER_A));
    assert_eq!(
        (&slot(&a)["enabled"], &slot(&a)["current"]),
        (&json!(true), &json!(WORKER_A))
    );
}

#[test]
fn mgcb_c8e_tracker_sends_to_the_only_photographer() {
    let a = TestApp::with_manager().unwrap();
    setup(&a, vec![photographer(WORKER_A)], None, true);
    let (s7, _) = session(&a, "PSMT-01", None);
    a.tick(5_000).unwrap();
    let from = activity_calls(&a).len();
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    let calls = activity_calls(&a);
    let put = calls[from..].iter().find(|c| c.method == "PUT").unwrap();
    assert!(put.path.ends_with("/workers/wrk-a/activity"));
    assert_eq!(
        put.body.as_ref().unwrap()["activity"]["kind"],
        json!("photography_task")
    );
}
