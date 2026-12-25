#![allow(dead_code, unused_imports)]
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{GuideEntity, GuideLineSpec, GuideMark, LineSide},
    },
    services::{
        dimension_guide::DimensionGuideService, template_rules::TemplateRulesService,
        templates::TemplatesService,
    },
};
use psm_infra::{imaging::ImageOpsImpl, sqlite::store::SqliteStore};
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::json;

const TYPE: &str = "Sideboards";
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let defs = [
        ("custom.height_dimension", "Height", CoreType::Dimension),
        ("custom.width_dimension", "Width", CoreType::Dimension),
        ("custom.depth_dimension", "Depth", CoreType::Dimension),
        (
            "custom.extension_dimension",
            "Extension",
            CoreType::Dimension,
        ),
        ("custom.designer", "Designer", CoreType::Text),
    ]
    .into_iter()
    .map(|(key, label, core_type)| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations: if core_type == CoreType::Dimension {
            json!({"unit_lengths_dmm":{"CENTIMETERS":100},"unit_names":{"cm":"CENTIMETERS"}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    })
    .collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &defs))
        .unwrap();
    a
}
fn guide(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}
fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn rules(a: &TestApp) -> TemplateRulesService<'_> {
    TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    )
}

mod u2 {
    use super::{TYPE, guide, rules, templates};
    use psm_core::{
        domain::{
            attribute::{AttributeGroup, CoreType, Definition, Provenance},
            dimension_guide::{
                DimensionGuide, GuideEntity, GuideLineSpec, LineDirection, LineRule, LineSide,
                SpotEnd,
            },
            property_rule::TestKind,
            publish::{DefinitionLink, FrozenIllustration, PublishPreviewItem},
            template::ShotMark,
        },
        mechanisms::hash::sha256_file,
        ports::{clock::Clock, secrets::SecretStore},
        services::{
            attributes::AttributesService,
            template_placement::{HandAction, drop_on_container, session_view},
            template_rules::ConditionInput,
        },
    };
    use psm_research::{
        domain::Stage,
        fakes::{FakeImageEdit, FakeModel},
        illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
        illustrator::{api::IllustratorApi, place},
    };
    use psm_testkit::{ConfirmAsShown, TestApp};
    use serde_json::{Value as Json, json};
    use std::sync::{Arc, Mutex};

    const H: &str = "custom.height_dimension";
    const W: &str = "custom.width_dimension";
    const D: &str = "custom.depth_dimension";
    const E: &str = "custom.extension_dimension";
    const DAMAGE: &str = "custom.damage_report";
    const DRAWINGS: &str = "custom.test_illustration_drawings";
    const SKU: &str = "SB-IC2";
    const TOP_OF_BACK: &str = "top of the back";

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
    fn check_answer(name: &str) -> Json {
        let all: Json = serde_json::from_slice(&fx("responses/checks.json")).unwrap();
        let mut answer = all[name].clone();
        answer.as_object_mut().unwrap().remove("usage");
        answer
    }
    fn definition(
        key: &str,
        core_type: CoreType,
        group: AttributeGroup,
    ) -> (Definition, DefinitionLink) {
        let (validations, platform_type) = match core_type {
            CoreType::Dimension => (
                json!({"units": ["CENTIMETERS"], "unit_lengths_dmm": {"CENTIMETERS": 100},
                       "unit_names": {"cm": "CENTIMETERS"}}),
                "dimension",
            ),
            _ => (json!({}), "list.file_reference"),
        };
        (
            Definition {
                integration: "shopify".into(),
                key: key.into(),
                label: key.into(),
                core_type,
                choices: vec![],
                validations,
                group,
                description: None,
                writable: true,
            },
            DefinitionLink {
                platform_type: platform_type.into(),
                platform_meta: json!({}),
            },
        )
    }

    #[derive(Clone, Default)]
    struct LogBytes(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for LogBytes {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    /// Runs `f` with the log lines it writes collected.
    fn logged(f: impl FnOnce()) -> String {
        let output = LogBytes::default();
        let buffer = output.0.clone();
        psm_testkit::logs::keep_log_sites_interested();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || output.clone())
            .without_time()
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, f);
        String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
    }

    /// The fixture of the plan: Sideboards, shots 1 (front) and 2 (side); set "Wide" (Width
    /// greater than 180 cm) with its added shot "Side wide"; guide Original Height, Width, Depth,
    /// Front (shot 1: Width bottom, Height right), Side (shot 2: Depth bottom, Height right); the
    /// guide's "Wide": Extension added, Side on "Side wide", Front's Width on bottom row 1 and an
    /// Extension line on Front (bottom row 0).
    pub(super) struct S {
        a: TestApp,
        session: i64,
        item: i64,
        set: i64,
        shots: [i64; 2],
        wide_shot: i64,
        /// Height, Width, Depth (Original), Extension (added by "Wide").
        dims: [i64; 4],
        front: i64,
        side: i64,
    }

    fn sets(width: &str) -> S {
        let a = TestApp::with_research().unwrap();
        a.clock.advance(1_765_000_000_000);
        a.secrets
            .set(psm_research::service::MODEL_ACCOUNT, "sk-ic2-model-key")
            .unwrap();
        let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
        settings.research = None;
        settings.illustrator = Some(
            json!({"quiet_seconds": 1, "needs_approval": true, "prices": [
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
            ]}),
        );
        psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
        a.fake_shop().set_drawings_key(DRAWINGS);
        a.fake_shop().state.lock().unwrap().definitions = vec![
            definition(H, CoreType::Dimension, AttributeGroup::Details),
            definition(W, CoreType::Dimension, AttributeGroup::Details),
            definition(D, CoreType::Dimension, AttributeGroup::Details),
            definition(E, CoreType::Dimension, AttributeGroup::Details),
            definition(DAMAGE, CoreType::MediaList, AttributeGroup::Condition),
            definition(DRAWINGS, CoreType::MediaList, AttributeGroup::Dimensions),
        ];
        AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
            .refresh_schema(a.fake_shop())
            .unwrap();
        let t = templates(&a).create(TYPE).unwrap();
        templates(&a).container_add(t.id, None).unwrap();
        let t = templates(&a).container_add(t.id, None).unwrap();
        let shots = [t.containers[0].id, t.containers[1].id];
        let set = rules(&a).rule_add(t.id).unwrap()[0].id;
        rules(&a)
            .rule_conditions_set(
                set,
                vec![ConditionInput {
                    key: W.into(),
                    test: TestKind::GreaterThan,
                    values: vec!["180".into()],
                    unit: Some("CENTIMETERS".into()),
                }],
            )
            .unwrap();
        let wide_shot = rules(&a).rule_shot_add(set, None).unwrap()[0]
            .shots
            .iter()
            .find(|s| s.mark == ShotMark::Added)
            .unwrap()
            .container
            .id;
        let g = guide(&a);
        for key in [H, W, D] {
            g.dimension_add(TYPE, key).unwrap();
        }
        let original = g.get(TYPE).unwrap();
        let id_of = |key: &str| {
            original
                .dimensions
                .iter()
                .find(|d| d.attribute_key == key)
                .unwrap()
                .id
        };
        let (h, w, d) = (id_of(H), id_of(W), id_of(D));
        let front = g
            .view_add(TYPE, "Front", Some(shots[0]), None)
            .unwrap()
            .views[0]
            .id;
        let guide_now = g.view_add(TYPE, "Side", Some(shots[1]), None).unwrap();
        let side = guide_now.views[1].id;
        let side_width = guide_now
            .lines
            .iter()
            .find(|l| l.view_id == side && l.dimension_id == w)
            .unwrap()
            .id;
        g.line_remove(side_width).unwrap();
        g.line_set(side, d, GuideLineSpec::extent(LineSide::Bottom))
            .unwrap();
        crate::sheet::fixtures::confirm(&a, front, &[W], &[H]);
        crate::sheet::fixtures::confirm(&a, side, &[D], &[H]);
        let view = g.set_dimension_add(set, E).unwrap();
        let e = view
            .guide
            .dimensions
            .iter()
            .find(|x| x.attribute_key == E)
            .unwrap()
            .id;
        g.set_view_update(set, side, "Side", Some(wide_shot))
            .unwrap();
        let mut row1 = GuideLineSpec::extent(LineSide::Bottom);
        row1.row = 1;
        g.set_line_set(set, front, w, row1).unwrap();
        g.set_line_add(set, front, e).unwrap();
        let (item, session) = a
            .items()
            .create_local(SKU, "Sideboard", TYPE, None)
            .unwrap();
        let s = S {
            a,
            session: session.session.id,
            item: item.id,
            set,
            shots,
            wide_shot,
            dims: [h, w, d, e],
            front,
            side,
        };
        for (key, value) in [(H, "75"), (D, "42"), (W, width)] {
            s.put(key, value);
        }
        s
    }

    impl S {
        fn api(&self) -> Arc<dyn IllustratorApi> {
            self.a.app.illustrator.clone().expect("the illustrator")
        }
        fn put(&self, key: &str, cm: &str) {
            self.a
                .attributes(Some("shopify"))
                .set_value(
                    self.item,
                    key,
                    json!({"value": cm, "unit": "CENTIMETERS"}),
                    Provenance::Human,
                )
                .unwrap();
        }
        /// A value change heard by the illustrator within one turn.
        fn change(&self, key: &str, cm: &str) {
            self.put(key, cm);
            self.tick(0);
        }
        fn tick(&self, ms: i64) {
            self.a.clock.advance(ms);
            self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
        }
        fn effective(&self) -> DimensionGuide {
            guide(&self.a).for_session(self.session).unwrap()
        }
        /// The styled pass for the fixture drawing `name` with a passing check (the recorded
        /// faithful answer; `sideboard_side`'s own recorded answer has a finding).
        fn styled(&self, name: &str) {
            let fakes = self.a.research_fakes();
            fakes.cutout.set(FakeCutout::new(silhouette(name)));
            fakes
                .image
                .reply(psm_research::fakes::drawing_of_crop(&drawing(name)), None);
            fakes
                .model
                .reply(Stage::Check, "check:1", check_answer("sideboard_front"));
        }
        /// A photo (a real RAW) dropped on the shot `container` of the session's template, with
        /// the fixture photo `photo` as its adjusted preview. No tick.
        fn place_photo(&self, container: i64, photo: &str) -> i64 {
            let n = session_view(self.a.store(), self.session)
                .unwrap()
                .containers
                .iter()
                .find(|c| c.id == container)
                .expect("the shot is in the session's template")
                .final_no;
            let folder = self.a.dir.path().join("Capture/raws");
            std::fs::create_dir_all(&folder).unwrap();
            let raw = folder.join(format!("IMG_{container}_{photo}.ARW"));
            std::fs::write(&raw, format!("raw {container} {photo}")).unwrap();
            let p = self
                .a
                .store()
                .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
                    session_id: self.session,
                    raw_path: raw.to_string_lossy().into_owned(),
                    raw_hash: Some(sha256_file(&raw).unwrap()),
                    captured_at: Some(self.a.clock.now_ms()),
                    source: psm_core::domain::photo::PhotoSource::Capture,
                    created_at: self.a.clock.now_ms(),
                })
                .unwrap();
            self.a
                .fake
                .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
            let hand = HandAction {
                store: self.a.store(),
                clock: self.a.clock.as_ref(),
                events: self.a.app.events.as_ref(),
                history: self.a.app.history.as_ref(),
                shots: self.a.app.camera_runtime.current_shots(),
            };
            drop_on_container(&hand, p.id, n).unwrap();
            let store = self.a.store();
            store.adjusted_event(&p.raw_path, false).unwrap();
            let generation = store.adjusted_gen(&p.raw_path).unwrap();
            let path = self
                .a
                .dir
                .path()
                .join(format!("adjusted-{}-g{generation}.jpg", p.id));
            std::fs::write(&path, fx(&format!("photos/{photo}.jpg"))).unwrap();
            store
                .complete_preview(&p.raw_path, generation, path.to_str().unwrap(), None, None)
                .unwrap();
            p.id
        }
        /// The styled `drawing` delivered for a photo on `container` (quiet time passed).
        fn deliver(&self, container: i64, photo: &str, drawing: &str) -> i64 {
            self.styled(drawing);
            let p = self.place_photo(container, photo);
            self.tick(1_100);
            p
        }
        fn db(&self) -> rusqlite::Connection {
            rusqlite::Connection::open(self.a.app.paths.db()).unwrap()
        }
        /// (state, approved, webp_sha, geometry, values_snapshot, lines_snapshot) of a view.
        fn row(&self, view: i64) -> (String, bool, Option<String>, Json, Json, String) {
            self.db()
                .query_row(
                    "SELECT state, approved, webp_sha, geometry, values_snapshot, lines_snapshot \
                     FROM illustrations WHERE session_id=?1 AND view_id=?2",
                    [self.session, view],
                    |r| {
                        Ok((
                            r.get(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            serde_json::from_str(&r.get::<_, String>(3)?).unwrap(),
                            serde_json::from_str(&r.get::<_, String>(4)?).unwrap(),
                            r.get(5)?,
                        ))
                    },
                )
                .unwrap()
        }
        fn illustration(&self, view: i64) -> i64 {
            self.db()
                .query_row(
                    "SELECT id FROM illustrations WHERE session_id=?1 AND view_id=?2",
                    [self.session, view],
                    |r| r.get(0),
                )
                .unwrap()
        }
        /// (kind, photo) of every `illustrate` run, oldest first.
        fn runs(&self) -> Vec<(String, i64)> {
            let conn = self.db();
            let mut stmt = conn
                .prepare(
                    "SELECT settings_snapshot FROM research_runs WHERE trigger='illustrate' ORDER BY id",
                )
                .unwrap();
            stmt.query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .map(|text| {
                    let value: Json = serde_json::from_str(&text.unwrap()).unwrap();
                    let job = &value["illustrator"];
                    (
                        job["kind"].as_str().unwrap().to_owned(),
                        job["photo_id"].as_i64().unwrap(),
                    )
                })
                .collect()
        }
        /// Calls per stage name made so far.
        fn calls(&self, stage: &str) -> i64 {
            self.db()
                .query_row(
                    "SELECT COUNT(*) FROM research_calls WHERE stage=?1",
                    [stage],
                    |r| r.get(0),
                )
                .unwrap()
        }
        fn line(&self, view: i64, dimension: i64) -> i64 {
            self.effective()
                .lines
                .iter()
                .find(|l| l.view_id == view && l.dimension_id == dimension)
                .unwrap()
                .id
        }
        /// The ids of the lines a geometry placed.
        fn placed(geometry: &Json) -> Vec<i64> {
            let mut ids: Vec<i64> = geometry
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, v)| v.get("a").is_some_and(|a| !a.is_null()))
                .map(|(k, _)| k.parse().unwrap())
                .collect();
            ids.sort_unstable();
            ids
        }
        fn preview(&self) -> PublishPreviewItem {
            self.a
                .app
                .publish
                .as_ref()
                .unwrap()
                .preview(&[self.session])
                .unwrap()
                .items
                .remove(0)
        }
        fn changed_events(&self) -> usize {
            self.a
                .events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, psm_core::events::AppEvent::IllustrationsChanged { session_id } if *session_id == self.session))
                .count()
        }
    }

    fn settled(width: &str) -> S {
        let s = sets(width);
        if width == "190" {
            s.put(E, "45");
        }
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        s.api().approve(s.illustration(s.front)).unwrap();
        s.tick(1_100);
        s
    }
    fn top(s: &S) {
        guide(&s.a)
            .line_set(s.front, s.dims[1], GuideLineSpec::extent(LineSide::Top))
            .unwrap();
    }
    fn turn(s: &S) -> String {
        logged(|| s.tick(1_100))
    }
    fn no_call(s: &S, before: (i64, i64, i64, usize)) {
        assert_eq!(
            (
                s.calls("style"),
                s.calls("check"),
                s.db()
                    .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
                    .unwrap(),
                s.runs().len()
            ),
            before
        );
    }
    fn counts(s: &S) -> (i64, i64, i64, usize) {
        (
            s.calls("style"),
            s.calls("check"),
            s.db()
                .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
                .unwrap(),
            s.runs().len(),
        )
    }
    fn assert_redrawn(s: &S, before_sha: Option<String>, log: &str) {
        let after = s.row(s.front);
        assert_ne!(after.2, before_sha);
        assert_eq!(after.0, "to_check");
        assert!(after.1);
        assert_eq!(
            after.5,
            place::lines_snapshot(&place::view_lines(&s.effective(), s.front))
        );
        assert!(log.contains(&format!(
            "illustrator.redrawn illustration={} reason=lines calls=0",
            s.illustration(s.front)
        )));
    }
    #[test]
    fn cr41_c1a_unpublished_drawing_gets_saved_lines() {
        let s = settled("120");
        let before = s.row(s.front).2;
        let calls = counts(&s);
        top(&s);
        s.api().guide_saved(TYPE);
        let log = turn(&s);
        assert_redrawn(&s, before, &log);
        assert!(log.contains("illustrator.guide_saved item_type=\"Sideboards\" sessions=1"));
        no_call(&s, calls);
    }
    #[test]
    fn cr41_c1b_only_saved_type_sessions_are_scanned() {
        let s = settled("120");
        s.a.items()
            .create_local("SB-IC2-2", "Second", TYPE, None)
            .unwrap();
        s.a.items()
            .create_local("BENCH-1", "Bench", "Benches", None)
            .unwrap();
        let before = s.row(s.front).2;
        top(&s);
        s.api().guide_saved(TYPE);
        let log = turn(&s);
        assert_eq!(log.matches("illustrator.guide_saved").count(), 1);
        assert!(log.contains("illustrator.guide_saved item_type=\"Sideboards\" sessions=2"));
        assert_redrawn(&s, before, &log);
    }
    #[test]
    fn cr41_c1d_set_line_reaches_its_sessions() {
        let s = settled("190");
        let before = s.row(s.front).2;
        let calls = counts(&s);
        // DS8 re-derivation (08D §32 point 8): the set's line starts above the piece; it moves below.
        guide(&s.a)
            .set_line_set(
                s.set,
                s.front,
                s.dims[3],
                GuideLineSpec::extent(LineSide::Bottom),
            )
            .unwrap();
        s.api().guide_saved(TYPE);
        let log = turn(&s);
        assert_redrawn(&s, before, &log);
        no_call(&s, calls);
    }
    #[test]
    fn cr41_c1e_saves_between_turns_coalesce() {
        let s = settled("120");
        top(&s);
        s.api().guide_saved(TYPE);
        guide(&s.a)
            .line_set(s.front, s.dims[1], GuideLineSpec::extent(LineSide::Bottom))
            .unwrap();
        s.api().guide_saved(TYPE);
        top(&s);
        s.api().guide_saved(TYPE);
        let log = turn(&s);
        assert_eq!(log.matches("illustrator.guide_saved").count(), 1);
        assert_eq!(
            log.matches(&format!(
                "illustrator.redrawn illustration={} reason=lines",
                s.illustration(s.front)
            ))
            .count(),
            1
        );
        assert_eq!(
            s.row(s.front).5,
            place::lines_snapshot(&place::view_lines(&s.effective(), s.front))
        );
    }
    #[test]
    fn cr41_c1f_no_save_notification_no_scan() {
        let s = settled("120");
        let before = s.row(s.front).2;
        top(&s);
        let quiet_log = turn(&s);
        assert_eq!(s.row(s.front).2, before);
        assert!(!quiet_log.contains("illustrator.guide_saved"));
        s.api().guide_saved(TYPE);
        let log = turn(&s);
        assert_redrawn(&s, before, &log);
    }
    type PublishedOutcome = ((String, bool, Option<String>, String), (i64, usize, i64));
    fn published_world(restart: bool) -> PublishedOutcome {
        let mut s = settled("120");
        s.a.app
            .publish
            .as_ref()
            .unwrap()
            .confirm_as_shown(&[s.session], "Publish images")
            .unwrap();
        for _ in 0..12 {
            s.a.tick(1_100).unwrap();
            s.a.complete_all_renders().unwrap();
        }
        assert!(
            s.db()
                .query_row(
                    "SELECT published_at IS NOT NULL FROM sessions WHERE id=?1",
                    [s.session],
                    |r| r.get::<_, bool>(0)
                )
                .unwrap()
        );
        top(&s);
        if restart {
            s.a.kill_and_restart().unwrap();
        } else {
            s.api().guide_saved(TYPE);
        }
        turn(&s);
        let row = s.row(s.front);
        let changes = s
            .db()
            .query_row(
                "SELECT COUNT(*) FROM session_changes WHERE session_id=?1",
                [s.session],
                |r| r.get(0),
            )
            .unwrap();
        (
            (row.0, row.1, row.2, row.5),
            (
                s.db()
                    .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
                    .unwrap(),
                s.runs().len(),
                changes,
            ),
        )
    }
    #[test]
    fn cr41_c1c_published_session_matches_startup_scan() {
        assert_eq!(published_world(false), published_world(true));
    }
}
