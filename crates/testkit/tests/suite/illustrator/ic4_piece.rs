//! IC4 (`docs/implementation/plans/IC4_piece_and_points.md`) U2 rows C5–C8 and U3 rows C9:
//! the run's cut-out from the framing and the tap (master plan illustrator §5 PC4–PC6, TP1–TP3,
//! KG.3 amended), and the list's log line (DS4). The App with `ResearchTestSeams`; the cut-out
//! is `FakeCutout::instances([stool, table])`, 100 × 100 masks built here (the owner's case
//! T1-051226: a stool lower left, the table in the framing).

use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::{
            CompositionKind, CompositionValues, EditorGeometry, Fingerprint, Flip, Frame,
            FrameSource, Orientation, Rect, Shape,
        },
        dimension_guide::{GuideLineSpec, LineSide},
        publish::DefinitionLink,
    },
    mechanisms::hash::sha256_file,
    ports::{clock::Clock, secrets::SecretStore},
    services::{
        attributes::AttributesService,
        dimension_guide::DimensionGuideService,
        template_placement::{HandAction, drop_on_container, session_view},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    domain::Stage,
    fakes::{FakeImageEdit, FakeModel},
    illustrate::{cutout::FakeCutout, mask::Mask, ports::style_prompt},
    illustrator::{api::IllustratorApi, images::mask_png, place},
};
use psm_testkit::TestApp;
use serde_json::{Value as Json, json};
use std::sync::Arc;

const TYPE: &str = "Sideboards";
const H: &str = "custom.height_dimension";
const W: &str = "custom.width_dimension";
const D: &str = "custom.depth_dimension";
/// The fixture's framing of shot 1: on the table (Normal, shape `original`).
const ON_TABLE: (f64, f64, f64, f64) = (0.30, 0.25, 0.40, 0.40);

pub(super) fn fixture(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}
fn check_answer(name: &str) -> Json {
    let all: Json = serde_json::from_slice(&fixture("responses/checks.json")).unwrap();
    let mut answer = all[name].clone();
    answer.as_object_mut().unwrap().remove("usage");
    answer
}
fn rect_mask(x0: u32, y0: u32, x1: u32, y1: u32) -> Mask {
    let mut m = Mask::new(100, 100);
    for y in y0..=y1 {
        for x in x0..=x1 {
            m.set(x, y, true);
        }
    }
    m
}
/// The stool: large, lower left (x 0..39, y 40..99).
fn stool() -> Mask {
    rect_mask(0, 40, 39, 99)
}
/// The table: smaller, near the framing's centre (x 40..60, y 35..55).
fn table() -> Mask {
    rect_mask(40, 35, 60, 55)
}
fn definition(key: &str) -> (Definition, DefinitionLink) {
    (
        Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: key.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"units": ["CENTIMETERS"], "unit_lengths_dmm": {"CENTIMETERS": 100},
                               "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        },
        DefinitionLink {
            platform_type: "dimension".into(),
            platform_meta: json!({}),
        },
    )
}

/// Sideboards with the IC2 guide's Original (Front on shot 1, Side on shot 2), one session.
pub(super) struct S {
    pub(super) a: TestApp,
    pub(super) session: i64,
    item: i64,
    pub(super) shots: [i64; 2],
    pub(super) front: i64,
    side: i64,
}

pub(super) fn sideboards(max_corrections: u32) -> S {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(1_765_000_000_000);
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-ic4-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.research = None;
    settings.illustrator = Some(json!({
    "quiet_seconds": 1, "needs_approval": true, "max_corrections": max_corrections,
    "prices": [
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
    ]}));
    psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
    a.fake_shop().state.lock().unwrap().definitions =
        vec![definition(H), definition(W), definition(D)];
    AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
        .refresh_schema(a.fake_shop())
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let t = templates.container_add(t.id, None).unwrap();
    let shots = [t.containers[0].id, t.containers[1].id];
    let g = DimensionGuideService::new(a.store());
    for key in [H, W, D] {
        g.dimension_add(TYPE, key).unwrap();
    }
    let front = g
        .view_add(TYPE, "Front", Some(shots[0]), None)
        .unwrap()
        .views[0]
        .id;
    let now = g.view_add(TYPE, "Side", Some(shots[1]), None).unwrap();
    let side = now.views[1].id;
    let id_of = |key: &str| {
        now.dimensions
            .iter()
            .find(|d| d.attribute_key == key)
            .unwrap()
            .id
    };
    let side_width = now
        .lines
        .iter()
        .find(|l| l.view_id == side && l.dimension_id == id_of(W))
        .unwrap()
        .id;
    g.line_remove(side_width).unwrap();
    g.line_set(side, id_of(D), GuideLineSpec::extent(LineSide::Bottom))
        .unwrap();
    crate::sheet::fixtures::confirm(&a, front, &[W], &[H]);
    crate::sheet::fixtures::confirm(&a, side, &[D], &[H]);
    let (item, session) = a
        .items()
        .create_local("SB-IC4", "Sideboard", TYPE, None)
        .unwrap();
    let s = S {
        a,
        session: session.session.id,
        item: item.id,
        shots,
        front,
        side,
    };
    for (key, value) in [(H, "75"), (D, "42"), (W, "120")] {
        s.a.attributes(Some("shopify"))
            .set_value(
                s.item,
                key,
                json!({"value": value, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    let fakes = s.a.research_fakes();
    fakes
        .cutout
        .set(FakeCutout::instances(vec![stool(), table()]));
    fakes
        .image
        .reply(fixture("drawings/sideboard_front.png"), None);
    // A drawing of the table differs in shape from the stool's mask (the backstop), so a run
    // that keeps the stool makes a second attempt.
    for unit in ["check:1", "check:2"] {
        fakes
            .model
            .reply(Stage::Check, unit, check_answer("sideboard_front"));
    }
    s
}

impl S {
    pub(super) fn api(&self) -> Arc<dyn IllustratorApi> {
        self.a.app.illustrator.clone().expect("the illustrator")
    }
    pub(super) fn tick(&self, ms: i64) {
        self.a.clock.advance(ms);
        self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
    }
    /// Runner turns until no `illustrate` run is queued or running (a run starts on one turn
    /// and may finish on a later one).
    pub(super) fn settle(&self) {
        for _ in 0..10 {
            self.tick(0);
            let open: i64 = self
                .db()
                .query_row(
                    "SELECT COUNT(*) FROM research_runs WHERE trigger='illustrate' \
                     AND state IN ('queued','running')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            if open == 0 {
                return;
            }
        }
        panic!("the illustrate runs did not finish");
    }
    /// A photo dropped on `container` with the fixture `photo` as its adjusted preview; with
    /// `measured` its frame is known (so it gets a framing and can be framed by hand). No tick.
    pub(super) fn place_photo(&self, container: i64, photo: &str, measured: bool) -> i64 {
        let n = session_view(self.a.store(), self.session)
            .unwrap()
            .containers
            .iter()
            .find(|c| c.id == container)
            .unwrap()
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
        let bytes = fixture(&format!("photos/{photo}.jpg"));
        std::fs::write(&path, &bytes).unwrap();
        let observed = measured.then(|| {
            let (w, h) = image::image_dimensions(&path).unwrap();
            Fingerprint {
                frame: Frame {
                    w: i64::from(w),
                    h: i64::from(h),
                },
                source: FrameSource::Preview,
                geometry: EditorGeometry::default(),
                native: None,
            }
        });
        store
            .complete_preview(
                &p.raw_path,
                generation,
                path.to_str().unwrap(),
                None,
                observed,
            )
            .unwrap();
        p.id
    }
    /// Saves the photo's framing by hand (Normal, shape `original`, no turn).
    fn frame(&self, photo: i64, (x, y, w, h): (f64, f64, f64, f64)) {
        self.a
            .app
            .compositions
            .set(
                photo,
                CompositionValues {
                    kind: CompositionKind::Normal,
                    shape: Shape::Original,
                    orientation: Orientation::Named,
                    quarter_turns: 0,
                    flip: Flip::None,
                    straighten: 0.0,
                    rect: Rect { x, y, w, h },
                },
            )
            .unwrap();
    }
    /// Shot 1's photo (the wide shot) with `framing`, Front delivered (quiet time passed).
    fn front_delivered(&self, framing: Option<(f64, f64, f64, f64)>) -> i64 {
        let photo = self.place_photo(self.shots[0], "sideboard_front", framing.is_some());
        if let Some(rect) = framing {
            self.frame(photo, rect);
        }
        self.tick(1_100);
        self.settle();
        photo
    }
    pub(super) fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.a.app.paths.db()).unwrap()
    }
    pub(super) fn illustration(&self, view: i64) -> i64 {
        self.db()
            .query_row(
                "SELECT id FROM illustrations WHERE session_id=?1 AND view_id=?2",
                [self.session, view],
                |r| r.get(0),
            )
            .unwrap()
    }
    /// The `illustrate` runs of `photo`, oldest first: (id, kind, note, state).
    pub(super) fn runs(&self, photo: i64) -> Vec<(i64, String, Option<String>, String)> {
        let conn = self.db();
        let mut stmt = conn
            .prepare(
                "SELECT id, settings_snapshot, state FROM research_runs \
                 WHERE trigger='illustrate' ORDER BY id",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .filter_map(|(id, snapshot, state)| {
            let job = serde_json::from_str::<Json>(&snapshot).unwrap()["illustrator"].clone();
            (job["photo_id"].as_i64() == Some(photo)).then(|| {
                (
                    id,
                    job["kind"].as_str().unwrap().to_owned(),
                    job["note"].as_str().map(str::to_owned),
                    state,
                )
            })
        })
        .collect()
    }
    /// The `cutout` unit's output of run `run`, and whether it was copied from an earlier run.
    pub(super) fn cutout_of(&self, run: i64) -> (Json, bool) {
        self.db()
            .query_row(
                "SELECT output, reused_from_run_id IS NOT NULL FROM research_stage_outputs \
                 WHERE run_id=?1 AND stage='style' AND unit_key='cutout'",
                [run],
                |r| {
                    Ok((
                        serde_json::from_str(&r.get::<_, String>(0)?).unwrap(),
                        r.get(1)?,
                    ))
                },
            )
            .unwrap()
    }
    /// The stored cut-out mask's bytes of run `run`.
    pub(super) fn mask_bytes(&self, run: i64) -> Vec<u8> {
        let (output, _) = self.cutout_of(run);
        let sha = output["mask"].as_str().expect("a mask");
        std::fs::read(psm_research::files::ResearchFiles::new(&self.a.app.paths.root).path(sha))
            .unwrap()
    }
    /// The step summaries of run `run` that start with "Cut out the piece".
    pub(super) fn cutout_steps(&self, run: i64) -> Vec<String> {
        let conn = self.db();
        let mut stmt = conn
            .prepare("SELECT summary FROM research_steps WHERE run_id=?1 ORDER BY seq")
            .unwrap();
        stmt.query_map([run], |r| r.get::<_, String>(0))
            .unwrap()
            .map(Result::unwrap)
            .filter(|s| s.starts_with("Cut out the piece"))
            .collect()
    }
    /// The stored taps: (photo, x, y, composition_rev).
    fn taps(&self) -> Vec<(i64, f64, f64, i64)> {
        let conn = self.db();
        let mut stmt = conn
            .prepare(
                "SELECT photo_id, x, y, composition_rev FROM illustration_taps ORDER BY photo_id",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }
    fn card_tap(&self, view: i64) -> Option<(f64, f64)> {
        self.api()
            .list(self.session)
            .unwrap()
            .cards
            .into_iter()
            .find(|c| c.view_id == view)
            .unwrap()
            .piece_tap
    }
}

fn mask(m: &Mask) -> Vec<u8> {
    mask_png(m).unwrap()
}

// ---- C5: the run's cut-out from the framing (PC4–PC6) --------------------------------------

#[test]
fn ic4_c5a_framed_wide_shot_keeps_the_table() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 1);
    let run = runs[0].0;
    let (output, _) = s.cutout_of(run);
    assert_eq!(output["by"], "framing");
    assert_eq!(output["seen"], 2);
    assert!(output["mask"].is_string());
    assert_eq!(s.mask_bytes(run), mask(&table()), "the table's mask");
    assert_eq!(
        s.cutout_steps(run),
        ["Cut out the piece: kept the object inside the framing (2 seen)"]
    );
    // The style input is the photo cropped to the table's box + 8 %: the photo's own aspect
    // (a square box of a 100 × 100 mask), not the stool's (0.448 × 0.648 of the photo).
    let requests = s.a.research_fakes().image.requests();
    let (sha, _) = &requests[0].images[0];
    let sent = psm_research::files::ResearchFiles::new(&s.a.app.paths.root).path(sha);
    let (sw, sh) = image::image_dimensions(sent).unwrap();
    let (pw, ph) = image::load_from_memory(&fixture("photos/sideboard_front.jpg"))
        .map(|i| (i.width(), i.height()))
        .unwrap();
    let sent_aspect = f64::from(sw) / f64::from(sh);
    let table_aspect = f64::from(pw) / f64::from(ph);
    assert!(
        (sent_aspect / table_aspect - 1.0).abs() <= 0.02,
        "sent {sw}x{sh}, photo {pw}x{ph}"
    );
}

#[test]
fn ic4_c5b_no_framing_keeps_the_object_nearest_the_centre() {
    let s = sideboards(5);
    let photo = s.front_delivered(None);
    assert_eq!(s.a.composition(photo).unwrap().rect, None, "no framing");
    let run = s.runs(photo)[0].0;
    let (output, _) = s.cutout_of(run);
    assert_eq!(output["by"], "photo");
    assert_eq!(output["seen"], 2);
    assert_eq!(s.mask_bytes(run), mask(&table()));
    assert_eq!(
        s.cutout_steps(run),
        ["Cut out the piece: kept the object nearest the photo's centre (2 seen)"]
    );
}

/// UCc re-derivation (CS.1): old = a framing around nothing sends the whole photo to the style
/// call and the check runs without the backstop; new = no style call, the run `failed` with
/// `NO_PIECE_REASON`, the view `failed` with it (CS.1 replaces IMG's whole-frame style input).
/// UCk re-derivation (SL.4): the second look on the framed area also finds nothing (the fake's
/// 100 × 100 masks are not the crop's size): the output gains `"framed_seen": 0` and the step
/// says so.
#[test]
fn ic4_c5c_framing_around_nothing_finds_no_piece() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some((0.80, 0.00, 0.20, 0.20)));
    let runs = s.runs(photo);
    let run = runs[0].0;
    let (output, _) = s.cutout_of(run);
    assert_eq!(
        output,
        json!({"mask": null, "by": null, "seen": 2, "framed_seen": 0,
               "error": "no object inside the framing (2 seen)"})
    );
    assert_eq!(
        s.cutout_steps(run),
        [
            "Cut out the piece: no object inside the framing (2 seen), nor on the framed area (0 seen)"
        ]
    );
    assert!(
        s.a.research_fakes().image.requests().is_empty(),
        "no style call"
    );
    assert_eq!(runs[0].3, "failed");
    let (error, state, reason): (Option<String>, String, Option<String>) = s
        .db()
        .query_row(
            "SELECT r.error, i.state, i.reason FROM research_runs r, illustrations i \
             WHERE r.id=?1 AND i.session_id=?2 AND i.view_id=?3",
            rusqlite::params![run, s.session, s.front],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(error.as_deref(), Some(place::NO_PIECE_REASON));
    assert_eq!(state, "failed");
    assert_eq!(reason.as_deref(), Some(place::NO_PIECE_REASON));
}

#[test]
fn ic4_c5d_a_new_framing_is_cut_again() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    s.frame(photo, (0.00, 0.55, 0.40, 0.40));
    s.api().redraw(s.illustration(s.front)).unwrap();
    s.settle();
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 2);
    let (output, reused) = s.cutout_of(runs[1].0);
    assert!(!reused, "cut again, not copied from the first run");
    assert_eq!(output["by"], "framing");
    assert_eq!(s.mask_bytes(runs[1].0), mask(&stool()));
}

// ---- C6: tap_piece (TP2, IS9) -----------------------------------------------------------------

#[test]
fn ic4_c6a_tap_on_the_stool_redraws_from_it() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let rev = s.a.composition(photo).unwrap().revision;
    let front = s.illustration(s.front);
    s.api().tap_piece(front, 0.10, 0.80, None).unwrap();
    assert_eq!(s.taps(), [(photo, 0.10, 0.80, rev)]);
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 2);
    assert_eq!(
        (runs[1].1.as_str(), runs[1].2.as_deref()),
        ("correct", None)
    );
    s.settle();
    let run = runs[1].0;
    assert_eq!(s.mask_bytes(run), mask(&stool()));
    assert_eq!(
        s.cutout_steps(run),
        ["Cut out the piece: kept the object you tapped (2 seen)"]
    );
    assert_eq!(s.card_tap(s.front), Some((0.10, 0.80)));
}

#[test]
fn ic4_c6b_a_note_goes_with_the_tap() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api()
        .tap_piece(front, 0.52, 0.47, Some("the subject is the table".into()))
        .unwrap();
    let runs = s.runs(photo);
    assert_eq!(runs[1].2.as_deref(), Some("the subject is the table"));
    s.settle();
    let requests = s.a.research_fakes().image.requests();
    let instruction = s.api().settings().style.instruction;
    assert_eq!(
        requests.last().unwrap().input["prompt"],
        style_prompt(&instruction, Some("the subject is the table"))
    );
    assert_eq!(s.taps().len(), 1, "the tap stored");
    assert_eq!((s.taps()[0].1, s.taps()[0].2), (0.52, 0.47));
}

#[test]
fn ic4_c6c_refusals_and_clamping() {
    // At the day's limit: refused, nothing stored.
    let s = sideboards(1);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().send_back(front, "a correction").unwrap();
    assert!(matches!(
        s.api().tap_piece(front, 0.1, 0.8, None),
        Err(Error::CorrectionLimit)
    ));
    assert!(s.taps().is_empty(), "nothing stored");
    assert_eq!(s.runs(photo).len(), 2, "no run queued by the tap");
    // A removed drawing.
    let s = sideboards(5);
    s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().remove(front).unwrap();
    assert!(matches!(
        s.api().tap_piece(front, 0.1, 0.8, None),
        Err(Error::IllustrationActionRefused)
    ));
    assert!(s.taps().is_empty());
    // Outside the photo: clamped.
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().tap_piece(front, -0.2, 1.4, None).unwrap();
    let taps = s.taps();
    assert_eq!((taps[0].0, taps[0].1, taps[0].2), (photo, 0.0, 1.0));
}

// ---- C7: the tap's lifetime (TP3) -------------------------------------------------------------

#[test]
fn ic4_c7a_a_later_redraw_keeps_the_tapped_object() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().tap_piece(front, 0.10, 0.80, None).unwrap();
    s.settle();
    s.api().redraw(front).unwrap();
    s.settle();
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 3);
    assert_eq!(runs[2].1, "draw");
    let (output, _) = s.cutout_of(runs[2].0);
    assert_eq!(output["by"], "tap");
    assert_eq!(s.mask_bytes(runs[2].0), mask(&stool()));
}

#[test]
fn ic4_c7b_a_new_framing_forgets_the_tap() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().tap_piece(front, 0.10, 0.80, None).unwrap();
    s.settle();
    let before = s.a.composition(photo).unwrap().revision;
    s.frame(photo, (0.29, 0.25, 0.40, 0.40));
    assert_eq!(s.a.composition(photo).unwrap().revision, before + 1);
    assert_eq!(s.card_tap(s.front), None, "the card shows no tap");
    s.api().redraw(front).unwrap();
    s.settle();
    let runs = s.runs(photo);
    let last = runs.last().unwrap().0;
    let (output, _) = s.cutout_of(last);
    assert_eq!(output["by"], "framing");
    assert_eq!(s.mask_bytes(last), mask(&table()));
    assert!(s.taps().is_empty(), "the stale tap was deleted");
}

#[test]
fn ic4_c7c_a_tap_belongs_to_its_photo() {
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    let front = s.illustration(s.front);
    s.api().tap_piece(front, 0.10, 0.80, None).unwrap();
    s.settle();
    let taps = s.taps();
    let side_photo = s.place_photo(s.shots[1], "sideboard_side", false);
    s.tick(1_100);
    s.settle();
    let side_runs = s.runs(side_photo);
    assert_eq!(side_runs.len(), 1, "Side drawn from shot 2");
    let (output, _) = s.cutout_of(side_runs[0].0);
    assert_ne!(output["by"], "tap");
    assert_eq!(s.taps(), taps, "shot 1's tap unchanged");
    assert_eq!(s.taps()[0].0, photo);
    assert!(s.card_tap(s.side).is_none());
}

// ---- C8: storage and deletion (TP1, KG.3) -----------------------------------------------------

fn tap_columns(conn: &rusqlite::Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(illustration_taps)")
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
fn schema(conn: &rusqlite::Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn ic4_c8a_the_taps_table_on_new_reopened_and_older_data() {
    let a = TestApp::new().unwrap();
    let path = a.app.paths.db();
    let conn = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(
        tap_columns(&conn),
        ["photo_id", "x", "y", "composition_rev", "tapped_at"]
    );
    let before = schema(&conn);
    drop(conn);
    drop(psm_infra::sqlite::store::SqliteStore::open(&a.app.paths).unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(schema(&conn), before, "a second open changes nothing");
    // A data folder written before IC4 has no taps table; opening it adds the table.
    conn.execute("DROP TABLE illustration_taps", []).unwrap();
    drop(conn);
    drop(psm_infra::sqlite::store::SqliteStore::open(&a.app.paths).unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(
        tap_columns(&conn),
        ["photo_id", "x", "y", "composition_rev", "tapped_at"]
    );
    assert_eq!(schema(&conn), before);
}

#[test]
fn ic4_c8b_taps_go_with_the_session_and_the_item() {
    // The session deleted.
    let s = sideboards(5);
    let photo = s.front_delivered(Some(ON_TABLE));
    s.api()
        .tap_piece(s.illustration(s.front), 0.10, 0.80, None)
        .unwrap();
    s.settle();
    assert_eq!(s.taps().len(), 1);
    psm_integrations::session_delete::delete(&s.a.app.handles(), s.session).unwrap();
    let left: i64 = s
        .db()
        .query_row(
            "SELECT COUNT(*) FROM illustration_taps WHERE photo_id=?1",
            [photo],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
    // The item cleared by retention.
    let a = crate::p62_retention_after_publish::shop_app();
    let it = crate::p62_retention_after_publish::published(&a, "IC4-R", 1, 0);
    let photos: Vec<i64> = {
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        let mut stmt = conn
            .prepare("SELECT id FROM photos WHERE session_id=?1")
            .unwrap();
        stmt.query_map([it.session], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert!(!photos.is_empty());
    {
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        for p in &photos {
            conn.execute(
                "INSERT INTO illustration_taps(photo_id,x,y,composition_rev,tapped_at) \
                 VALUES (?1,0.5,0.5,0,0)",
                [p],
            )
            .unwrap();
        }
    }
    a.clock.advance(4 * 86_400_000 + 60_000);
    crate::p62_retention_after_publish::clear_all(&a);
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let left: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM illustration_taps WHERE photo_id IN \
             (SELECT id FROM photos WHERE session_id=?1)",
            [it.session],
            |r| r.get(0),
        )
        .unwrap();
    let all: i64 = conn
        .query_row("SELECT COUNT(*) FROM illustration_taps", [], |r| r.get(0))
        .unwrap();
    assert_eq!((left, all), (0, 0));
}

// ---- C9: the list's log line (DS4) ----------------------------------------------------------

#[derive(Clone, Default)]
struct LogBytes(Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// Runs `f` with the log lines it writes on this thread collected.
pub(super) fn logged(f: impl FnOnce()) -> String {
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
/// The `illustrator.listed` lines of `log`: (target, session, cards, ms is an integer).
fn listed(log: &str) -> Vec<(String, i64, usize, bool)> {
    log.lines()
        .filter(|l| l.contains("illustrator.listed"))
        .map(|l| {
            let target = l.split_whitespace().nth(1).unwrap().trim_end_matches(':');
            let field = |name: &str| {
                l.split_whitespace()
                    .find_map(|w| w.strip_prefix(&format!("{name}=")))
                    .unwrap()
                    .to_owned()
            };
            (
                target.to_owned(),
                field("session").parse().unwrap(),
                field("cards").parse().unwrap(),
                field("ms").parse::<u64>().is_ok(),
            )
        })
        .collect()
}

#[test]
fn ic4_c9a_the_list_logs_its_cards_and_time() {
    let s = sideboards(5);
    let log = logged(|| {
        s.api().list(s.session).unwrap();
        s.api().list(s.session).unwrap();
    });
    let line = ("psm::illustrator".to_owned(), s.session, 2, true);
    assert_eq!(listed(&log), [line.clone(), line]);
}

#[test]
fn ic4_c9b_a_session_without_a_guide_logs_no_cards() {
    let s = sideboards(5);
    let (_, lamp) =
        s.a.items()
            .create_local("LAMP-IC4", "Lamp", "Lamps", None)
            .unwrap();
    let session = lamp.session.id;
    let log = logged(|| {
        assert!(s.api().list(session).unwrap().cards.is_empty());
    });
    assert_eq!(
        listed(&log),
        [("psm::illustrator".to_owned(), session, 0, true)]
    );
}
