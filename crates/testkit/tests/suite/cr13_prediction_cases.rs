//! CR13·U2 — the case file both sides are checked against (`master_plan_corrections.md` §5 PL3;
//! book 10J LV-D23 (1) "the phone works out the result with the same rules as the Mac"): row
//! CR13·C4. Each case is built through the real services on its own `TestApp`, `before` is the
//! phone's `GET /session`, the action goes through the phone server's route (`TestPhone`) and
//! `after` is the answer's `session` or `{refused: <code>}`. The list must equal the committed
//! `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json`; with `PSM_WRITE_CASES=1` the
//! file is written instead (the suite is its only writer). Tokens that hold file times (`preview`,
//! `example_version`, CR14's quick picture `v`) are written as `"<token>"` when not null.
//!
//! Fixture U1 (as `lv8_phone_sort.rs`): T3 (A final 1 shoot 2, B final 2 shoot 1, C final 3
//! shoot 3); templated session S active; P in A, Q in C; Condition K1, K2, K3; extras E1, E2, E3;
//! the current shot is B. Untemplated (as `lv8_phone_sort.rs`): Main U1, U2, U3; Condition V1. The
//! composed photo (as `lv10_phone_composition.rs`): a 2560 × 1707 adjusted preview, the default
//! 1:1 composition at revision 0.
use psm_core::{
    domain::{
        camera::{CaptureId, ExposureInitiator, ExposureObserved},
        photo::{Classification as C, Photo},
    },
    ports::{camera::CaptureSink, clock::Clock},
    services::{
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, phone::TestPhone};
use serde_json::{Value, json};

fn send(method: &str, url: &str, bearer: &str, body: Option<Value>) -> (u16, Value) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let client = reqwest::Client::new();
        let mut request = match method {
            "POST" => client.post(url),
            _ => client.get(url),
        }
        .bearer_auth(bearer);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.bytes().await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    })
}

// ---- fixtures (copied from lv8_phone_sort.rs, lv9_phone_incoming.rs, lv10_phone_composition.rs) ----

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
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

/// The ids fixture U1 made.
struct U1 {
    /// A, B, C
    containers: [i64; 3],
    p: i64,
    k: [i64; 3],
    e: [i64; 3],
}

/// Fixture U1 built on `a` (T3, session S active and filled).
fn build_u1(a: &TestApp) -> (i64, U1) {
    let t = templates(a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(a).container_add(t.id, None).unwrap());
    let [ca, cb, cc] = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates(a)
        .shooting_order_set(t.id, &[cb, ca, cc])
        .unwrap();
    let s = activate(a, "LV8-S", "Chair");
    set(a, s, Current::Shot(ca));
    let p = arrive(a, s, 100);
    set(a, s, Current::Shot(cc));
    arrive(a, s, 101);
    let mut k = [0; 3];
    for (i, slot) in k.iter_mut().enumerate() {
        set(a, s, Current::Free);
        *slot = arrive(a, s, 110 + i as u32);
    }
    let mut e = [0; 3];
    for (i, slot) in e.iter_mut().enumerate() {
        set(a, s, Current::Free);
        *slot = arrive(a, s, 120 + i as u32);
        template_placement::move_to(
            &HandAction {
                store: a.store(),
                clock: a.clock.as_ref(),
                events: a.events.as_ref(),
                history: a.app.history.as_ref(),
                shots: a.app.camera_runtime.current_shots(),
            },
            *slot,
            MoveTarget::ExtraEnd,
        )
        .unwrap();
    }
    (
        s,
        U1 {
            containers: [ca, cb, cc],
            p,
            k,
            e,
        },
    )
}

/// Session U on `a` (active when this returns): Main U1, U2, U3; Condition V1.
fn build_untemplated(a: &TestApp) -> i64 {
    let s = activate(a, "LV8-U", "Table");
    arrive(a, s, 200);
    arrive(a, s, 201);
    arrive(a, s, 202);
    let v1 = arrive(a, s, 203);
    a.review().classify(v1, C::Condition).unwrap();
    s
}

/// The camera reports a shutter (`lv9_phone_incoming.rs`).
fn expose(a: &TestApp, n: u32) -> i64 {
    a.ledger()
        .exposure_observed(ExposureObserved {
            capture_id: Some(CaptureId(format!("lv9-{n}"))),
            at: a.clock.now_ms(),
            initiated: ExposureInitiator::Camera,
            provisional: false,
            requested_at: None,
        })
        .unwrap()
}

/// `lv10_phone_composition.rs`'s `Fx::ready()`: (app, session S, photo P) with P's 2560 × 1707
/// adjusted preview and the default 1:1 composition at revision 0.
fn composed() -> (TestApp, i64, i64) {
    let a = TestApp::with_fake_document().unwrap();
    let s = a
        .items()
        .create_local("S1", "S1", "object", None)
        .unwrap()
        .1
        .session
        .id;
    let photo: Photo = a.add_photo(s, "a.ARW").unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.app.previews.request_initial(&photo.raw_path).unwrap();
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
    a.complete_render_with(&job, &SyntheticJpeg::rgb(2560, 1707, [200, 100, 50]))
        .unwrap();
    a.review().classify(photo.id, C::Main).unwrap();
    a.sessions().activate(s).unwrap();
    (a, s, photo.id)
}

/// `p28`'s valid framing on the 2560 × 1707 frame (a quarter turn, flip, 2.5°), as the phone sends it.
fn values_json() -> Value {
    json!({
        "kind": "normal", "shape": "1:1", "orientation": "turned", "quarter_turns": 1,
        "flip": "horizontal", "straighten": 2.5,
        "rect": {"x": 0.1, "y": 0.3, "w": 0.8, "h": 1365.6 / 2560.0},
    })
}

// ---- running a case ----

/// `preview`, `example_version` and a quick picture's `v` (CR14 QP3, the only `v` of the view)
/// hold file times: written as `"<token>"` when not null.
fn masked(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, v)| {
                    let v = if (key == "preview" || key == "example_version" || key == "v")
                        && v.is_string()
                    {
                        json!("<token>")
                    } else {
                        masked(v)
                    };
                    (key, v)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(masked).collect()),
        other => other,
    }
}

/// The route and body of a phone action (`{kind, session_id, …}`, as `predict.ts`'s
/// `PhoneAction`).
fn request_of(action: &Value) -> (String, Value) {
    let s = action["session_id"].clone();
    let photo = action["photo_id"].as_i64().unwrap_or_default();
    match action["kind"].as_str().unwrap() {
        "current" => (
            "/api/phone/v1/current".into(),
            json!({"session_id": s, "container_id": action["container_id"]}),
        ),
        "retake" => (
            "/api/phone/v1/retake".into(),
            json!({"session_id": s, "container_id": action["container_id"]}),
        ),
        "move" => (
            format!("/api/phone/v1/photos/{photo}/move"),
            json!({"session_id": s, "target": action["target"]}),
        ),
        "classify" => (
            format!("/api/phone/v1/photos/{photo}/classify"),
            json!({"session_id": s, "to": action["to"]}),
        ),
        "delete" => (
            format!("/api/phone/v1/photos/{photo}/delete"),
            json!({"session_id": s}),
        ),
        "composition" => (
            format!("/api/phone/v1/photos/{photo}/composition"),
            json!({"session_id": s, "revision": action["revision"], "values": action["values"]}),
        ),
        "composition_reset" => (
            format!("/api/phone/v1/photos/{photo}/composition/reset"),
            json!({"session_id": s, "revision": action["revision"]}),
        ),
        "compose_quick" => (
            format!(
                "/api/phone/v1/exposures/{}/composition",
                action["exposure_id"]
            ),
            json!({"session_id": s, "revision": action["revision"], "values": action["values"]}),
        ),
        "compose_quick_reset" => (
            format!(
                "/api/phone/v1/exposures/{}/composition/reset",
                action["exposure_id"]
            ),
            json!({"session_id": s, "revision": action["revision"]}),
        ),
        other => panic!("unknown action {other}"),
    }
}

/// One case: `before` from `GET /session`, the action through the route, `after` from its answer.
fn case(name: &str, a: &TestApp, action: Value) -> Value {
    let phone = TestPhone::start(a);
    let token = phone.pair(a);
    let (status, view) = send("GET", &phone.url("/api/phone/v1/session"), &token, None);
    assert_eq!(status, 200, "{name}: GET /session");
    let before = view["session"].clone();
    assert!(before.is_object(), "{name}: no active session");
    let (path, body) = request_of(&action);
    let (status, answer) = send("POST", &phone.url(&path), &token, Some(body));
    let after = if status == 200 {
        let session = answer["session"].clone();
        assert!(session.is_object(), "{name}: the answer has no session");
        session
    } else {
        let code = answer["error"]["code"].as_str().unwrap_or("internal");
        json!({"refused": code})
    };
    json!({"name": name, "before": masked(before), "action": action, "after": masked(after)})
}

/// A U1 case: `prepare` runs on the fixture before `before` is read; `action` is built from it.
fn u1_case(
    name: &str,
    prepare: impl FnOnce(&TestApp, i64, &U1),
    action: impl FnOnce(i64, &U1) -> Value,
) -> Value {
    let a = TestApp::with_camera().unwrap();
    let (s, ids) = build_u1(&a);
    prepare(&a, s, &ids);
    let action = action(s, &ids);
    case(name, &a, action)
}

fn nothing(_: &TestApp, _: i64, _: &U1) {}
fn choose(s: i64, container: Option<i64>) -> Value {
    json!({"kind": "current", "session_id": s, "container_id": container})
}
fn onto(s: i64, photo: i64, container: i64) -> Value {
    json!({"kind": "move", "session_id": s, "photo_id": photo,
        "target": {"kind": "container", "container_id": container}})
}
fn insert(s: i64, photo: i64, kind: &str, index: i64) -> Value {
    json!({"kind": "move", "session_id": s, "photo_id": photo,
        "target": {"kind": kind, "index": index}})
}
fn classify(s: i64, photo: i64, to: &str) -> Value {
    json!({"kind": "classify", "session_id": s, "photo_id": photo, "to": to})
}
fn delete(s: i64, photo: i64) -> Value {
    json!({"kind": "delete", "session_id": s, "photo_id": photo})
}

/// CR14 C14: the direct camera, connected (the helper's `connection.ready`, as `cr12_sync.rs`).
const READY: &str = r#"{"timestamp":"2026-11-06T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;

/// CR14 C14 (QP7, CS5): a shutter case on fixture U1 with the camera connected and the current shot
/// `current`: `before` from `GET /session`, the phone's `POST /capture`, the fake helper's
/// `capture.exposed` for it, then `after` from `GET /session` once the exposure is bound.
fn capture_case(name: &str, current: impl FnOnce(&U1) -> Current) -> Value {
    capture_case_with(name, |_, _, _| {}, current, |_| None)
}

/// CR15 C14 (SF3, PL2 v9): `capture_case` with `prepare` run on the fixture first and the shot the capture names
/// (`shot`: `{container_id}`, or `None` for a body without it).
fn capture_case_with(
    name: &str,
    prepare: impl FnOnce(&TestApp, i64, &U1),
    current: impl FnOnce(&U1) -> Current,
    shot: impl FnOnce(&U1) -> Option<Value>,
) -> Value {
    let a = TestApp::with_camera_script(READY).unwrap();
    let connected = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !a
        .camera_status()
        .is_ok_and(|s| matches!(s, psm_core::domain::camera::CameraStatus::Connected { .. }))
    {
        assert!(
            std::time::Instant::now() < connected,
            "{name}: camera did not connect"
        );
        a.tick(0).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (s, ids) = build_u1(&a);
    prepare(&a, s, &ids);
    // As `choose_shot_on_its_way`: past FIFO_WINDOW_MS and LATE_REPORT_MS from the fixture's files.
    a.clock.advance(310_000);
    set(&a, s, current(&ids));
    let shot = shot(&ids);
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let (status, view) = send("GET", &phone.url("/api/phone/v1/session"), &token, None);
    assert_eq!(status, 200, "{name}: GET /session");
    let before = view["session"].clone();
    let (action, body) = match shot {
        Some(shot) => (
            json!({"kind": "capture", "session_id": s, "shot": shot}),
            json!({"session_id": s, "shot": shot}),
        ),
        None => (
            json!({"kind": "capture", "session_id": s}),
            json!({"session_id": s}),
        ),
    };
    let (status, answer) = send(
        "POST",
        &phone.url("/api/phone/v1/capture"),
        &token,
        Some(body),
    );
    assert_eq!(status, 200, "{name}: POST /capture {answer}");
    let id = answer["capture_id"]
        .as_str()
        .expect("capture_id")
        .to_owned();
    let exposures = a.ledger().exposures(None).unwrap().len();
    a.inject(
        "capture.exposed",
        json!({"capture_id": id, "success": true, "transport": "wifi", "association": "pending"}),
    )
    .unwrap();
    let bound = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while a.ledger().exposures(None).unwrap().len() == exposures {
        assert!(
            std::time::Instant::now() < bound,
            "{name}: the exposure was not bound"
        );
        a.tick(0).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (status, view) = send("GET", &phone.url("/api/phone/v1/session"), &token, None);
    assert_eq!(status, 200, "{name}: GET /session after");
    json!({"name": name, "before": masked(before), "action": action, "after": masked(view["session"].clone())})
}

/// CR16 `FRAMING`: a 1:1 framing on the 1024 × 680 live frame.
fn quick_framing_json() -> Value {
    json!({
        "kind": "normal", "shape": "1:1", "orientation": "named", "quarter_turns": 0,
        "flip": "none", "straighten": 0.0,
        "rect": {"x": 0.3, "y": 0.1, "w": 0.4 * 680.0 / 1024.0, "h": 0.4},
    })
}

/// CR16 C11(a) (QF4, QF7): fixture U1, past the files' windows, B current, one 1024 × 680 live frame, a shutter bound
/// to B (its quick picture kept). With `saved`, `FRAMING` is saved on the exposure first (revision 1) and the action
/// is the reset; else the action saves `FRAMING`.
fn quick_case(name: &str, saved: bool) -> Value {
    let a = TestApp::with_camera().unwrap();
    let (s, ids) = build_u1(&a);
    // As `capture_case`: past FIFO_WINDOW_MS and LATE_REPORT_MS from the fixture's files.
    a.clock.advance(310_000);
    set(&a, s, Current::Shot(ids.containers[1]));
    a.live_hub()
        .source_started(psm_core::domain::camera::Link::Wireless, 1);
    a.live_hub().publish(psm_core::domain::live::CameraFrame {
        source: 1,
        frame_no: 1,
        width: 1024,
        height: 680,
        jpeg: SyntheticJpeg::rgb(1024, 680, [30, 120, 200]),
        link: psm_core::domain::camera::Link::Wireless,
    });
    let e = expose(&a, 300);
    if saved {
        psm_core::services::quick_framing::QuickFraming::new(&a.app.compositions)
            .save(e, 0, serde_json::from_value(quick_framing_json()).unwrap())
            .unwrap();
        case(
            name,
            &a,
            json!({"kind": "compose_quick_reset", "session_id": s, "exposure_id": e, "revision": 1}),
        )
    } else {
        case(
            name,
            &a,
            json!({"kind": "compose_quick", "session_id": s, "exposure_id": e, "revision": 0,
                "values": quick_framing_json()}),
        )
    }
}

/// The 25 cases of the plan, in its order, then CR14's two shutter cases (26, 27), then CR15's named shot (28), then
/// CR16's framing on a quick picture (29, 30; 30 starts from 29's saved framing).
fn cases() -> Vec<Value> {
    let mut v = vec![
        u1_case(
            "choose_empty_shot",
            |a, s, _| set(a, s, Current::Free),
            |s, ids| choose(s, Some(ids.containers[1])),
        ),
        u1_case("choose_filled_shot", nothing, |s, ids| {
            choose(s, Some(ids.containers[0]))
        }),
        u1_case(
            "choose_shot_on_its_way",
            |a, s, ids| {
                set(a, s, Current::Shot(ids.containers[1]));
                // More than FIFO_WINDOW_MS (300 s) after the fixture's files: a shutter within that
                // window is ordered among them (CS4a) and owns one of their slots instead of its
                // own, and one within LATE_REPORT_MS would be a file's late report (CR6 LR).
                a.clock.advance(310_000);
                expose(a, 300);
                set(a, s, Current::Free);
            },
            |s, ids| choose(s, Some(ids.containers[1])),
        ),
        u1_case(
            "choose_free",
            |a, s, ids| set(a, s, Current::Shot(ids.containers[1])),
            |s, _| choose(s, None),
        ),
    ];
    {
        let a = TestApp::with_camera().unwrap();
        let s = build_untemplated(&a);
        v.push(case("choose_untemplated", &a, choose(s, Some(1))));
    }
    v.extend([
        u1_case("choose_not_in_template", nothing, |s, _| {
            choose(s, Some(999_999))
        }),
        u1_case(
            "retake_filled_shot",
            nothing,
            |s, ids| json!({"kind": "retake", "session_id": s, "container_id": ids.containers[0]}),
        ),
        u1_case(
            "retake_empty_shot",
            nothing,
            |s, ids| json!({"kind": "retake", "session_id": s, "container_id": ids.containers[1]}),
        ),
        u1_case("swap_two_filled_shots", nothing, |s, ids| {
            onto(s, ids.p, ids.containers[2])
        }),
        u1_case(
            "shot_photo_onto_empty_current_shot",
            |a, s, ids| set(a, s, Current::Shot(ids.containers[1])),
            |s, ids| onto(s, ids.p, ids.containers[1]),
        ),
        u1_case("extra_onto_filled_shot", nothing, |s, ids| {
            onto(s, ids.e[0], ids.containers[0])
        }),
        u1_case(
            "condition_onto_empty_current_shot",
            |a, s, ids| set(a, s, Current::Shot(ids.containers[1])),
            |s, ids| onto(s, ids.k[0], ids.containers[1]),
        ),
        u1_case("extra_insert", nothing, |s, ids| {
            insert(s, ids.e[2], "extra_insert", 1)
        }),
        u1_case("condition_insert", nothing, |s, ids| {
            insert(s, ids.k[2], "condition_insert", 1)
        }),
        u1_case("insert_out_of_range", nothing, |s, ids| {
            insert(s, ids.e[0], "extra_insert", 9)
        }),
        u1_case("shot_photo_to_condition", nothing, |s, ids| {
            classify(s, ids.p, "condition")
        }),
        u1_case("condition_to_main", nothing, |s, ids| {
            classify(s, ids.k[0], "main")
        }),
        u1_case("extra_to_main_nothing", nothing, |s, ids| {
            classify(s, ids.e[0], "main")
        }),
        u1_case("extra_to_condition", nothing, |s, ids| {
            classify(s, ids.e[0], "condition")
        }),
        u1_case("delete_extra", nothing, |s, ids| delete(s, ids.e[1])),
        u1_case("delete_condition", nothing, |s, ids| delete(s, ids.k[1])),
    ]);
    {
        let (a, s, p) = composed();
        v.push(case(
            "compose",
            &a,
            json!({"kind": "composition", "session_id": s, "photo_id": p, "revision": 0,
                "values": values_json()}),
        ));
    }
    {
        let (a, s, p) = composed();
        // CR13 review note (3), applied in CR14: a framing that is not the default first, so the
        // reset changes the values (and the case proves the phone's `resetValues`).
        a.app
            .compositions
            .set(p, serde_json::from_value(values_json()).unwrap())
            .unwrap();
        let revision = a.composition(p).unwrap().revision;
        v.push(case(
            "compose_reset",
            &a,
            json!({"kind": "composition_reset", "session_id": s, "photo_id": p, "revision": revision}),
        ));
    }
    v.push(u1_case("compose_without_frame", nothing, |s, ids| {
        json!({"kind": "composition", "session_id": s, "photo_id": ids.p, "revision": 0,
            "values": values_json()})
    }));
    {
        let a = TestApp::with_camera().unwrap();
        let (_, ids) = build_u1(&a);
        let other = a
            .items()
            .create_local("CR13-OTHER", "Other", "Chair", None)
            .unwrap()
            .1
            .session
            .id;
        v.push(case(
            "other_session",
            &a,
            choose(other, Some(ids.containers[1])),
        ));
    }
    v.push(capture_case("capture_on_current_shot", |ids| {
        Current::Shot(ids.containers[1])
    }));
    v.push(capture_case("capture_in_free", |_| Current::Free));
    // CR15 C14(a) (SF3): as case 26 (current B), C emptied first (its photo retaken), the capture naming C.
    v.push(capture_case_with(
        "capture_named_shot",
        |a, s, ids| {
            template_placement::retake(
                &HandAction {
                    store: a.store(),
                    clock: a.clock.as_ref(),
                    events: a.events.as_ref(),
                    history: a.app.history.as_ref(),
                    shots: a.app.camera_runtime.current_shots(),
                },
                s,
                ids.containers[2],
            )
            .unwrap();
        },
        |ids| Current::Shot(ids.containers[1]),
        |ids| Some(json!({"container_id": ids.containers[2]})),
    ));
    v.push(quick_case("compose_quick", false));
    v.push(quick_case("compose_quick_reset", true));
    v
}

fn case_file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json")
}

// ---- CR13·C4: the case file is the Mac's ----

#[test]
fn cr13_c4a_the_case_file_is_what_the_mac_answers() {
    let recorded = Value::Array(cases());
    let names: Vec<&str> = recorded
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), 30);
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
             the phone's predict.ts pass)",
            got["name"]
        );
    }
    assert_eq!(recorded.as_array().unwrap().len(), committed.len());
}
