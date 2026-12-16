//! UCi·C5 (book 08A §7B; master_plan_uc_review §4.4, WR, TR): the window reads whether a
//! suggestion waits for review from `AttributeValueDto.waits_for_review`, and each field's record
//! from `research_trust_records`.

use crate::{
    commands::{
        self,
        attributes::{AttributeValueDto, trusted},
    },
    state::AppState,
};
use psm_core::domain::attribute::{
    AiConfidence, AiPrior, AiStatus, AttributeGroup, CoreType, Definition, Provenance, Value,
};
use serde_json::{Value as Json, json};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
use tauri::{
    ipc::{CallbackFn, InvokeBody, InvokeResponseBody},
    webview::InvokeRequest,
};

fn def(key: &str) -> Definition {
    Definition {
        integration: "shop".into(),
        key: key.into(),
        label: key.into(),
        core_type: CoreType::Text,
        choices: vec![],
        validations: json!({}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

fn suggestion(key: &str, value: &str, confidence: AiConfidence, prior: Option<&str>) -> Value {
    Value {
        item_id: 1,
        key: key.into(),
        value: Json::String(value.into()).to_string(),
        valid: true,
        provenance: Provenance::Ai,
        ai_confidence: Some(confidence),
        ai_status: Some(AiStatus::Suggested),
        ai_reason: None,
        ai_sources: None,
        ai_prior: prior.map(|p| AiPrior {
            value: Json::String(p.into()).to_string(),
            valid: true,
            provenance: Provenance::Default,
            review: None,
        }),
        ai_evidence: None,
        updated_at: 0,
    }
}

/// An app whose settings trust the research field `country` (`fill_keys` holds it); the
/// folder is kept alive with the state built from it.
fn trusting_country() -> (tempfile::TempDir, AppState) {
    let a = psm_testkit::TestApp::new().unwrap();
    let paths = a.app.paths.clone();
    let mut file = psm_infra::settings_file::Settings::open(&paths).unwrap();
    file.research = Some(json!({"fill_keys": ["country"], "trusted_keys": ["country"]}));
    psm_infra::settings_file::Settings::set(&paths, &file).unwrap();
    let psm_testkit::TestApp { dir, app, .. } = a;
    (dir, AppState::new(app))
}

#[test]
fn uci_c5a_a_trusted_low_suggestion_does_not_wait_in_the_window() {
    let (_keep, state) = trusting_country();
    let trust = trusted(&state.handles().unwrap());
    let row = suggestion("country", "Denmark", AiConfidence::Low, None);
    let dto = AttributeValueDto::of(row, Some(&def("country")), &trust);
    assert!(!dto.waits_for_review);
}

#[test]
fn uci_c5b_a_trusted_conflict_waits_in_the_window() {
    let (_keep, state) = trusting_country();
    let trust = trusted(&state.handles().unwrap());
    let row = suggestion("country", "Denmark", AiConfidence::High, Some("Sweden"));
    let dto = AttributeValueDto::of(row, Some(&def("country")), &trust);
    assert!(dto.waits_for_review);
}

#[test]
fn uci_c5c_without_its_definition_a_suggestion_always_waits() {
    let (_keep, state) = trusting_country();
    // The app trusts `country`, yet a value read without its definition is never hidden.
    assert!(
        trusted(&state.handles().unwrap())
            .research
            .contains("country")
    );
    let dto = AttributeValueDto::from(suggestion("country", "Denmark", AiConfidence::Low, None));
    assert!(dto.waits_for_review);
}

fn call(w: &tauri::WebviewWindow<tauri::test::MockRuntime>, cmd: &str, args: Json) -> Json {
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
    .unwrap()
}

#[test]
fn uci_c5d_the_record_command_answers_a_of_n() {
    let a = psm_testkit::TestApp::new().unwrap();
    let db = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    // C4(a)'s rows: `country` over three items.
    let actions = [
        "accepted",
        "accepted",
        "accepted",
        "accepted",
        "accepted",
        "accepted",
        "edited",
        "edited",
        "cleared",
        "kept_previous",
        "trusted",
        "trusted",
        "trusted",
    ];
    for (i, action) in actions.iter().enumerate() {
        db.execute(
            "INSERT INTO research_feedback (item_id, key, suggested_value, confidence, \
             final_value, action, at) VALUES (?1, 'country', '\"Denmark\"', 'low', NULL, ?2, ?3)",
            rusqlite::params![(i % 3) as i64 + 1, action, i as i64 + 1],
        )
        .unwrap();
    }
    let psm_testkit::TestApp { dir: _dir, app, .. } = a;
    let tauri_app = mock_builder()
        .manage(AppState::new(app))
        .invoke_handler(tauri::generate_handler![
            commands::research::research_trust_records
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
        .build()
        .unwrap();
    assert_eq!(
        call(&w, "research_trust_records", json!({"keys": ["country"]})),
        json!([{"key": "country", "accepted_unchanged": 6, "checked": 10}])
    );
}
