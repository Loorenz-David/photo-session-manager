//! ID2·U3: the illustrator's runs (master plan illustrator §5 DI5.1–DI5.5, DI3, DI4, CL, IMG)
//! through the research runner: trigger, start order, the units, fallbacks, spots and resume.

use std::sync::{Arc, Mutex};

use image::ImageEncoder;
use psm_core::ports::secrets::SecretStore;
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance, Value},
        dimension_guide::{DrawnAt, GuideLineSpec},
        illustration::{
            CheckOutcome, DrawingSource, Illustration, IllustrationDrawing, IllustrationState,
        },
        photo::Classification,
    },
    events::AppEvent,
    services::{
        dimension_guide::DimensionGuideService,
        template_placement::{HandAction, drop_on_container},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    domain::{RunState, RunTrigger, Stage},
    fakes::{self, FakeImageEdit, FakeModel},
    illustrate::{
        clear::{SILHOUETTE_BORDER_SHARE, clear_white, crop_to_silhouette},
        cutout::FakeCutout,
        mask::Mask,
        ports::{STYLE_INSTRUCTION, spots_input_text, style_prompt},
    },
    illustrator::place,
    store::{self as rstore, RunRow},
};
use serde_json::{Value as Json, json};

use crate::harness::{Harness, kill};

pub(crate) const TYPE: &str = "Dining chairs";
pub(crate) const W: &str = "ill.width";
pub(crate) const H: &str = "ill.height";
pub(crate) const SEAT: &str = "ill.seat_height";
pub(crate) const SEAT_SPOT: &str = "top of the seat at its front edge";
pub(crate) const STYLE_USAGE: [(&str, i64); 2] = [("input_token", 1688), ("output_token", 2058)];

pub(crate) fn fx(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}
pub(crate) fn drawing(name: &str) -> Vec<u8> {
    fx(&format!("drawings/{name}.png"))
}
pub(crate) fn silhouette(name: &str) -> Mask {
    clear_white(&image::load_from_memory(&drawing(name)).unwrap().to_rgb8()).silhouette
}
pub(crate) fn png(rgb: &image::RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(
            rgb,
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    out
}
/// The same drawing with other bytes: another attempt. UCc: the changed pixel is the one at the
/// centre of the piece's box, a shade off and no whiter, so the bytes still differ after the
/// style crop and the silhouette crop (CS.3) and the silhouette stays the same.
pub(crate) fn tweaked(bytes: &[u8]) -> Vec<u8> {
    let mut rgb = image::load_from_memory(bytes).unwrap().to_rgb8();
    let b = clear_white(&rgb).silhouette.bbox().unwrap();
    let (x, y) = ((b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2);
    let mut p = *rgb.get_pixel(x, y);
    p.0 = if p.0.iter().all(|c| *c >= 245) {
        if p.0 == [250, 250, 250] {
            [251, 251, 251]
        } else {
            [250, 250, 250]
        }
    } else {
        [p.0[0] ^ 1, p.0[1], p.0[2]]
    };
    rgb.put_pixel(x, y, p);
    png(&rgb)
}
/// UCc CS.3: the SHA-256 of the PNG delivered for a style answer `png` given through
/// `Ill::style`/`style_for` (its style crop, then cropped to its silhouette with the border).
pub(crate) fn delivered_sha(png: &[u8]) -> String {
    let answered = fakes::drawing_of_crop(png);
    let rgb = image::load_from_memory(&answered).unwrap().to_rgb8();
    sha(
        &psm_research::illustrator::images::rgb_png(&crop_to_silhouette(
            &rgb,
            SILHOUETTE_BORDER_SHARE,
        ))
        .unwrap(),
    )
}
/// UCc CS.3: where the delivered drawing of the recorded drawing `name` starts on the recorded
/// canvas (its silhouette box less the border; negative where the border passes the canvas edge),
/// so recorded-canvas pixels map to delivered ones by subtracting it.
pub(crate) fn crop_origin(name: &str) -> (f64, f64) {
    let b = silhouette(name).bbox().unwrap();
    let border = (SILHOUETTE_BORDER_SHARE * f64::from(b.width().max(b.height()))).round();
    (f64::from(b.x0) - border, f64::from(b.y0) - border)
}
/// `sideboard_front` with the right front leg erased (fixtures README: white box over x
/// 75.5–80 %, y 58.5–71 %).
pub(crate) fn tampered() -> Vec<u8> {
    let mut rgb = image::load_from_memory(&drawing("sideboard_front"))
        .unwrap()
        .to_rgb8();
    let (w, h) = (f64::from(rgb.width()), f64::from(rgb.height()));
    for y in (h * 0.585) as u32..(h * 0.71) as u32 {
        for x in (w * 0.755) as u32..(w * 0.80) as u32 {
            rgb.put_pixel(x, y, image::Rgb([255, 255, 255]));
        }
    }
    png(&rgb)
}
pub(crate) fn check_answer(name: &str) -> Json {
    let all: Json = serde_json::from_slice(&fx("responses/checks.json")).unwrap();
    let mut answer = all[name].clone();
    answer.as_object_mut().unwrap().remove("usage");
    answer
}
pub(crate) fn sha(bytes: &[u8]) -> String {
    psm_research::files::sha256_hex(bytes)
}

pub(crate) fn prices() -> Json {
    json!([
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
    ])
}

/// A Dining chairs item with a two-shot template; Front (shot 1: width bottom, height right)
/// and Side (shot 2: seat height from its front edge spot to the floor); width 45, height 80,
/// seat height 45.5 cm.
pub(crate) struct Ill {
    pub(crate) h: Harness,
    pub(crate) containers: Vec<i64>,
    pub(crate) front: i64,
    pub(crate) side: i64,
    /// The harness's first session (a Sideboard item, no guide).
    pub(crate) other_session: i64,
}

pub(crate) fn definitions() -> Vec<Definition> {
    [(W, "Width"), (H, "Height"), (SEAT, "Seat height")]
        .into_iter()
        .map(|(key, label)| Definition {
            integration: "illus".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm": {"CENTIMETERS": 100, "INCHES": 254},
                                "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect()
}

/// DS6: the view's confirmed "Drawn at" (08D §32B): without it a view is not set up and waits.
pub(crate) fn confirm(
    guides: &DimensionGuideService<'_>,
    view: i64,
    horizontal: &[&str],
    vertical: &[&str],
) {
    let keys = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
    guides
        .view_drawn_at_set(
            view,
            Some(DrawnAt {
                horizontal: keys(horizontal),
                vertical: keys(vertical),
            }),
        )
        .unwrap();
}

pub(crate) fn ill_with(container_for_front: bool) -> Ill {
    let mut h = Harness::new();
    let other_session = h.session_id;
    let defs = definitions();
    h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &defs))
        .unwrap();
    let templates = TemplatesService::new(
        h.app.store(),
        h.app.clock.as_ref(),
        &ImageOpsImpl,
        h.app.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let containers: Vec<i64> = templates
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect();
    let guides = DimensionGuideService::new(h.app.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    let guide = guides.dimension_add(TYPE, SEAT).unwrap();
    let seat = guide.dimensions[2].id;
    let guide = guides
        .view_add(
            TYPE,
            "Front",
            container_for_front.then_some(containers[0]),
            None,
        )
        .unwrap();
    let front = guide.views[0].id;
    let guide = guides
        .view_add(
            TYPE,
            "Side",
            container_for_front.then_some(containers[1]),
            None,
        )
        .unwrap();
    let side = guide.views[1].id;
    for line in guide.lines.iter().filter(|l| l.view_id == side) {
        guides.line_remove(line.id).unwrap();
    }
    let spec: GuideLineSpec = serde_json::from_value(
        json!({"rule": "spots", "a": {"spot": SEAT_SPOT}, "b": "floor", "side": "right"}),
    )
    .unwrap();
    guides.line_set(side, seat, spec).unwrap();
    for view in [front, side] {
        confirm(&guides, view, &[W], &[H]);
    }
    let (item, session) = h
        .app
        .items()
        .create_local("ID2-1", "Dining chair", TYPE, None)
        .unwrap();
    h.item_id = item.id;
    h.session_id = session.session.id;
    for (key, value) in [(W, "45"), (H, "80"), (SEAT, "45.5")] {
        h.put(&Value {
            item_id: item.id,
            key: key.into(),
            value: json!({"value": value, "unit": "CENTIMETERS"}).to_string(),
            valid: true,
            provenance: Provenance::Human,
            ai_evidence: None,
            ai_confidence: None,
            ai_status: None,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            updated_at: h.now(),
        });
    }
    *h.ill.settings.lock().unwrap() = Some(json!({"quiet_seconds": 1, "prices": prices()}));
    Ill {
        h,
        containers,
        front,
        side,
        other_session,
    }
}

pub(crate) fn ill() -> Ill {
    ill_with(true)
}

impl Ill {
    pub(crate) fn hand(&self) -> HandAction<'_> {
        let a = &self.h.app;
        HandAction {
            store: a.store(),
            clock: a.clock.as_ref(),
            events: a.events.as_ref(),
            history: a.app.history.as_ref(),
            shots: a.app.camera_runtime.current_shots(),
        }
    }

    /// A photo dropped on shot `n`, without an adjusted preview yet.
    pub(crate) fn placed(&self, n: i64) -> i64 {
        let photo = self
            .h
            .add_photo_without_preview(self.h.session_id, Classification::Unreviewed);
        drop_on_container(&self.hand(), photo, n).unwrap();
        photo
    }

    /// The photo gets its adjusted preview (the fixture photo `name`); the app notes the session.
    pub(crate) fn preview(&self, photo: i64, name: &str) {
        self.h
            .give_preview_bytes(photo, &fx(&format!("photos/{name}.jpg")));
        self.h.service.session_changed(self.h.session_id);
    }

    /// A photo on shot `n` with the fixture photo `name` as its adjusted preview.
    pub(crate) fn shoot(&self, n: i64, name: &str) -> i64 {
        let photo = self.placed(n);
        self.preview(photo, name);
        photo
    }

    /// The style call answers `png` as a drawing of the crop it is sent (UCc CS.2: the recorded
    /// whole-photo drawing cut to its own style crop, `fakes::drawing_of_crop`).
    pub(crate) fn style(&self, png: Vec<u8>) {
        self.h
            .ill
            .image
            .reply(fakes::drawing_of_crop(&png), Some(usage()));
    }
    /// The style call answers exactly `png` (no crop).
    pub(crate) fn style_exact(&self, png: Vec<u8>) {
        self.h.ill.image.reply(png, Some(usage()));
    }
    pub(crate) fn style_for(&self, unit: &str, png: Vec<u8>) {
        self.h
            .ill
            .image
            .reply_for(unit, fakes::drawing_of_crop(&png), Some(usage()));
    }
    pub(crate) fn cut(&self, name: &str) {
        self.h.ill.cutout.set(FakeCutout::new(silhouette(name)));
    }
    pub(crate) fn check(&self, unit: &str, answer: &str) {
        self.h.model.reply(Stage::Check, unit, check_answer(answer));
    }
    /// The whole styled pass for `name` on shot `n`.
    pub(crate) fn styled(&self, n: i64, name: &str) -> i64 {
        self.cut(name);
        self.style(drawing(name));
        self.check("check:1", name);
        self.shoot(n, name)
    }

    /// The quiet time passes: the scan queues, the runner starts and runs the run.
    pub(crate) fn draw(&self) {
        self.h.tick(1_100);
    }

    pub(crate) fn runs(&self) -> Vec<RunRow> {
        let session = self.h.session_id;
        self.h
            .query(|c| rstore::illustrate_runs(c, Some(session)).unwrap())
    }
    pub(crate) fn run(&self) -> RunRow {
        let runs = self.runs();
        assert_eq!(runs.len(), 1, "one illustrate run");
        runs[0].clone()
    }
    pub(crate) fn illustrations(&self) -> Vec<Illustration> {
        let session = self.h.session_id;
        self.h.query(|c| rstore::illustrations(c, session).unwrap())
    }
    pub(crate) fn view(&self, view_id: i64) -> Illustration {
        self.illustrations()
            .into_iter()
            .find(|i| i.view_id == view_id)
            .expect("an illustration for the view")
    }
    pub(crate) fn drawing_of(&self, photo: i64) -> IllustrationDrawing {
        let session = self.h.session_id;
        self.h
            .query(|c| rstore::latest_drawing(c, session, photo).unwrap())
            .expect("a drawing row")
    }
    pub(crate) fn drawing_count(&self) -> i64 {
        let session = self.h.session_id;
        self.h.query(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM illustration_drawings WHERE session_id=?1",
                [session],
                |r| r.get(0),
            )
            .unwrap()
        })
    }
    /// `(stage, unit_key, state)` of every call of the run, in order.
    pub(crate) fn calls(&self, run: i64) -> Vec<(String, String, String)> {
        self.h
            .calls(run)
            .into_iter()
            .map(|c| (c.stage, c.unit_key, c.state))
            .collect()
    }
    /// The delivered file: a PNG sheet since DS7 (08D MC-DI13; `webp_sha` keeps its name).
    pub(crate) fn webp_path(&self, sha: &str) -> std::path::PathBuf {
        self.h
            .app
            .app
            .paths
            .root
            .join("illustrations")
            .join(&sha[..2])
            .join(format!("{sha}.png"))
    }
    pub(crate) fn changed_events(&self) -> usize {
        let session = self.h.session_id;
        self.h
            .app
            .events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| {
                matches!(e, AppEvent::IllustrationsChanged { session_id } if *session_id == session)
            })
            .count()
    }
    pub(crate) fn no_model_key(&self) {
        self.h.app.secrets.set("research-model-key", "").unwrap();
    }
}

pub(crate) fn usage() -> Vec<(String, i64)> {
    STYLE_USAGE.iter().map(|(u, n)| ((*u).into(), *n)).collect()
}

pub(crate) fn answered(stage: &str, unit: &str) -> (String, String, String) {
    (stage.into(), unit.into(), "answered".into())
}

// ---- C13: the trigger -------------------------------------------------------------------------

#[test]
fn id2_c13a_quiet_time_then_one_draw_run() {
    let s = ill();
    s.cut("sideboard_front");
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.h.tick(500);
    assert!(s.runs().is_empty(), "nothing queued at 0.5 s");
    s.h.tick(600);
    let run = s.run();
    assert_eq!(run.trigger, RunTrigger::Illustrate);
    let job = psm_research::illustrator::trigger::job_of(&run).unwrap();
    assert_eq!(job.photo_id, photo);
    assert_eq!(job.kind, psm_research::illustrator::RunKind::Draw);
}

#[test]
fn id2_c13b_new_generation_or_recompose_queues_nothing() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.runs().len(), 1);
    s.preview(photo, "sideboard_front");
    s.draw();
    s.h.tick(5_000);
    assert_eq!(s.runs().len(), 1, "a new preview generation queues nothing");
    s.h.recompose(photo);
    s.h.service.session_changed(s.h.session_id);
    s.draw();
    s.h.tick(5_000);
    assert_eq!(s.runs().len(), 1, "a composition change queues nothing");
}

#[test]
fn id2_c13c_no_auto_no_guide_no_container_queue_nothing() {
    // `auto` false.
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"auto": false, "quiet_seconds": 1, "prices": prices()}));
    s.styled(1, "sideboard_front");
    s.draw();
    s.h.tick(5_000);
    assert!(s.runs().is_empty(), "auto off");
    // An item type with no guide (the harness's Sideboard session).
    let p =
        s.h.add_photo_with_preview(s.other_session, Classification::Main);
    let _ = p;
    s.h.service.session_changed(s.other_session);
    s.h.tick(5_000);
    assert!(
        s.h.query(|c| rstore::illustrate_runs(c, None).unwrap())
            .is_empty(),
        "no guide"
    );
    // Views whose container is None.
    let s = ill_with(false);
    s.styled(1, "sideboard_front");
    s.draw();
    s.h.tick(5_000);
    assert!(s.runs().is_empty(), "no view with a container");
}

#[test]
fn id2_c13d_waits_for_the_adjusted_preview() {
    let s = ill();
    s.cut("sideboard_front");
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    let photo = s.placed(1);
    s.h.give_original_preview(photo);
    s.h.service.session_changed(s.h.session_id);
    s.draw();
    s.h.tick(5_000);
    assert!(s.runs().is_empty(), "no adjusted preview yet");
    s.preview(photo, "sideboard_front");
    s.draw();
    assert_eq!(s.run().state, RunState::Finished);
}

// ---- C14: start -------------------------------------------------------------------------------

#[test]
fn id2_c14a_illustrate_waits_for_running_then_goes_first() {
    let s = ill();
    let running = s.h.insert_run_for(
        s.h.query(|c| {
            c.query_row(
                "SELECT item_id FROM sessions WHERE id=?1",
                [s.other_session],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
        }),
        s.other_session,
        RunState::Running,
        None,
        None,
    );
    s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.run().state, RunState::Queued, "waits for the running run");
    let other_item = s.h.run_row(running).item_id;
    let waiting = s.h.query(|c| {
        c.execute(
            "UPDATE research_runs SET state='finished' WHERE id=?1",
            [running],
        )
        .unwrap();
        rstore::insert_run(
            c,
            &rstore::NewRun {
                item_id: other_item,
                session_id: s.other_session,
                trigger: RunTrigger::Arranged,
                state: RunState::Queued,
                queued_at: 0,
                started_at: None,
                settings_snapshot: None,
                form_snapshot: None,
                input_snapshot: None,
            },
        )
        .unwrap()
    });
    s.h.tick(0);
    assert_eq!(
        s.run().state,
        RunState::Finished,
        "the illustrate run went first"
    );
    assert_eq!(s.h.run_row(waiting).state, RunState::Queued);
}

#[test]
fn id2_c14b_starts_without_research_prerequisites_and_over_the_day_limit() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.h.app.secrets.set("research-search-key", "").unwrap();
    s.h.patch_settings(json!({"max_cost_per_day": "0"}));
    s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(run.state, RunState::Finished);
    assert!(
        s.calls(run.id).is_empty(),
        "the day limit is applied per call"
    );
    assert_eq!(s.drawing_of(run_photo(&run)).source, DrawingSource::Code);
}

pub(crate) fn run_photo(run: &RunRow) -> i64 {
    psm_research::illustrator::trigger::job_of(run)
        .unwrap()
        .photo_id
}

// ---- C15: the full styled run ----------------------------------------------------------------

#[test]
fn id2_c15a_full_styled_run() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![answered("style", "style:1"), answered("check", "check:1")],
        "no spots call: Front has no spots line"
    );
    assert_eq!(s.drawing_count(), 1);
    let d = s.drawing_of(photo);
    assert_eq!(
        (d.source, d.check),
        (DrawingSource::Styled, CheckOutcome::Passed)
    );
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::ToCheck);
    assert!(!front.approved);
    assert!(s.webp_path(front.webp_sha.as_deref().unwrap()).is_file());
    assert_eq!(
        s.changed_events(),
        3,
        "IllustrationsChanged after queue, start and result"
    );
}

#[test]
fn id2_c15b_webp_values_and_geometry() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.draw();
    let front = s.view(s.front);
    let bytes = std::fs::read(s.webp_path(front.webp_sha.as_deref().unwrap())).unwrap();
    // DS7 re-derivation (MC-DI13): the delivered file is the 1600 × 1600 PNG sheet.
    let sheet = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).unwrap();
    assert_eq!((sheet.width(), sheet.height()), (1600, 1600));
    let values: Json = serde_json::from_str(&front.values_snapshot).unwrap();
    assert_eq!(values[W]["value"], "45");
    assert_eq!(values[H]["value"], "80");
    let geometry: Json = serde_json::from_str(&front.geometry).unwrap();
    let expected: Json = serde_json::from_slice(&fx("expected.json")).unwrap();
    let e = &expected["pieces"]["sideboard_front"]["extent"];
    // UCc CS.3: the delivered drawing is the recorded one cropped to its silhouette.
    let (ox, oy) = crop_origin("sideboard_front");
    let (x0, x1, y0, y1) = (
        e["x0"].as_f64().unwrap() - ox,
        e["x1"].as_f64().unwrap() - ox,
        e["y0"].as_f64().unwrap() - oy,
        e["y1"].as_f64().unwrap() - oy,
    );
    let lines: Vec<&Json> = geometry.as_object().unwrap().values().collect();
    assert_eq!(lines.len(), 2);
    let near = |got: f64, want: f64, size: f64| (got - want).abs() <= 0.01 * size;
    let mut horizontal = 0;
    let mut vertical = 0;
    for line in lines {
        assert_eq!(line["origin"], "rule");
        let (a, b) = (&line["a"], &line["b"]);
        let (ax, ay, bx, by) = (
            a[0].as_f64().unwrap(),
            a[1].as_f64().unwrap(),
            b[0].as_f64().unwrap(),
            b[1].as_f64().unwrap(),
        );
        if (ay - by).abs() < 1.0 {
            horizontal += 1;
            let (l, r) = (ax.min(bx), ax.max(bx));
            assert!(
                near(l, x0, x1 - x0) && near(r, x1, x1 - x0),
                "width {l}..{r} vs {x0}..{x1}"
            );
        } else {
            vertical += 1;
            let (t, bt) = (ay.min(by), ay.max(by));
            assert!(
                near(t, y0, y1 - y0) && near(bt, y1, y1 - y0),
                "height {t}..{bt} vs {y0}..{y1}"
            );
        }
    }
    assert_eq!((horizontal, vertical), (1, 1));
}

#[test]
fn id2_c15c_style_input_is_the_cutout_crop() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    let style = s.h.ill.image.requests();
    assert_eq!(style.len(), 1);
    let (sent_sha, long_edge) = style[0].images[0].clone();
    assert!(long_edge <= 1536);
    // The crop is not the whole frame: its aspect follows the cut-out box + 8 %.
    let bytes = s.h.files().path(&sent_sha);
    let crop = image::open(bytes).unwrap();
    let mask = silhouette("sideboard_front");
    let b = mask.bbox().unwrap();
    let margin = 0.08 * f64::from(b.width().max(b.height()));
    let want_w = (f64::from(b.width()) + 2.0 * margin).min(f64::from(mask.width));
    let want_h = (f64::from(b.height()) + 2.0 * margin).min(f64::from(mask.height));
    let got = f64::from(crop.width()) / f64::from(crop.height());
    assert!(
        ((want_w / want_h) - got).abs() < 0.05,
        "crop aspect {got} vs {}",
        want_w / want_h
    );
    let calls = s.h.calls(run.id);
    let record: Json = serde_json::from_str(&calls[0].request).unwrap();
    assert!(record.to_string().contains(&sent_sha));
    let outbound = s.h.outbound(run.id);
    let style_out: Vec<_> = outbound
        .iter()
        .filter(|o| o.call_id == calls[0].id)
        .collect();
    assert_eq!(style_out.len(), 1);
    assert_eq!(style_out[0].photo_id, photo);
}

// ---- C16: retry ------------------------------------------------------------------------------

#[test]
fn id2_c16a_findings_then_a_second_attempt_passes() {
    let s = ill();
    let first = drawing("sideboard_side");
    let second = tweaked(&first);
    s.cut("sideboard_side");
    s.style_for("style:1", first.clone());
    s.style_for("style:2", second.clone());
    s.check("check:1", "sideboard_side");
    s.check("check:2", "sideboard_front");
    let photo = s.shoot(1, "sideboard_side");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![
            answered("style", "style:1"),
            answered("check", "check:1"),
            answered("style", "style:2"),
            answered("check", "check:2"),
        ]
    );
    let requests = s.h.ill.image.requests();
    assert_eq!(
        requests[1].input["prompt"],
        style_prompt(
            STYLE_INSTRUCTION,
            Some("Vertical handle on the visible panel")
        )
    );
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    let d = s.drawing_of(photo);
    assert_eq!(d.drawing_sha, delivered_sha(&second));
    assert_eq!(d.other_sha.as_deref(), Some(delivered_sha(&first).as_str()));
}

#[test]
fn id2_c16b_findings_twice_needs_check_and_both_kept() {
    let s = ill();
    let first = tampered();
    let second = tweaked(&first);
    s.cut("sideboard_front");
    s.style_for("style:1", first.clone());
    s.style_for("style:2", second.clone());
    s.check("check:1", "sideboard_front_TAMPERED");
    s.check("check:2", "sideboard_front_TAMPERED");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    let calls = s.calls(run.id);
    assert_eq!(calls.iter().filter(|c| c.0 == "style").count(), 2);
    assert_eq!(calls.iter().filter(|c| c.0 == "check").count(), 2);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsCheck);
    assert_eq!(
        front.reason.as_deref(),
        Some("Right front leg is missing.; Right rear leg is only partially drawn.")
    );
    let d = s.drawing_of(photo);
    assert_eq!(d.check, CheckOutcome::Findings);
    assert_eq!(d.drawing_sha, delivered_sha(&second));
    assert_eq!(d.other_sha.as_deref(), Some(delivered_sha(&first).as_str()));
    let files = psm_research::illustrator::files::IllustrationFiles::new(&s.h.app.app.paths.root);
    assert!(
        files.png_path(&d.drawing_sha).is_file()
            && files.png_path(&delivered_sha(&first)).is_file()
    );
}

// ---- C17: backstop ---------------------------------------------------------------------------

#[test]
fn id2_c17a_backstop_skips_the_check() {
    let s = ill();
    // UCc: the cut-out is the chair's own silhouette turned 180° inside its box — the same box,
    // fill and centre (the position/fill backstop passes), a different shape (IoU < 0.5).
    let upright = silhouette("dchairA_main");
    let b = upright.bbox().unwrap();
    let mut turned = Mask::new(upright.width, upright.height);
    for y in b.y0..=b.y1 {
        for x in b.x0..=b.x1 {
            turned.set(x, y, upright.get(b.x0 + b.x1 - x, b.y0 + b.y1 - y));
        }
    }
    s.h.ill.cutout.set(FakeCutout::new(turned));
    s.style(drawing("dchairA_main"));
    let photo = s.shoot(1, "dchairA_main");
    s.draw();
    let run = s.run();
    assert_eq!(s.calls(run.id), vec![answered("style", "style:1")]);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsCheck);
    assert_eq!(front.reason.as_deref(), Some(place::BACKSTOP_REASON));
    let d = s.drawing_of(photo);
    assert_eq!(d.check, CheckOutcome::Backstop);
    assert!(d.iou.unwrap() < 0.5);
}

/// UCc re-derivation (CS.1): old = no cut-out, style and check run, `to_check`; new = no call,
/// the run `failed`, the view `failed` with `NO_PIECE_REASON`.
#[test]
fn id2_c17b_no_cutout_the_check_decides() {
    let s = ill();
    s.h.ill.cutout.set(FakeCutout::failing("no piece"));
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(s.calls(run.id), Vec::<(String, String, String)>::new());
    assert_eq!(run.state, RunState::Failed);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::Failed);
    assert_eq!(front.reason.as_deref(), Some(place::NO_PIECE_REASON));
}

// ---- C18: fallbacks --------------------------------------------------------------------------

fn code_reason_of(
    s: &Ill,
) -> (
    DrawingSource,
    CheckOutcome,
    IllustrationState,
    Option<String>,
) {
    let run = s.run();
    let d = s.drawing_of(run_photo(&run));
    let front = s.view(s.front);
    (d.source, d.check, front.state, front.reason)
}

#[test]
fn id2_c18a_no_key_code_drawing() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.no_model_key();
    s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert!(s.calls(run.id).is_empty());
    assert_eq!(
        code_reason_of(&s),
        (
            DrawingSource::Code,
            CheckOutcome::NotChecked,
            IllustrationState::ToCheck,
            Some("Drawn without style — no key".into())
        )
    );
    assert_eq!(run.state, RunState::Finished);
}

#[test]
fn id2_c18b_offline_and_day_limit_code_drawing() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.h.ill.image.fault(fakes::offline());
    s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert!(
        s.calls(run.id)
            .iter()
            .all(|c| c.2 != "answered" && c.2 != "failed"),
        "no call sent"
    );
    let (source, _, _, reason) = code_reason_of(&s);
    assert_eq!(source, DrawingSource::Code);
    assert_eq!(reason.as_deref(), Some("Drawn without style — offline"));

    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.h.patch_settings(json!({"max_cost_per_day": "0"}));
    s.styled(1, "sideboard_front");
    s.draw();
    assert!(s.calls(s.run().id).is_empty());
    let (source, _, _, reason) = code_reason_of(&s);
    assert_eq!(source, DrawingSource::Code);
    assert_eq!(reason.as_deref(), Some("Drawn without style — day limit"));
}

#[test]
fn id2_c18c_style_failed_code_drawing() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.cut("sideboard_front");
    s.h.ill.image.fault(fakes::status(400, "server error"));
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![("style".into(), "style:1".into(), "failed".into())]
    );
    let (source, _, _, reason) = code_reason_of(&s);
    assert_eq!(source, DrawingSource::Code);
    assert_eq!(
        reason.as_deref(),
        Some("Drawn without style — the style call failed: server error")
    );
    let run = s.run();
    assert_eq!(run.state, RunState::Finished);
    assert_eq!(run.error, None);
}

#[test]
fn id2_c18d_nothing_delivered_the_run_fails() {
    let s = ill();
    s.no_model_key();
    s.h.ill.cutout.set(FakeCutout::failing("no piece"));
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(run.state, RunState::Failed);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::Failed);
    // UCc re-derivation (CS.1): old `NO_CUTOUT_REASON` → new `NO_PIECE_REASON`.
    assert_eq!(front.reason.as_deref(), Some(place::NO_PIECE_REASON));
    assert_eq!(s.drawing_count(), 0);
}

/// Review r1 R1-1: a run that ended without a drawing (failed, or cancelled) is not queued again
/// by the trigger while ticks continue and the session is noted (the wiring forwards every
/// research change as a note); only Redraw queues that photo again.
#[test]
fn id2_r1_1_an_ended_run_is_not_queued_again_by_the_trigger() {
    let s = ill();
    s.no_model_key();
    s.h.ill.cutout.set(FakeCutout::failing("no piece"));
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!(s.run().state, RunState::Failed);
    let ticks = |s: &Ill| {
        for _ in 0..8 {
            s.h.service.session_changed(s.h.session_id);
            s.h.tick(1_100);
        }
    };
    ticks(&s);
    let runs = s.runs();
    assert_eq!(runs.len(), 1, "a failed run is not queued again");
    assert_eq!(runs[0].state, RunState::Failed);
    assert_eq!(s.view(s.front).state, IllustrationState::Failed);

    // Redraw queues one more; cancelled while queued, it is not queued again either.
    let front = s.view(s.front).id;
    s.h.service.illustration_redraw(front).unwrap();
    s.h.service.illustration_cancel(front).unwrap();
    ticks(&s);
    let states: Vec<RunState> = s.runs().iter().map(|r| r.state).collect();
    assert_eq!(states, vec![RunState::Failed, RunState::Cancelled]);

    // Redraw still queues that photo after both.
    s.h.service.illustration_redraw(front).unwrap();
    let runs = s.runs();
    assert_eq!(runs.len(), 3);
    assert_eq!(runs[2].state, RunState::Queued);
    assert_eq!(run_photo(&runs[2]), photo);
}

#[test]
fn id2_c18e_check_cannot_run() {
    // The style call (75 244 µUSD) reaches the run's cap of 0.05 USD.
    let s = ill();
    s.h.patch_settings(json!({"max_cost_per_run": "0.05"}));
    s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(s.h.run_row(run.id).cost_micro_usd, 75_244);
    assert_eq!(s.calls(run.id), vec![answered("style", "style:1")]);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsCheck);
    assert_eq!(
        front.reason.as_deref(),
        Some("The drawing could not be checked: cost limit")
    );
    // The check call fails.
    let s = ill();
    s.cut("sideboard_front");
    s.style(drawing("sideboard_front"));
    s.h.model.fault_for(
        Stage::Check,
        "check:1",
        fakes::status(400, "bad request body"),
    );
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![
            answered("style", "style:1"),
            ("check".into(), "check:1".into(), "failed".into())
        ],
        "no retry"
    );
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsCheck);
    assert_eq!(
        front.reason.as_deref(),
        Some("The drawing could not be checked: bad request body")
    );
}

// ---- C19: spots -------------------------------------------------------------------------------

pub(crate) fn seat_answer(found: bool) -> Json {
    let recorded: Json = serde_json::from_slice(&fx("responses/spots/dchairA_side.json")).unwrap();
    let mut point = recorded["answer"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == SEAT_SPOT)
        .unwrap()
        .clone();
    if !found {
        point = json!({"name": SEAT_SPOT, "found": false, "x": 0, "y": 0});
    }
    json!({"points": [point]})
}

#[test]
fn id2_c19a_spots_place_the_line() {
    let s = ill();
    s.h.model.reply(Stage::Spots, "spots", seat_answer(true));
    s.styled(2, "dchairA_side");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![
            answered("style", "style:1"),
            answered("check", "check:1"),
            answered("spots", "spots"),
        ]
    );
    let spots: Vec<_> =
        s.h.model
            .requests()
            .into_iter()
            .filter(|c| c.stage == Some(Stage::Spots))
            .collect();
    assert_eq!(spots.len(), 1);
    assert_eq!(
        spots[0].input,
        json!(spots_input_text(&[SEAT_SPOT.to_owned()], &[]))
    );
    let side = s.view(s.side);
    assert_eq!(side.state, IllustrationState::ToCheck);
    let geometry: Json = serde_json::from_str(&side.geometry).unwrap();
    let line = geometry.as_object().unwrap().values().next().unwrap();
    assert_eq!(line["origin"], "model");
    let values: Json = serde_json::from_str(&side.values_snapshot).unwrap();
    assert_eq!(
        place::label_for(Some(&values[SEAT]), &json!({"CENTIMETERS": 100})),
        place::LineLabel::Label("45.5 cm".into())
    );
}

#[test]
fn id2_c19b_spot_not_found_needs_points() {
    let s = ill();
    s.h.model.reply(Stage::Spots, "spots", seat_answer(false));
    s.styled(2, "dchairA_side");
    s.draw();
    let side = s.view(s.side);
    assert_eq!(side.state, IllustrationState::NeedsPoints);
    assert_eq!(
        side.reason.as_deref(),
        Some("Show where \"top of the seat at its front edge\" is")
    );
}

#[test]
fn id2_c19c_spots_cannot_run_needs_points() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.no_model_key();
    s.styled(2, "dchairA_side");
    s.draw();
    let run = s.run();
    assert!(s.calls(run.id).is_empty(), "no spots call");
    assert_eq!(s.view(s.side).state, IllustrationState::NeedsPoints);
}

#[test]
fn id2_c19d_shared_photo_one_run_two_illustrations() {
    let s = ill();
    let detail = DimensionGuideService::new(s.h.app.store())
        .view_add(TYPE, "Front detail", Some(s.containers[0]), Some(s.front))
        .unwrap()
        .views
        .iter()
        .find(|v| v.name == "Front detail")
        .unwrap()
        .id;
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(s.calls(run.id).iter().filter(|c| c.0 == "style").count(), 1);
    assert_eq!(s.drawing_count(), 1);
    let d = s.drawing_of(photo);
    let rows = s.illustrations();
    assert_eq!(rows.len(), 2);
    for view in [s.front, detail] {
        assert_eq!(
            rows.iter().find(|r| r.view_id == view).unwrap().drawing_id,
            Some(d.id)
        );
    }
}

// ---- C20: resume, run end, log ---------------------------------------------------------------

fn committed(h: &Harness, unit: &'static str) -> impl FnMut() -> bool + Send + 'static {
    let store = h.store().clone();
    move || {
        store
            .research_transaction(|tx| {
                tx.conn()
                    .query_row(
                        "SELECT COUNT(*) FROM research_stage_outputs WHERE unit_key=?1",
                        [unit],
                        |r| r.get::<_, i64>(0),
                    )
                    .map_err(|e| psm_core::Error::InvalidData(e.to_string()))
            })
            .unwrap()
            > 0
    }
}

#[test]
fn id2_c20a_resume_after_style_committed() {
    let mut s = ill();
    let photo = s.styled(1, "sideboard_front");
    let when = committed(&s.h, "style:1");
    s.h.kill_when(when);
    s.h.tick_killed(1_100);
    s.h.tick(0);
    let run = s.run();
    assert_eq!(run.state, RunState::Finished);
    assert_eq!(
        s.calls(run.id),
        vec![answered("style", "style:1"), answered("check", "check:1")],
        "no second style call"
    );
    assert_eq!(s.h.ill.image.requests().len(), 1);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(s.drawing_of(photo).check, CheckOutcome::Passed);
}

#[test]
fn id2_c20b_resume_after_a_kill_during_the_check_send() {
    let mut s = ill();
    s.styled(1, "sideboard_front");
    s.h.model.before_call(|call| {
        if call.stage == Some(Stage::Check) {
            kill();
        }
    });
    s.h.tick_killed(1_100);
    s.h.tick(0);
    let run = s.run();
    assert_eq!(run.state, RunState::Finished);
    let calls = s.calls(run.id);
    assert_eq!(calls.iter().filter(|c| c.0 == "style").count(), 1);
    let checks: Vec<_> = calls.iter().filter(|c| c.0 == "check").collect();
    assert_eq!(checks.len(), 2);
    assert_ne!(
        checks[0].2, "answered",
        "the open call was closed as failed"
    );
    assert_eq!(checks[1].2, "answered");
    let results =
        s.h.outputs(run.id)
            .into_iter()
            .filter(|o| o.unit_key == "result")
            .count();
    assert_eq!(results, 1);
}

#[test]
fn id2_c20c_run_row_and_snapshot() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(run.state, RunState::Finished);
    assert_eq!(run.trigger, RunTrigger::Illustrate);
    let snapshot: Json = serde_json::from_str(run.settings_snapshot.as_deref().unwrap()).unwrap();
    assert_eq!(
        snapshot["illustrator"],
        json!({"photo_id": photo, "kind": "draw", "note": null})
    );
}

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn id2_c20d_log_lines_in_order_without_key() {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let s = ill();
        s.styled(1, "sideboard_front");
        s.draw();
        assert_eq!(s.run().state, RunState::Finished);
    });
    let text = String::from_utf8(lines.0.lock().unwrap().clone()).unwrap();
    let ours: Vec<&str> = text
        .lines()
        .filter_map(|l| l.find("illustrator.").map(|i| &l[i..]))
        .collect();
    let names: Vec<&str> = ours
        .iter()
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    let first = |name: &str| names.iter().position(|n| *n == name).unwrap_or(usize::MAX);
    assert!(
        first("illustrator.queued") < first("illustrator.started"),
        "{names:?}"
    );
    assert!(first("illustrator.started") < first("illustrator.stage"));
    let last_stage = names
        .iter()
        .rposition(|n| *n == "illustrator.stage")
        .unwrap();
    assert!(last_stage < first("illustrator.delivered"));
    assert_ne!(first("illustrator.delivered"), usize::MAX);
    for stage in ["cutout", "style", "clear", "backstop", "check"] {
        assert!(
            ours.iter()
                .any(|l| l.starts_with("illustrator.stage")
                    && l.contains(&format!("stage={stage} "))),
            "a stage line for {stage}"
        );
    }
    assert!(!text.contains(crate::harness::MODEL_KEY));
}
