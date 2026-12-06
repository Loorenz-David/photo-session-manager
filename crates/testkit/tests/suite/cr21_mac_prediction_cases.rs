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
//! CR22·U1 (row CR22·C2(a)) appends six cases (18 in all): reorder 2, move 1, template drop 1,
//! composition 2. The composition cases add each photo's `composition` (`{kind, shape, orientation,
//! quarter_turns, flip, straighten, rect, frame, revision, state}`) on a session of framed photos.
//!
//! Templated fixture: shots Front, Back, Side (Front and Back filled, Side empty); one extra, one
//! Condition photo, one unreviewed photo; the session active, Side the current shot. Untemplated:
//! Main M1, M2; Condition V1; active.
use psm_core::{
    domain::{
        composition::{CompositionKind, CompositionValues, Flip, Orientation, Rect, Shape},
        photo::Classification as C,
    },
    ports::clock::Clock,
    services::{
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::instant;
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg};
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

/// The untemplated fixture with every id: (app, session, [M1, M2], V1).
fn untemplated_ids() -> (TestApp, i64, [i64; 2], i64) {
    let (a, s, m1) = untemplated();
    let photos = a.store().photos_in_session(s).unwrap();
    let id = |c: C, not: i64| {
        photos
            .iter()
            .find(|p| p.classification == c && p.id != not)
            .unwrap()
            .id
    };
    let m2 = id(C::Main, m1);
    let v1 = id(C::Condition, 0);
    (a, s, [m1, m2], v1)
}

/// A session of two framed Main photos (a rendered preview of 2560×1707 each): (app, session,
/// [P1, P2]).
fn framed() -> (TestApp, i64, [i64; 2]) {
    let a = TestApp::with_fake_document().unwrap();
    let s = activate(&a, "CR22-F", "Table");
    let photo = |name: &str| {
        let p = a.add_photo(s, name).unwrap();
        a.store().upsert_raw_state(&p.raw_path, None).unwrap();
        a.fake
            .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
        a.app.previews.request_initial(&p.raw_path).unwrap();
        let job = a
            .fake
            .state
            .lock()
            .unwrap()
            .issued
            .last()
            .unwrap()
            .0
            .clone();
        a.complete_render_with(&job, &SyntheticJpeg::rgb(2560, 1707, [80, 80, 80]))
            .unwrap();
        a.review().classify(p.id, C::Main).unwrap();
        p.id
    };
    let ids = [photo("CR22-P1.ARW"), photo("CR22-P2.ARW")];
    (a, s, ids)
}
/// A split framing on the 2560×1707 frame.
fn split_values() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Split,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.2,
            y: 0.25,
            w: 0.6,
            h: 0.6 * 2560.0 / (2.0 * 1707.0),
        },
    }
}
/// A square framing in the middle of the 2560×1707 frame.
fn square_values() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.25,
            y: (1.0 - 1280.0 / 1707.0) / 2.0,
            w: 0.5,
            h: 1280.0 / 1707.0,
        },
    }
}
/// Values as the Mac's DTO spells them (`CompositionValuesDto`; serde's names are its strings).
fn values_json(v: &CompositionValues) -> Value {
    serde_json::to_value(v).unwrap()
}
fn values_of(v: &Value) -> CompositionValues {
    serde_json::from_value(v.clone()).unwrap()
}

/// The session's `{view, template}` with each photo's composition (the composition cases).
fn shown_framed(a: &TestApp, s: i64) -> Value {
    let mut out = shown(a, s);
    for photo in out["view"]["photos"].as_array_mut().unwrap() {
        let c = a
            .store()
            .composition(photo["id"].as_i64().unwrap())
            .unwrap();
        let mut composition = c.values().map_or(Value::Null, |v| values_json(&v));
        if let Value::Object(map) = &mut composition {
            map.insert(
                "frame".into(),
                c.frame()
                    .map_or(Value::Null, |f| json!({"w": f.w, "h": f.h})),
            );
            map.insert("revision".into(), json!(c.revision));
            map.insert("state".into(), json!(c.state.as_str()));
        }
        photo["composition"] = composition;
    }
    out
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
        // CR22·U1.
        "reorder" => {
            instant::reorder(&h, None, photo, action["position"].as_i64().unwrap()).map(|_| ())
        }
        "move" => instant::move_photos(
            &h,
            None,
            &action["photo_ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| id.as_i64().unwrap())
                .collect::<Vec<_>>(),
            action["target_session_id"].as_i64().unwrap(),
        )
        .map(|_| ()),
        "template_drop" => {
            instant::template_drop(&h, None, photo, action["container_no"].as_i64().unwrap())
                .map(|_| ())
        }
        "composition" => {
            instant::composition_set(&h, None, photo, values_of(&action["values"]), None)
                .map(|_| ())
        }
        "composition_reset" => instant::composition_reset(&h, None, photo).map(|_| ()),
        other => panic!("unknown action {other}"),
    };
    let framed = action["kind"]
        .as_str()
        .is_some_and(|k| k.starts_with("composition"));
    match result {
        Ok(()) if framed => shown_framed(a, s),
        Ok(()) => shown(a, s),
        Err(refusal) => json!({"refused": refusal.code}),
    }
}

fn case(name: &str, a: &TestApp, s: i64, action: Value) -> Value {
    let framed = action["kind"]
        .as_str()
        .is_some_and(|k| k.starts_with("composition"));
    let before = if framed {
        shown_framed(a, s)
    } else {
        shown(a, s)
    };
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
    // ---- CR22·U1: six more (18 in all) ----
    {
        // Untemplated Main: M2 first.
        let (a, s, [_, m2], _) = untemplated_ids();
        v.push(case(
            "reorder_main",
            &a,
            s,
            json!({"kind": "reorder", "session_id": s, "photo_id": m2, "position": 1}),
        ));
    }
    {
        // Condition V1, then M2 classified Condition: M2 first.
        let (a, s, [_, m2], _) = untemplated_ids();
        a.review().classify(m2, C::Condition).unwrap();
        v.push(case(
            "reorder_condition",
            &a,
            s,
            json!({"kind": "reorder", "session_id": s, "photo_id": m2, "position": 1}),
        ));
    }
    {
        // Back's photo to an unpublished session.
        let (a, s, ids) = templated();
        let b = a
            .items()
            .create_local("CR22-B", "CR22-B", "Chair", None)
            .unwrap()
            .1
            .session
            .id;
        v.push(case(
            "move_to_session",
            &a,
            s,
            json!({"kind": "move", "session_id": s, "photo_ids": [ids.back_photo],
                "target_session_id": b}),
        ));
    }
    {
        // The extra onto Back (filled): the two swap.
        let (a, s, ids) = templated();
        let back = shown(&a, s)["template"]["photos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["photo_id"] == ids.back_photo)
            .unwrap()["slot"]
            .as_i64()
            .unwrap();
        v.push(case(
            "template_drop_swap",
            &a,
            s,
            json!({"kind": "template_drop", "session_id": s, "photo_id": ids.extra,
                "container_no": back}),
        ));
    }
    {
        // P1 framed split, then Normal.
        let (a, s, [p1, _]) = framed();
        a.app.compositions.set(p1, split_values()).unwrap();
        v.push(case(
            "composition_split_to_normal",
            &a,
            s,
            json!({"kind": "composition", "session_id": s, "photo_id": p1,
                "values": values_json(&square_values())}),
        ));
    }
    {
        // P2 framed by hand, then Reset (the default shape of the Mac's settings).
        let (a, s, [_, p2]) = framed();
        a.app.compositions.set(p2, square_values()).unwrap();
        let default_shape = a.app.compositions.default_shape.as_str();
        v.push(case(
            "composition_reset",
            &a,
            s,
            json!({"kind": "composition_reset", "session_id": s, "photo_id": p2,
                "default_shape": default_shape}),
        ));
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
    assert_eq!(recorded.as_array().unwrap().len(), 18);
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
    // Read back as the committed file is (serde_json's float parsing is not exact: the framing
    // cases' rects compare as written, CR22).
    let recorded: Value = serde_json::from_str(&serde_json::to_string(&recorded).unwrap()).unwrap();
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
