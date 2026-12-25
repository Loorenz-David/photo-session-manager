//! CR28·U3 (`master_plan_corrections.md` §5 KV): the views of every unpublished session are kept
//! ready from start-up, kept current by the change messages, and answer the Mac's session and
//! template views, the drawings, and the phone's Sessions screen and session open without the
//! store. Fixture: U1 and U2 open (U2 templated, with a guide and one delivered drawing), P
//! published, the Unassigned.
use std::{
    io::Write,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::Shape,
        photo::Classification,
    },
    events::AppEvent,
    ports::{camera::CaptureSink, clock::Clock, events::EventSink, secrets::SecretStore},
    services::{
        current_shot::Current,
        dimension_guide::DimensionGuideService,
        phone_view::phone_view_build,
        requests::RequestOrigin,
        sessions::SessionsService,
        template_placement::{self, HandAction, drop_on_container},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::{
    AppHandles, instant, kept,
    session_actions::{self, StartFrom},
    session_delete, views,
};
use psm_research::{
    domain::Stage,
    fakes::{FakeImageEdit, FakeModel},
    illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
};
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};
use serde_json::{Value, json};

// ---------------------------------------------------------------- logs

#[derive(Clone)]
struct Writer(Arc<Mutex<Vec<u8>>>);
impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn text(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8(bytes.lock().unwrap().clone()).unwrap()
}
fn lines(text: &str, needle: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains(needle))
        .map(str::to_owned)
        .collect()
}
/// A process-wide log (lines written on other threads: the kept thread, the phone's routes).
fn global_log() -> Arc<Mutex<Vec<u8>>> {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .unwrap();
    bytes
}
/// The lines `f` writes on this thread.
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    (value, text(&bytes))
}
fn number(line: &str, name: &str) -> u64 {
    line.split_whitespace()
        .find_map(|part| part.strip_prefix(name).and_then(|v| v.parse().ok()))
        .unwrap_or_else(|| panic!("no {name} in {line}"))
}
/// The one `view.read kind=<kind> id=<id>` line of `log`.
fn read_line(log: &str, kind: &str, id: i64) -> String {
    let found = lines(log, &format!("view.read kind={kind} id={id} "));
    assert_eq!(found.len(), 1, "{log}");
    found[0].clone()
}
fn assert_kept(log: &str, kind: &str, id: i64) {
    let line = read_line(log, kind, id);
    assert!(line.contains(" from=kept "), "{line}");
    assert_eq!(number(&line, "locks="), 0, "{line}");
}
fn assert_store(log: &str, kind: &str, id: i64) {
    let line = read_line(log, kind, id);
    assert!(line.contains(" from=store "), "{line}");
}

// ---------------------------------------------------------------- fixture

const TYPE: &str = "Dining chairs";
const W: &str = "custom.width";
const H: &str = "custom.height";

fn fx(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}
fn drawing(name: &str) -> Vec<u8> {
    fx(&format!("drawings/{name}.png"))
}
fn silhouette(name: &str) -> Mask {
    clear_white(&image::load_from_memory(&drawing(name)).unwrap().to_rgb8()).silhouette
}
fn check_answer(name: &str) -> Value {
    let all: Value = serde_json::from_slice(&fx("responses/checks.json")).unwrap();
    let mut answer = all[name].clone();
    answer.as_object_mut().unwrap().remove("usage");
    answer
}
fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn hand(a: &TestApp) -> HandAction<'_> {
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.app.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}
fn plain(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Chair", None)
        .unwrap()
        .1
        .session
        .id
}

struct Fx {
    a: TestApp,
    u1: i64,
    u2: i64,
    p: i64,
    /// U1's photo.
    u1_photo: i64,
}
impl Fx {
    fn h(&self) -> AppHandles {
        self.a.app.handles()
    }
    fn of(&self, s: i64) -> u64 {
        self.h().revisions().of(s)
    }
    /// `kept::start`, then idle.
    fn started(self) -> Self {
        let h = self.h();
        kept::start(&h);
        self.idle();
        self
    }
    fn idle(&self) {
        assert!(kept::wait_idle(&self.h(), Duration::from_secs(5)));
    }
}

/// The fixture (the ID2 illustrator fixture for U2: a Dining chairs item with a two-shot template
/// and a guide, Front on shot 1 drawn and delivered).
fn full() -> Fx {
    let a = TestApp::with_research_fakes_only().unwrap();
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-cr28-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.illustrator = Some(json!({"quiet_seconds": 1, "prices": [
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
    ]}));
    psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
    let definitions: Vec<Definition> = [(W, "Width"), (H, "Height")]
        .into_iter()
        .map(|(key, label)| Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm": {"CENTIMETERS": 100},
                                "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    let t = templates(&a).create(TYPE).unwrap();
    templates(&a).container_add(t.id, None).unwrap();
    let containers: Vec<i64> = templates(&a)
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect();
    let guides = DimensionGuideService::new(a.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    guides
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap();
    let guide = guides
        .view_add(TYPE, "Side", Some(containers[1]), None)
        .unwrap();
    for view in &guide.views {
        crate::sheet::fixtures::confirm(&a, view.id, &[W], &[H]);
    }
    let u1 = plain(&a, "CR28-U1");
    let u1_photo = a.add_photo(u1, "CR28_U1_1.ARW").unwrap().id;
    let (item, session) = a
        .items()
        .create_local("CR28-U2", "Dining chair", TYPE, None)
        .unwrap();
    let u2 = session.session.id;
    for (key, value) in [(W, "45"), (H, "80")] {
        a.attributes(Some("shopify"))
            .set_value(
                item.id,
                key,
                json!({"value": value, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    // One drawing: Front's photo on shot 1, the styled pass delivered.
    let fakes = a.research_fakes();
    fakes
        .cutout
        .set(FakeCutout::new(silhouette("sideboard_front")));
    fakes.image.reply(
        psm_research::fakes::drawing_of_crop(&drawing("sideboard_front")),
        None,
    );
    fakes
        .model
        .reply(Stage::Check, "check:1", check_answer("sideboard_front"));
    let photo = a.add_photo(u2, "IMG_1_front.ARW").unwrap();
    drop_on_container(&hand(&a), photo.id, 1).unwrap();
    let store = a.store();
    store.adjusted_event(&photo.raw_path, false).unwrap();
    let generation = store.adjusted_gen(&photo.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
    std::fs::write(&path, fx("photos/sideboard_front.jpg")).unwrap();
    store
        .complete_preview(
            &photo.raw_path,
            generation,
            path.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
    a.clock.advance(1_100);
    a.app.research_tick(a.clock.now_ms()).unwrap();
    let p = plain(&a, "CR28-P");
    a.mark_published(p).unwrap();
    let f = Fx {
        a,
        u1,
        u2,
        p,
        u1_photo,
    };
    let cards = f.h().illustrator.unwrap().list(u2).unwrap().cards;
    assert!(
        cards.iter().any(|c| c.illustration_id.is_some()),
        "the fixture has one drawing"
    );
    f
}

/// The phone's fixture: the camera independent of Capture One (an open returns before Capture One
/// follows, OW2), U1 plain with a photo, U2 templated (two shots) with a photo, S = U1 active.
fn phone() -> Fx {
    let a = TestApp::with_camera().unwrap();
    let t = templates(&a).create("Chair").unwrap();
    templates(&a).container_add(t.id, None).unwrap();
    templates(&a).container_add(t.id, None).unwrap();
    let u1 = plain(&a, "CR28-U1");
    let u1_photo = a.add_photo(u1, "CR28_U1_1.ARW").unwrap().id;
    let u2 = plain(&a, "CR28-U2");
    a.add_photo(u2, "CR28_U2_1.ARW").unwrap();
    a.sessions().activate(u1).unwrap();
    let p = plain(&a, "CR28-P");
    a.mark_published(p).unwrap();
    Fx {
        a,
        u1,
        u2,
        p,
        u1_photo,
    }
}

/// Runs `f` while another thread holds the store's connection for 1.5 s.
fn held<T>(a: &TestApp, f: impl FnOnce() -> T) -> T {
    let store = a.app.store.clone();
    let (ready, wait) = mpsc::channel();
    let holder = thread::spawn(move || {
        store
            .research_transaction(|_| {
                ready.send(()).unwrap();
                thread::sleep(Duration::from_millis(1_500));
                Ok(())
            })
            .unwrap();
    });
    wait.recv().unwrap();
    let value = f();
    holder.join().unwrap();
    value
}

fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}
fn get(phone: &TestPhone, token: &str, path: &str) -> (u16, Value) {
    block(async {
        let r = reqwest::Client::new()
            .get(phone.url(path))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        (r.status().as_u16(), r.json().await.unwrap())
    })
}
fn post(phone: &TestPhone, token: &str, path: &str) -> (u16, Value) {
    block(async {
        let r = reqwest::Client::new()
            .post(phone.url(path))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        (r.status().as_u16(), r.json().await.unwrap())
    })
}
/// The `view=` of the `phone.request` lines of `route`.
fn phone_views(log: &str, route: &str) -> Vec<String> {
    lines(log, &format!("route={route} "))
        .into_iter()
        .filter(|l| l.contains("phone.request"))
        .map(|l| l.rsplit_once(" view=").unwrap().1.to_owned())
        .collect()
}

// ---------------------------------------------------------------- CR28·C8: start-up

#[test]
fn cr28_c8a_startup_keeps_every_unpublished_session() {
    in_own_process(
        module_path!(),
        "cr28_c8a_startup_keeps_every_unpublished_session",
        || {
            let log = global_log();
            let f = full().started();
            let ready = lines(&text(&log), "kept.ready");
            assert_eq!(ready.len(), 1, "{ready:?}");
            assert!(
                ready[0].contains("kept.ready sessions=3 ms="),
                "{}",
                ready[0]
            );
            let h = f.h();
            let (_, u1) = logged(|| instant::session_view(&h, f.u1).unwrap());
            assert_kept(&u1, "session", f.u1);
            let (_, p) = logged(|| instant::session_view(&h, f.p).unwrap());
            assert_store(&p, "session", f.p);
        },
    );
}

#[test]
fn cr28_c8b_kept_parts_equal_the_store() {
    let f = full().started();
    let h = f.h();
    let rev = f.of(f.u2);
    let session = h.kept.session(f.u2, rev).expect("U2's session view kept");
    assert_eq!(
        session,
        SessionsService::new(h.store.as_ref(), h.clock.as_ref())
            .with_commerce(h.commerce.as_deref())
            .view(f.u2)
            .unwrap()
    );
    let template = h.kept.template(f.u2, rev).expect("U2's template view kept");
    assert_eq!(
        template,
        template_placement::session_view_with_current(
            h.store.as_ref(),
            h.camera_runtime.current_shots().as_ref(),
            h.clock.now_ms(),
            f.u2,
        )
        .unwrap()
    );
    let drawings = h.kept.drawings(f.u2, rev).expect("U2's drawings kept");
    assert_eq!(
        drawings,
        h.illustrator.as_ref().unwrap().list(f.u2).unwrap()
    );
    let phone = h.kept.phone(f.u2, rev).expect("U2's phone view kept");
    let built = phone_view_build(
        h.store.as_ref(),
        h.camera_runtime.current_shots().as_ref(),
        Shape::parse(&h.settings.default_shape).unwrap_or(Shape::Square),
        Some(f.u2),
        h.clock.now_ms(),
    )
    .unwrap();
    assert_eq!(phone, serde_json::to_value(&built.view.session).unwrap());
}

#[test]
fn cr28_c8c_the_shipped_start_fills_the_kept_set() {
    in_own_process(
        module_path!(),
        "cr28_c8c_the_shipped_start_fills_the_kept_set",
        || {
            let log = global_log();
            let mut f = full();
            f.a.restart_with_startup().unwrap();
            let end = Instant::now() + Duration::from_secs(10);
            while lines(&text(&log), "kept.ready").is_empty() {
                assert!(Instant::now() < end, "no kept.ready line");
                thread::sleep(Duration::from_millis(20));
            }
            let ready = lines(&text(&log), "kept.ready");
            assert_eq!(ready.len(), 1, "{ready:?}");
            assert!(ready[0].contains("kept.ready sessions=3 "), "{}", ready[0]);
        },
    );
}

// ---------------------------------------------------------------- CR28·C9: served without the store

#[test]
fn cr28_c9a_session_view_served_while_the_store_is_held() {
    let f = full().started();
    let h = f.h();
    let (elapsed, rev) = held(&f.a, || {
        let started = Instant::now();
        let (view, rev) = instant::session_view(&h, f.u1).unwrap();
        assert_eq!(view.session.session.id, f.u1);
        (started.elapsed(), rev)
    });
    assert!(elapsed < Duration::from_millis(300), "{elapsed:?}");
    assert_eq!(rev, f.of(f.u1));
}

#[test]
fn cr28_c9b_template_and_drawings_served_while_the_store_is_held() {
    let f = full().started();
    let h = f.h();
    let ((template, drawings), log) = logged(|| {
        held(&f.a, || {
            let started = Instant::now();
            instant::template_view(&h, f.u2).unwrap();
            let template = started.elapsed();
            let started = Instant::now();
            views::drawings(&h, f.u2).unwrap();
            (template, started.elapsed())
        })
    });
    assert!(template < Duration::from_millis(300), "{template:?}");
    assert!(drawings < Duration::from_millis(300), "{drawings:?}");
    assert_kept(&log, "template", f.u2);
    assert_kept(&log, "drawings", f.u2);
}

#[test]
fn cr28_c9c_a_shutter_on_its_way_is_never_served() {
    let f = full().started();
    let h = f.h();
    f.a.sessions().activate(f.u2).unwrap();
    f.idle();
    f.a.ledger()
        .exposure_observed(psm_core::domain::camera::ExposureObserved {
            capture_id: Some(psm_core::domain::camera::CaptureId("cr28-c9c".into())),
            at: f.a.clock.now_ms(),
            initiated: psm_core::domain::camera::ExposureInitiator::Camera,
            provisional: false,
            requested_at: None,
        })
        .unwrap();
    f.idle();
    let ((view, _), log) = logged(|| instant::template_view(&h, f.u2).unwrap());
    assert_store(&log, "template", f.u2);
    assert_eq!(view.incoming.len(), 1, "{:?}", view.incoming);
}

// ---------------------------------------------------------------- CR28·C10: kept current

#[test]
fn cr28_c10a_a_change_elsewhere_is_kept() {
    let f = full().started();
    let h = f.h();
    instant::classify(&h, None, f.u1_photo, Classification::Condition).unwrap();
    f.idle();
    let ((view, rev), log) = logged(|| instant::session_view(&h, f.u1).unwrap());
    assert_kept(&log, "session", f.u1);
    assert_eq!(rev, f.of(f.u1));
    let photo = view.photos.iter().find(|p| p.id == f.u1_photo).unwrap();
    assert_eq!(photo.classification, Classification::Condition);
}

#[test]
fn cr28_c10b_opening_keeps_the_views() {
    let f = full().started();
    let h = f.h();
    session_actions::open(&h, RequestOrigin::Mac, None, f.u1).unwrap();
    let ((session, template), log) = logged(|| {
        (
            instant::session_view(&h, f.u1).unwrap(),
            instant::template_view(&h, f.u1).unwrap(),
        )
    });
    assert_kept(&log, "session", f.u1);
    assert_kept(&log, "template", f.u1);
    assert_eq!(session.1, f.of(f.u1));
    assert_eq!(template.1, f.of(f.u1));
}

#[test]
fn cr28_c10d_an_approved_drawing_is_kept() {
    let f = full().started();
    let h = f.h();
    let illustrator = h.illustrator.clone().unwrap();
    let id = illustrator.list(f.u2).unwrap().cards[0]
        .illustration_id
        .unwrap();
    illustrator.approve(id).unwrap();
    f.idle();
    let (view, log) = logged(|| views::drawings(&h, f.u2).unwrap());
    assert_kept(&log, "drawings", f.u2);
    let card = view
        .cards
        .iter()
        .find(|c| c.illustration_id == Some(id))
        .unwrap();
    assert!(card.approved);
}

#[test]
fn cr28_c10e_published_deleted_and_started_sessions() {
    let f = full().started();
    let h = f.h();
    f.a.mark_published(f.u2).unwrap();
    h.events.emit(AppEvent::SessionChanged { session_id: f.u2 });
    let started = session_actions::start(
        &h,
        RequestOrigin::Mac,
        None,
        None,
        StartFrom::New {
            sku: "CR28-N".into(),
            title: String::new(),
            item_type: String::new(),
        },
        true,
    )
    .unwrap();
    let n = started.session_id;
    session_delete::delete(&h, f.u1).unwrap();
    f.idle();
    let (_, u2) = logged(|| instant::session_view(&h, f.u2).unwrap());
    assert_store(&u2, "session", f.u2);
    assert_eq!(
        instant::session_view(&h, f.u1).unwrap_err().code(),
        "not_found"
    );
    let (_, nl) = logged(|| instant::session_view(&h, n).unwrap());
    assert_kept(&nl, "session", n);
}

/// CR28·C10(f) (review r1 B1-1): an item's type and its set fields send no change message.
const SHOP: &str = "shopify";
const EXT: &str = "custom.extensions";

/// C10(f)'s fixture: the "Tables" template (one shot) with the set "Extensions is 2"; item I of
/// type Chair (no template) and its session S; the handles with the shop's definitions active.
/// Answers (app, handles, I, S, the Tables template, the set).
fn item_writes() -> (TestApp, AppHandles, i64, i64, i64, i64) {
    use psm_core::{
        domain::property_rule::TestKind,
        services::template_rules::{ConditionInput, TemplateRulesService},
    };
    let a = TestApp::new().unwrap();
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![Definition {
                integration: SHOP.into(),
                key: EXT.into(),
                label: "Extensions".into(),
                core_type: CoreType::Integer,
                choices: vec![],
                validations: json!({}),
                group: AttributeGroup::Details,
                description: None,
                writable: true,
            }],
        )
        .unwrap();
    let t = templates(&a).create("Tables").unwrap().id;
    templates(&a).container_add(t, None).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some(SHOP),
    );
    let set = rules.rule_add(t).unwrap().last().unwrap().id;
    rules
        .rule_conditions_set(
            set,
            vec![ConditionInput {
                key: EXT.into(),
                test: TestKind::Is,
                values: vec!["2".into()],
                unit: None,
            }],
        )
        .unwrap();
    let (item, session) = a
        .items()
        .create_local("CR28-I", "Oak table", "Chair", None)
        .unwrap();
    let mut h = a.app.handles();
    h.settings.integration = Some(json!({"kind": SHOP}));
    (a, h, item.id, session.session.id, t, set)
}

/// `session_get`'s and `template_session_view`'s answers for `s` equal a build from the store now.
fn answers_equal_the_store(h: &AppHandles, s: i64) -> psm_core::domain::template::TemplateView {
    let (session, _) = instant::session_view(h, s).unwrap();
    assert_eq!(
        session,
        SessionsService::new(h.store.as_ref(), h.clock.as_ref())
            .with_commerce(h.commerce.as_deref())
            .view(s)
            .unwrap()
    );
    let (template, _) = instant::template_view(h, s).unwrap();
    assert_eq!(
        template,
        template_placement::session_view_with_current(
            h.store.as_ref(),
            h.camera_runtime.current_shots().as_ref(),
            h.clock.now_ms(),
            s,
        )
        .unwrap()
    );
    template
}

#[test]
fn cr28_c10f_item_type_and_set_field_writes_keep_the_views_current() {
    let (_a, h, item, s, t, set) = item_writes();
    kept::start(&h);
    assert!(kept::wait_idle(&h, Duration::from_secs(5)));
    // What the kept set holds before the writes: S untemplated.
    let before = h.kept.template(s, h.revisions().of(s)).expect("S kept");
    assert_eq!(before.template_id, None);

    session_actions::set_type(&h, item, "Tables").unwrap();
    assert!(kept::wait_idle(&h, Duration::from_secs(5)));
    let template = answers_equal_the_store(&h, s);
    assert_eq!((template.template_id, template.rule_id), (Some(t), None));
    let (session, _) = instant::session_view(&h, s).unwrap();
    assert_eq!(session.item.unwrap().item_type, "Tables");

    // A set field written as the Mac's properties step writes it: the set in use changes.
    let written =
        session_actions::set_field(&h, RequestOrigin::Mac, None, s, EXT, Some(json!(2))).unwrap();
    assert_eq!(written.set_in_use.as_deref(), Some("Extensions is 2"));
    assert!(kept::wait_idle(&h, Duration::from_secs(5)));
    let template = answers_equal_the_store(&h, s);
    assert_eq!(
        (template.template_id, template.rule_id),
        (Some(t), Some(set))
    );
}

// ---------------------------------------------------------------- CR28·C11: the phone

#[test]
fn cr28_c11a_phone_sessions_screen_from_the_kept_set() {
    in_own_process(
        module_path!(),
        "cr28_c11a_phone_sessions_screen_from_the_kept_set",
        || {
            let log = global_log();
            let f = phone().started();
            let phone = TestPhone::start(&f.a);
            let token = phone.pair(&f.a);
            // The row's "< 300 ms while the store is held" is not asserted: every phone route
            // checks its pairing in the store (`verify` → `phone_pairing_seen`) before its body,
            // so the answer waits for the hold whatever the page's source (reported in the
            // CR28 implement handoff as a plan defect). What the kept set decides is asserted:
            // the page right after the hold is the kept one, equal to a read from the store.
            let (status, page) = held(&f.a, || get(&phone, &token, "/api/phone/v1/sessions"));
            assert_eq!(status, 200, "{page}");
            assert_eq!(
                page,
                serde_json::to_value(session_actions::open_sessions(&f.h(), 1).unwrap()).unwrap()
            );
            let shown = lines(&text(&log), "screen.shown screen=phone_sessions id=-");
            assert_eq!(shown.len(), 1, "{shown:?}");
            assert!(shown[0].ends_with("from=kept"), "{}", shown[0]);
        },
    );
}

#[test]
fn cr28_c11b_phone_open_answers_the_kept_view() {
    in_own_process(
        module_path!(),
        "cr28_c11b_phone_open_answers_the_kept_view",
        || {
            let log = global_log();
            let f = phone().started();
            let phone = TestPhone::start(&f.a);
            let token = phone.pair(&f.a);
            f.a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            let started = Instant::now();
            let (status, answer) = post(
                &phone,
                &token,
                &format!("/api/phone/v1/sessions/{}/open", f.u2),
            );
            let elapsed = started.elapsed();
            assert_eq!(status, 200, "{answer}");
            assert!(elapsed < Duration::from_millis(1_000), "{elapsed:?}");
            let kept = f.h().kept.phone(f.u2, f.of(f.u2)).expect("U2's phone view");
            assert_eq!(answer["session"], kept);
            let log = text(&log);
            assert_eq!(
                phone_views(&log, "/api/phone/v1/sessions/{id}/open"),
                vec!["kept"]
            );
            let shown = lines(
                &log,
                &format!("screen.shown screen=phone_session id={}", f.u2),
            );
            assert_eq!(shown.len(), 1, "{shown:?}");
            assert!(shown[0].ends_with("from=kept"), "{}", shown[0]);
        },
    );
}

#[test]
fn cr28_c11c_a_time_bound_phone_view_is_built() {
    in_own_process(
        module_path!(),
        "cr28_c11c_a_time_bound_phone_view_is_built",
        || {
            let log = global_log();
            let f = phone();
            let t = templates(&f.a).get("Chair").unwrap().unwrap();
            let u2 = f.u2;
            f.a.sessions().activate(u2).unwrap();
            let f = f.started();
            f.a.app
                .camera_runtime
                .current_shots()
                .set(
                    f.a.store(),
                    f.a.app.events.as_ref(),
                    u2,
                    Current::Shot(t.containers[1].id),
                    f.a.clock.now_ms(),
                )
                .unwrap();
            f.a.ledger()
                .exposure_observed(psm_core::domain::camera::ExposureObserved {
                    capture_id: Some(psm_core::domain::camera::CaptureId("cr28-c11c".into())),
                    at: f.a.clock.now_ms(),
                    initiated: psm_core::domain::camera::ExposureInitiator::Camera,
                    provisional: false,
                    requested_at: None,
                })
                .unwrap();
            f.idle();
            let phone = TestPhone::start(&f.a);
            let token = phone.pair(&f.a);
            let (status, answer) = get(&phone, &token, "/api/phone/v1/session");
            assert_eq!(status, 200, "{answer}");
            assert_eq!(
                phone_views(&text(&log), "/api/phone/v1/session"),
                vec!["built"]
            );
        },
    );
}

#[test]
fn cr28_c11d_the_active_session_after_a_change_is_kept() {
    in_own_process(
        module_path!(),
        "cr28_c11d_the_active_session_after_a_change_is_kept",
        || {
            let log = global_log();
            let f = phone();
            f.a.sessions().activate(f.u2).unwrap();
            let f = f.started();
            let h = f.h();
            let photo = f.a.store().photos_in_session(f.u2).unwrap()[0].id;
            instant::classify(&h, None, photo, Classification::Condition).unwrap();
            f.idle();
            let phone = TestPhone::start(&f.a);
            let token = phone.pair(&f.a);
            let (status, answer) = get(&phone, &token, "/api/phone/v1/session");
            assert_eq!(status, 200, "{answer}");
            assert_eq!(
                phone_views(&text(&log), "/api/phone/v1/session"),
                vec!["kept"]
            );
            assert_eq!(answer["rev"], json!(f.of(f.u2)));
            let condition = answer["session"]["condition"].as_array().unwrap();
            assert!(
                condition.iter().any(|c| c["photo_id"] == json!(photo)),
                "{answer}"
            );
        },
    );
}
