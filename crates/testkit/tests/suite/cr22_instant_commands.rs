//! CR22·U1 — the remaining commands of the photographer's flow on the standard
//! (`plans/CR22_instant_everywhere.md` rows CR22·C1, C3; `master_plan_corrections.md` §5 IA3, IA4,
//! IA5 (a), IA9; book 11 "Instant actions, one standard" decision 3), through the seam the Tauri
//! commands call (`psm_integrations::instant`).
use std::sync::{Arc, Mutex};

use psm_core::{
    domain::{
        attribute::{AiConfidence, AiStatus},
        composition::{CompositionKind, CompositionValues, Flip, Orientation, Rect, Shape},
        photo::Classification as C,
        template::{FramePosition, Presets},
    },
    services::templates::TemplatesService,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::{
    AppHandles,
    instant::{self, EditorTarget},
};
use psm_testkit::{
    TestApp,
    fixtures::{
        definitions::{INTEGRATION, shop_definitions},
        synthetic_jpeg::SyntheticJpeg,
    },
    isolation::in_own_process,
};
use serde_json::json;

// ---- fixtures ----

fn h(a: &TestApp) -> AppHandles {
    a.app.handles()
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Table", None)
        .unwrap()
        .1
        .session
        .id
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
fn steps(a: &TestApp, s: i64) -> usize {
    a.app
        .history
        .store()
        .lock()
        .unwrap()
        .get(&s)
        .map_or(0, |l| l.undo.len())
}
fn in_session(a: &TestApp, s: i64) -> Vec<i64> {
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect()
}

/// Session A (active) with two Main photos and two Condition photos (V1, V2 in that order), and
/// an empty session B.
struct Two {
    a: TestApp,
    s: i64,
    b: i64,
    main: [i64; 2],
    condition: [i64; 2],
}
fn two() -> Two {
    let a = TestApp::with_camera().unwrap();
    let s = session(&a, "CR22-A");
    let b = session(&a, "CR22-B");
    a.sessions().activate(s).unwrap();
    let main = [arrive(&a, s, 300), arrive(&a, s, 301)];
    let condition = [arrive(&a, s, 302), arrive(&a, s, 303)];
    for v in condition {
        a.review().classify(v, C::Condition).unwrap();
    }
    Two {
        a,
        s,
        b,
        main,
        condition,
    }
}

/// A photo with its full frame (a rendered preview of 2560×1707), so it can be framed.
fn framed_photo(a: &TestApp, s: i64, name: &str) -> i64 {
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
    p.id
}
/// A square framing in the middle of the 2560×1707 frame.
fn square() -> CompositionValues {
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

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
/// Template Chair with one shot (Front); (app, template id, Front's container id).
fn template() -> (TestApp, i64, i64) {
    let a = TestApp::with_camera().unwrap();
    let t = templates(&a).create("Chair").unwrap();
    let t = templates(&a).container_add(t.id, None).unwrap();
    let front = t.containers[0].id;
    (a, t.id, front)
}
fn presets(split: bool) -> Presets {
    Presets {
        split,
        shape: None,
        zoom: 0,
        frame_position: FramePosition::default(),
        look: None,
        cleanup: None,
    }
}
/// C1(e)'s command, as `template_container_presets_set` runs it.
fn presets_set(
    a: &TestApp,
    front: i64,
    split: bool,
    request_id: &str,
) -> Result<instant::Answered<psm_core::domain::template::Template>, instant::Refusal> {
    instant::editor(
        &h(a),
        "template_container_presets_set",
        EditorTarget::Container(front),
        Some(request_id.into()),
        || templates(a).container_presets_set(front, presets(split)),
    )
}

const K: &str = "custom.color_furniture";
/// An item with a suggested value for `K`; (app, item, its session).
fn suggested() -> (TestApp, i64, i64) {
    let a = TestApp::with_fake_document().unwrap();
    a.attributes(Some(INTEGRATION))
        .import_definitions(INTEGRATION, shop_definitions())
        .unwrap();
    let (item, session) = a
        .items()
        .create_local("CR22-F", "Oak", "Sideboard", None)
        .unwrap();
    a.attributes(Some(INTEGRATION))
        .ai_suggest(item.id, K, json!("Oak"), AiConfidence::High, None, vec![])
        .unwrap();
    (a, item.id, session.session.id)
}
/// C1(f)'s command, as `attribute_ai_accept` runs it.
fn accept(
    a: &TestApp,
    item: i64,
    request_id: &str,
) -> Result<instant::Answered<psm_core::domain::attribute::Value>, instant::Refusal> {
    instant::decision(
        &h(a),
        "attribute_ai_accept",
        item,
        Some(request_id.into()),
        || a.attributes(Some(INTEGRATION)).accept(item, K),
    )
}

// ---- the log (IA9) ----

struct Log(Arc<Mutex<Vec<u8>>>);
#[derive(Clone)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Log {
    fn capture() -> Self {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let target = buf.clone();
        tracing_subscriber::fmt()
            .with_writer(move || LogWriter(target.clone()))
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .try_init()
            .unwrap();
        Self(buf)
    }
    fn done(&self) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        text.lines()
            .filter_map(|l| l.find("action.done ").map(|i| l[i..].to_owned()))
            .collect()
    }
}
/// `line` is `<prefix><integer><suffix>`.
fn matches_ms(line: &str, prefix: &str, suffix: &str) -> bool {
    line.strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .is_some_and(|ms| !ms.is_empty() && ms.bytes().all(|b| b.is_ascii_digit()))
}

// ---- CR22·C1: each action once, its revision (IA3, IA4) ----

#[test]
fn cr22_c1a_a_repeated_reorder_acts_once() {
    let f = two();
    let [v1, v2] = f.condition;
    let before = steps(&f.a, f.s);
    let first = instant::reorder(&h(&f.a), Some("m2-1".into()), v2, 1).unwrap();
    let second = instant::reorder(&h(&f.a), Some("m2-1".into()), v2, 1).unwrap();
    assert_eq!(f.a.store().photo(v2).unwrap().position, Some(1));
    assert_eq!(f.a.store().photo(v1).unwrap().position, Some(2));
    assert_eq!(steps(&f.a, f.s), before + 1, "one history step");
    assert!(!first.repeat);
    assert!(second.repeat);
    assert_eq!(
        serde_json::to_value(&second.value).unwrap(),
        serde_json::to_value(&first.value).unwrap()
    );
    assert!(second.rev.unwrap() >= first.rev.unwrap());
}

#[test]
fn cr22_c1b_a_repeated_move_moves_once_and_answers_the_source_revision() {
    let f = two();
    let ids = [f.main[0], f.condition[0]];
    let first = instant::move_photos(&h(&f.a), Some("m2-2".into()), &ids, f.b).unwrap();
    let (source, target) = (h(&f.a).revisions().of(f.s), h(&f.a).revisions().of(f.b));
    let second = instant::move_photos(&h(&f.a), Some("m2-2".into()), &ids, f.b).unwrap();
    let mut in_b = in_session(&f.a, f.b);
    in_b.sort_unstable();
    assert_eq!(in_b, ids.to_vec(), "B holds each photo once");
    assert!(second.repeat);
    assert_ne!(source, target);
    assert_eq!(first.rev, Some(source), "the source session's revision");
}

#[test]
fn cr22_c1c_a_repeated_framing_saves_once() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "CR22-C");
    let p = framed_photo(&a, s, "CR22-C.ARW");
    let r = a.store().composition(p).unwrap().revision;
    let first = instant::composition_set(&h(&a), Some("m2-3".into()), p, square(), None).unwrap();
    let second = instant::composition_set(&h(&a), Some("m2-3".into()), p, square(), None).unwrap();
    assert_eq!(a.store().composition(p).unwrap().revision, r + 1);
    assert_eq!(first.value.revision, r + 1);
    assert!(second.repeat);
    assert_eq!(second.value, first.value);
}

#[test]
fn cr22_c1d_a_repeated_copy_copies_once() {
    let f = two();
    instant::copy_photos(&h(&f.a), Some("m2-4".into()), &[f.main[0]], f.b).unwrap();
    let second = instant::copy_photos(&h(&f.a), Some("m2-4".into()), &[f.main[0]], f.b).unwrap();
    assert!(second.repeat);
    assert_eq!(in_session(&f.a, f.b).len(), 1, "one copy in B");
}

#[test]
fn cr22_c1e_a_repeated_editor_save_is_stored_once() {
    let (a, t, front) = template();
    let first = presets_set(&a, front, true, "m2-5").unwrap();
    // Changed by another hand between the two: a repeat must not store split again.
    templates(&a)
        .container_presets_set(front, presets(false))
        .unwrap();
    let second = presets_set(&a, front, true, "m2-5").unwrap();
    assert!(second.repeat);
    assert_eq!(
        second.value, first.value,
        "both answers carry the same template"
    );
    assert!(first.value.containers[0].presets.split);
    let stored = a.store().template_get_by_id(t).unwrap();
    assert!(!stored.containers[0].presets.split, "stored once");
}

#[test]
fn cr22_c1f_a_repeated_ai_decision_decides_once() {
    let (a, item, s) = suggested();
    let before = steps(&a, s);
    let first = accept(&a, item, "m2-6").unwrap();
    let second = accept(&a, item, "m2-6").unwrap();
    assert_eq!(first.value.ai_status, Some(AiStatus::Accepted));
    assert_eq!(steps(&a, s), before + 1, "one decision, one history step");
    assert!(second.repeat);
    assert_eq!(second.value, first.value);
}

// ---- CR22·C3: the log (IA9) ----

#[test]
fn cr22_c3a_an_editor_save_logs_its_template() {
    in_own_process(
        module_path!(),
        "cr22_c3a_an_editor_save_logs_its_template",
        || {
            let log = Log::capture();
            let (a, t, front) = template();
            presets_set(&a, front, true, "m2-5").unwrap();
            let lines = log.done();
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(
                matches_ms(
                    &lines[0],
                    &format!(
                        "action.done kind=template_container_presets_set subject=template:{t} \
                         request=m2-5 ms="
                    ),
                    " outcome=ok"
                ),
                "{lines:?}"
            );
        },
    );
}

#[test]
fn cr22_c3b_an_ai_decision_logs_its_form() {
    in_own_process(
        module_path!(),
        "cr22_c3b_an_ai_decision_logs_its_form",
        || {
            let log = Log::capture();
            let (a, item, _) = suggested();
            accept(&a, item, "m2-6").unwrap();
            let lines = log.done();
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(
                matches_ms(
                    &lines[0],
                    &format!(
                        "action.done kind=attribute_ai_accept subject=form:{item} request=m2-6 ms="
                    ),
                    " outcome=ok"
                ),
                "{lines:?}"
            );
        },
    );
}
