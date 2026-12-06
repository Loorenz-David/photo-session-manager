//! CR21·U1 — the Mac's parity file (`plans/CR21_instant_standard.md` "The Mac's parity file";
//! `master_plan_corrections.md` §5 IA6, PL3): row CR21·C4(a). Each case is built through the real
//! services on its own `TestApp`; `before` and `after` are the session's view (`session_get`'s
//! answer through `instant::session_view`) and its template view (`template_session_view`'s,
//! through `instant::template_view`), the action runs through the seam the Tauri commands call
//! (`psm_integrations::instant`). The list must equal the committed
//! `apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json`; with
//! `PSM_WRITE_CASES=1` the file is written instead (the suite is its only writer).
//!
//! The views are written as the fields the Mac's prediction reads and owns (file paths and times
//! differ from run to run): `view` = `{session: {id}, photos: [{id, classification, position}]}`,
//! `template` = `{templated, containers: [{id, final_no, shoot_no}], photos: [{photo_id, slot}],
//! next_shot}`.
//!
//! Templated fixture: shots Front, Back, Side (Front and Back filled, Side empty); one extra, one
//! Condition photo, one unreviewed photo; the session active, Side the current shot. Untemplated:
//! Main M1, M2; Condition V1; active.
use psm_core::{
    domain::photo::Classification as C,
    ports::clock::Clock,
    services::{
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::instant;
use psm_testkit::TestApp;
use serde_json::{Value, json};

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn set(a: &TestApp, s: i64, target: Current) {
    a.app
        .camera_runtime
        .current_shots()
        .set(a.store(), a.events.as_ref(), s, target, a.clock.now_ms())
        .unwrap();
}
fn arrive(a: &TestApp, s: i64, n: u32) -> i64 {
    let path = a.arrival_photo(s, &format!("DSC{n:05}.ARW")).unwrap();
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
        .id
}
fn activate(a: &TestApp, sku: &str, kind: &str) -> i64 {
    let s = a
        .items()
        .create_local(sku, sku, kind, None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    s
}

/// The ids of the templated fixture.
struct Ids {
    front_photo: i64,
    back_photo: i64,
    extra: i64,
    condition: i64,
    unreviewed: i64,
}

fn templated() -> (TestApp, i64, Ids) {
    let a = TestApp::with_camera().unwrap();
    let t = templates(&a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(&a).container_add(t.id, None).unwrap());
    let shots = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    let s = activate(&a, "CR21-S", "Chair");
    set(&a, s, Current::Shot(shots[0]));
    let front_photo = arrive(&a, s, 100);
    set(&a, s, Current::Shot(shots[1]));
    let back_photo = arrive(&a, s, 101);
    set(&a, s, Current::Free);
    let extra = arrive(&a, s, 102);
    template_placement::move_to(
        &HandAction {
            store: a.store(),
            clock: a.clock.as_ref(),
            events: a.events.as_ref(),
            history: a.app.history.as_ref(),
            shots: a.app.camera_runtime.current_shots(),
        },
        extra,
        MoveTarget::ExtraEnd,
    )
    .unwrap();
    set(&a, s, Current::Free);
    let condition = arrive(&a, s, 103);
    let unreviewed = a.add_photo(s, "CR21-U.ARW").unwrap().id;
    set(&a, s, Current::Shot(shots[2]));
    (
        a,
        s,
        Ids {
            front_photo,
            back_photo,
            extra,
            condition,
            unreviewed,
        },
    )
}

/// The untemplated fixture: (app, session, M1).
fn untemplated() -> (TestApp, i64, i64) {
    let a = TestApp::with_camera().unwrap();
    let s = activate(&a, "CR21-U", "Table");
    let m1 = arrive(&a, s, 200);
    arrive(&a, s, 201);
    let v1 = arrive(&a, s, 202);
    a.review().classify(v1, C::Condition).unwrap();
    (a, s, m1)
}

/// The session's `{view, template}` as the case file holds them.
fn shown(a: &TestApp, s: i64) -> Value {
    let h = a.app.handles();
    let (view, _) = instant::session_view(&h, s).unwrap();
    let (template, _) = instant::template_view(&h, s).unwrap();
    json!({
        "view": {
            "session": {"id": view.session.session.id},
            "photos": view.photos.iter().map(|p| json!({
                "id": p.id, "classification": p.classification, "position": p.position,
            })).collect::<Vec<_>>(),
        },
        "template": {
            "templated": template.templated,
            "containers": template.containers.iter().map(|c| json!({
                "id": c.id, "final_no": c.final_no, "shoot_no": c.shoot_no,
            })).collect::<Vec<_>>(),
            "photos": template.photos.iter().map(|p| json!({
                "photo_id": p.photo_id, "slot": p.slot,
            })).collect::<Vec<_>>(),
            "next_shot": template.next_shot,
        },
    })
}

/// A photo's place in `shown`: `{classification, position, slot}`.
fn place(shown: &Value, photo: i64) -> Value {
    let p = shown["view"]["photos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == photo)
        .unwrap();
    let slot = shown["template"]["photos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["photo_id"] == photo)
        .map_or(Value::Null, |t| {
            if p["classification"] == "main" {
                t["slot"].clone()
            } else {
                Value::Null
            }
        });
    json!({"classification": p["classification"], "position": p["position"], "slot": slot})
}

/// Runs `action` through the seam (`classify`, `delete`, `undo`, `redo`); the case's `after` is the
/// shown result, or `{refused: code}`.
fn run(a: &TestApp, s: i64, action: &Value) -> Value {
    let h = a.app.handles();
    let photo = action["photo_id"].as_i64().unwrap_or_default();
    let result = match action["kind"].as_str().unwrap() {
        "classify" => instant::classify(
            &h,
            None,
            photo,
            if action["to"] == "main" {
                C::Main
            } else {
                C::Condition
            },
        )
        .map(|_| ()),
        "delete" => instant::delete(&h, None, photo).map(|_| ()),
        "undo" => instant::undo(&h, None, s).map(|_| ()),
        "redo" => instant::redo(&h, None, s).map(|_| ()),
        other => panic!("unknown action {other}"),
    };
    match result {
        Ok(()) => shown(a, s),
        Err(refusal) => json!({"refused": refusal.code}),
    }
}

fn case(name: &str, a: &TestApp, s: i64, action: Value) -> Value {
    let before = shown(a, s);
    let after = run(a, s, &action);
    json!({"name": name, "before": before, "action": action, "after": after})
}

fn classify(s: i64, photo: i64, to: &str) -> Value {
    json!({"kind": "classify", "session_id": s, "photo_id": photo, "to": to})
}
fn delete(s: i64, photo: i64) -> Value {
    json!({"kind": "delete", "session_id": s, "photo_id": photo})
}

/// A templated case on a fresh fixture.
fn templated_case(name: &str, action: impl FnOnce(i64, &Ids) -> Value) -> Value {
    let (a, s, ids) = templated();
    let action = action(s, &ids);
    case(name, &a, s, action)
}

/// The 12 cases of the plan, in its order.
fn cases() -> Vec<Value> {
    let mut v = vec![
        templated_case("classify_condition_from_shot", |s, ids| {
            classify(s, ids.back_photo, "condition")
        }),
        templated_case("classify_condition_from_extra", |s, ids| {
            classify(s, ids.extra, "condition")
        }),
        templated_case("classify_main_from_condition", |s, ids| {
            classify(s, ids.condition, "main")
        }),
        templated_case("classify_main_from_unreviewed", |s, ids| {
            classify(s, ids.unreviewed, "main")
        }),
        templated_case("classify_condition_from_unreviewed", |s, ids| {
            classify(s, ids.unreviewed, "condition")
        }),
    ];
    {
        let (a, s, m1) = untemplated();
        v.push(case(
            "classify_condition_untemplated",
            &a,
            s,
            classify(s, m1, "condition"),
        ));
    }
    v.extend([
        templated_case("delete_from_shot", |s, ids| delete(s, ids.front_photo)),
        templated_case("delete_from_extra", |s, ids| delete(s, ids.extra)),
        templated_case("delete_from_condition", |s, ids| delete(s, ids.condition)),
    ]);
    {
        let (a, s, m1) = untemplated();
        v.push(case("delete_untemplated", &a, s, delete(s, m1)));
    }
    {
        // IA11: undo starts from case 1's after; the action carries the photo's place before case
        // 1 (what the lane recorded at the tap); redo starts from the undo's after and carries the
        // place after case 1.
        let (a, s, ids) = templated();
        let first = case(
            "classify_condition_from_shot",
            &a,
            s,
            classify(s, ids.back_photo, "condition"),
        );
        let undo = json!({"kind": "undo", "session_id": s, "photo_id": ids.back_photo,
            "place": place(&first["before"], ids.back_photo)});
        v.push(case("undo_classify_condition_from_shot", &a, s, undo));
        let redo = json!({"kind": "redo", "session_id": s, "photo_id": ids.back_photo,
            "place": place(&first["after"], ids.back_photo)});
        v.push(case("redo_after_undo", &a, s, redo));
    }
    v
}

fn case_file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json",
    )
}

// ---- CR21·C4: the Mac's case file is what the Mac's services answer ----

#[test]
fn cr21_c4a_the_mac_case_file_is_what_the_mac_answers() {
    let recorded = Value::Array(cases());
    assert_eq!(recorded.as_array().unwrap().len(), 12);
    let path = case_file();
    if std::env::var("PSM_WRITE_CASES").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = serde_json::to_string_pretty(&recorded).unwrap() + "\n";
        std::fs::write(&path, text).unwrap();
        return;
    }
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (write it with PSM_WRITE_CASES=1)", path.display()));
    let committed: Value = serde_json::from_str(&text).unwrap();
    let committed = committed.as_array().unwrap();
    for (got, want) in recorded.as_array().unwrap().iter().zip(committed) {
        assert_eq!(
            got, want,
            "case {} differs from the committed file (rewrite it with PSM_WRITE_CASES=1, then make \
             the Mac's predictWorkspace pass)",
            got["name"]
        );
    }
    assert_eq!(recorded.as_array().unwrap().len(), committed.len());
}
