use crate::{
    harness::{save_research, test_settings},
    id2_runs::{Ill, drawing, fx, ill},
};
use image::ImageEncoder;
use psm_core::{
    domain::dimension_guide::{ExampleSource, ExampleState},
    ports::secrets::SecretStore,
    services::{dimension_guide::DimensionGuideService, templates::TemplatesService},
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    api::ResearchApi,
    domain::{CallFailure, FailureKind, RunTrigger, Stage},
    illustrator::{files::IllustrationFiles, setup::ExampleSourceOption},
};
use serde_json::{Value, json};

fn with_photo() -> Ill {
    with_photo_of(
        image::load_from_memory(&fx("photos/sideboard_front.jpg"))
            .unwrap()
            .to_rgb8(),
    )
}
/// The shot's example photo is `photo`, written as a PNG at run time.
fn with_photo_of(photo: image::RgbImage) -> Ill {
    let s = ill();
    let path = s.h.app.app.paths.root.join("example.png");
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &photo,
            photo.width(),
            photo.height(),
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    std::fs::write(&path, bytes).unwrap();
    TemplatesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
    )
    .container_example_set(s.containers[0], &path)
    .unwrap();
    s
}
fn ready(s: &Ill) -> psm_core::domain::dimension_guide::ViewExample {
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    assert_eq!(
        s.h.service
            .example_begin(s.front, s.containers[0])
            .unwrap()
            .state,
        ExampleState::Generating
    );
    s.h.service
        .example_finish(s.front, s.containers[0])
        .unwrap()
}
#[derive(Clone, Default)]
struct Lines(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// What `f` logged (the `view_setup.example` line of §4.7).
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let sub = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let out = tracing::subscriber::with_default(sub, f);
    let bytes = lines.0.lock().unwrap().clone();
    (out, String::from_utf8(bytes).unwrap())
}
fn setup_runs(s: &Ill) -> Vec<(i64, String, i64, i64, String)> {
    s.h.query(|c| {
        let mut stmt = c.prepare("SELECT id,trigger,session_id,item_id,state FROM research_runs WHERE trigger='setup' ORDER BY id").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap().map(Result::unwrap).collect()
    })
}

#[test]
fn va3a_c6a_owner_file_has_no_outbound_photo() {
    let s = with_photo();
    let row = ready(&s);
    assert_eq!(row.state, ExampleState::Ready, "{row:?}");
    let runs = setup_runs(&s);
    assert_eq!(runs.len(), 1);
    let request: Value = s.h.query(|c| {
        c.query_row(
            "SELECT request FROM research_calls WHERE run_id=?1 AND stage='style'",
            [runs[0].0],
            |r| {
                let text: String = r.get(0)?;
                Ok(serde_json::from_str(&text).unwrap())
            },
        )
        .unwrap()
    });
    assert!(
        request["file"]["image_sha256"].as_str().is_some(),
        "{request}"
    );
    assert!(request.get("photo").is_none());
    let outbound: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM research_outbound WHERE run_id=?1",
            [runs[0].0],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(outbound, 0);
}

#[test]
fn va3a_c7a_ready_is_style_then_check_in_finished_setup_run() {
    let s = with_photo();
    let (row, log) = logged(|| ready(&s));
    let line = format!(
        "view_setup.example view={} shot={} source=style state=ready calls=2",
        s.front, s.containers[0]
    );
    assert!(log.contains(&line), "{log}");
    assert_eq!(row.state, ExampleState::Ready, "{row:?}");
    assert_eq!(
        row.source,
        Some(psm_core::domain::dimension_guide::ExampleSource::Style)
    );
    assert!(row.drawing_sha.as_ref().is_some_and(|sha| {
        psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
            .png_path(sha)
            .exists()
    }));
    assert_eq!(row.reason, None);
    assert_eq!(
        setup_runs(&s),
        vec![(
            row.run_id.unwrap(),
            RunTrigger::Setup.as_str().into(),
            0,
            0,
            "finished".into()
        )]
    );
    let stages: Vec<String> = s.h.query(|c| {
        let mut stmt = c
            .prepare("SELECT stage FROM research_calls WHERE run_id=?1 ORDER BY id")
            .unwrap();
        stmt.query_map([row.run_id.unwrap()], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    });
    assert_eq!(stages, vec![Stage::Style.as_str(), Stage::Check.as_str()]);
}

#[test]
fn va3a_c8b_no_example_photo_refuses_without_row() {
    let s = ill();
    assert_eq!(
        s.h.service
            .example_begin(s.front, s.containers[0])
            .unwrap_err()
            .to_string(),
        "invalid_value: the shot has no example photo"
    );
    assert_eq!(
        s.h.service.example_get(s.front, s.containers[0]).unwrap(),
        None
    );
}

#[test]
fn va3a_c6b_piece_style_keeps_photo_record() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    let request: Value = s.h.query(|c| {
        c.query_row(
            "SELECT request FROM research_calls WHERE run_id=?1 AND stage='style'",
            [run.id],
            |r| {
                let text: String = r.get(0)?;
                Ok(serde_json::from_str(&text).unwrap())
            },
        )
        .unwrap()
    });
    assert!(request["photo"]["image_sha256"].as_str().is_some());
    assert!(request.get("file").is_none());
    let outbound: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM research_outbound WHERE run_id=?1",
            [run.id],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert!(outbound >= 1);
}

#[test]
fn va3a_c7b_style_input_is_greyscale_and_bounded() {
    // A colour photo whose long edge (2048 × 1536) is above the bound: the fixture scaled up.
    let fixture = image::load_from_memory(&fx("photos/sideboard_front.jpg"))
        .unwrap()
        .to_rgb8();
    let large =
        image::imageops::resize(&fixture, 2048, 1536, image::imageops::FilterType::Triangle);
    let s = with_photo_of(large);
    let row = ready(&s);
    let request: Value = s.h.query(|c| {
        c.query_row(
            "SELECT request FROM research_calls WHERE run_id=?1 AND stage='style'",
            [row.run_id.unwrap()],
            |r| {
                let text: String = r.get(0)?;
                Ok(serde_json::from_str(&text).unwrap())
            },
        )
        .unwrap()
    });
    let sha = request["file"]["image_sha256"].as_str().unwrap();
    let image = image::open(s.h.service.files().path(sha))
        .unwrap()
        .to_rgb8();
    assert_eq!((image.width(), image.height()), (1536, 1152));
    assert!(image.pixels().all(|p| p[0] == p[1] && p[1] == p[2]));
}

#[test]
fn va3a_c7c_findings_keep_ready_without_retry() {
    let s = with_photo();
    s.style(drawing("sideboard_front"));
    s.h.model.reply(Stage::Check, "check:1", json!({"faithful":false,"missing_parts":["the legs are thinner"],"extra_parts":[],"shape_differences":[]}));
    s.h.service.example_begin(s.front, s.containers[0]).unwrap();
    let row =
        s.h.service
            .example_finish(s.front, s.containers[0])
            .unwrap();
    assert_eq!(row.state, ExampleState::Ready);
    assert_eq!(row.reason.as_deref(), Some("the legs are thinner"));
    assert_eq!(s.h.ill.image.requests().len(), 1);
}

#[test]
fn va3a_c7d_style_failure_is_failed_without_check() {
    let s = with_photo();
    s.h.ill.image.fault(CallFailure {
        sent: true,
        status: Some(429),
        kind: FailureKind::Status,
        quota: true,
        text: "rate limited".into(),
        usage: None,
    });
    s.h.service.example_begin(s.front, s.containers[0]).unwrap();
    let row =
        s.h.service
            .example_finish(s.front, s.containers[0])
            .unwrap();
    assert_eq!(row.state, ExampleState::Failed, "{row:?}");
    assert_eq!(row.reason.as_deref(), Some("rate limited"));
    let stages: Vec<String> = s.h.query(|c| {
        let mut stmt = c
            .prepare("SELECT stage FROM research_calls WHERE run_id=?1")
            .unwrap();
        stmt.query_map([row.run_id.unwrap()], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    });
    assert_eq!(stages, vec!["style"]);
}

#[test]
fn va3a_c8a_refusals_create_failed_row_without_run() {
    for (no_key, expected) in [(true, "no_key"), (false, "day_limit")] {
        let s = with_photo();
        if no_key {
            s.h.app.secrets.set("research-model-key", "").unwrap();
        } else {
            let mut settings = test_settings();
            settings["max_cost_per_day"] = json!("0");
            save_research(&s.h.app.app.paths, settings);
        }
        let row = s.h.service.example_begin(s.front, s.containers[0]).unwrap();
        assert_eq!(row.state, ExampleState::Failed);
        assert_eq!(row.reason.as_deref(), Some(expected));
        assert!(setup_runs(&s).is_empty());
        let calls: i64 = s.h.query(|c| {
            c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
                .unwrap()
        });
        assert_eq!(calls, 0);
    }
}

#[test]
fn va3a_c10a_restart_marks_generating_interrupted() {
    let mut s = with_photo();
    assert_eq!(
        s.h.service
            .example_begin(s.front, s.containers[0])
            .unwrap()
            .state,
        ExampleState::Generating
    );
    s.h.restart();
    let row =
        s.h.service
            .example_get(s.front, s.containers[0])
            .unwrap()
            .unwrap();
    assert_eq!(row.state, ExampleState::Failed);
    assert_eq!(row.reason.as_deref(), Some("interrupted"));
}

#[test]
fn va3a_c10b_each_shot_keeps_its_own_example() {
    let s = with_photo();
    let first = ready(&s);
    let path = s.h.app.app.paths.root.join("example.png");
    TemplatesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
    )
    .container_example_set(s.containers[1], &path)
    .unwrap();
    s.style(drawing("sideboard_side"));
    s.check("check:1", "sideboard_front");
    s.h.service.example_begin(s.front, s.containers[1]).unwrap();
    let second =
        s.h.service
            .example_finish(s.front, s.containers[1])
            .unwrap();
    assert_eq!(
        s.h.service.example_get(s.front, s.containers[0]).unwrap(),
        Some(first)
    );
    assert_eq!(
        s.h.service.example_get(s.front, s.containers[1]).unwrap(),
        Some(second)
    );
}

#[test]
fn va3a_c10c_changes_do_not_remake_example() {
    let s = with_photo();
    let first = ready(&s);
    let path = s.h.app.app.paths.root.join("example.png");
    TemplatesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
    )
    .container_example_set(s.containers[0], &path)
    .unwrap();
    let guide = DimensionGuideService::new(s.h.app.store());
    let width = guide.get(crate::id2_runs::TYPE).unwrap().dimensions[0].id;
    let mut spec = psm_core::domain::dimension_guide::GuideLineSpec::extent(
        psm_core::domain::dimension_guide::LineSide::Bottom,
    );
    spec.distance = Some(0.5);
    guide.line_set(s.front, width, spec).unwrap();
    s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(
        s.h.service.example_get(s.front, s.containers[0]).unwrap(),
        Some(first)
    );
    assert_eq!(setup_runs(&s).len(), 1);
}

#[test]
fn va3a_c11a_setup_cost_counts_but_session_zero_is_not_listed() {
    let s = with_photo();
    let row = ready(&s);
    let cost: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT COALESCE(SUM(cost_micro_usd),0) FROM research_call_costs WHERE run_id=?1",
            [row.run_id.unwrap()],
            |r| r.get(0),
        )
        .unwrap()
    });
    let report = s.h.service.spending().unwrap();
    assert!(cost > 0);
    assert_eq!(report.today.total_micro_usd, cost);
    assert_eq!(report.month.total_micro_usd, cost);
    assert!(
        report
            .sessions
            .iter()
            .all(|session| session.session_id != Some(0))
    );
    // `day_limit_reached` counts them: a day cap equal to their cost is reached, one micro-dollar more is not.
    for (cap, expected) in [
        (cost, ExampleState::Failed),
        (cost + 1, ExampleState::Generating),
    ] {
        let mut settings = test_settings();
        settings["max_cost_per_day"] = json!(format!("{}.{:06}", cap / 1_000_000, cap % 1_000_000));
        save_research(&s.h.app.app.paths, settings);
        let next = s.h.service.example_begin(s.front, s.containers[0]).unwrap();
        assert_eq!(next.state, expected, "cap {cap}");
        if expected == ExampleState::Failed {
            assert_eq!(next.reason.as_deref(), Some("day_limit"));
        }
    }
}

fn sources_fixture() -> (Ill, Vec<(i64, String)>) {
    let s = with_photo();
    let png = drawing("sideboard_front");
    let sha = IllustrationFiles::new(&s.h.app.app.paths.root)
        .put_png(&png)
        .unwrap();
    let top = DimensionGuideService::new(s.h.app.store())
        .view_add(crate::id2_runs::TYPE, "Top", Some(s.containers[0]), None)
        .unwrap()
        .views
        .into_iter()
        .find(|v| v.name == "Top")
        .unwrap()
        .id;
    let mut ids = Vec::new();
    for n in 3..=6 {
        let sku = format!("SOURCE-{n}");
        let (item, session) =
            s.h.app
                .items()
                .create_local(&sku, "Piece", crate::id2_runs::TYPE, None)
                .unwrap();
        let view = if n == 5 { top } else { s.front };
        let illustration=s.h.query(|c| {
            c.execute("INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,run_id,drawing_sha,source,check_outcome,created_at) VALUES (?1,?2,1,NULL,?3,'styled','passed',?4)", rusqlite::params![session.session.id,item.id,sha,n*100]).unwrap();
            let drawing_id=c.last_insert_rowid();
            c.execute("INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,geometry,human_points,values_snapshot,changed_at) VALUES (?1,?2,?3,?4,1,'to_check','{}','{}','{}',?5)",rusqlite::params![session.session.id,item.id,view,drawing_id,n*100]).unwrap();
            c.last_insert_rowid()
        });
        ids.push((illustration, sku));
    }
    let reference = image::load_from_memory(&png).unwrap().to_rgba8();
    let webp = psm_research::illustrate::encode::webp_lossless(&reference);
    let kept = psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
        .put(&webp)
        .unwrap();
    s.h.query(|c| { c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)",rusqlite::params![s.front,kept]).unwrap(); });
    (s, ids)
}

#[test]
fn va3a_c9a_sources_reference_then_three_recent_pieces() {
    let (s, ids) = sources_fixture();
    let found =
        s.h.service
            .example_sources(crate::id2_runs::TYPE, Some(s.front), s.containers[0])
            .unwrap();
    assert_eq!(found.len(), 4);
    assert_eq!(found[0].kind, ExampleSource::Reference);
    assert_eq!(
        found[1..]
            .iter()
            .map(|x| x.sku.as_deref().unwrap())
            .collect::<Vec<_>>(),
        vec![ids[3].1.as_str(), ids[2].1.as_str(), ids[1].1.as_str()]
    );
    let new_view =
        s.h.service
            .example_sources(crate::id2_runs::TYPE, None, s.containers[0])
            .unwrap();
    assert_eq!(new_view.len(), 3);
    assert!(new_view.iter().all(|x| x.kind == ExampleSource::Piece));
}

#[test]
fn va3a_c9b_reuse_piece_is_free_and_keeps_sha() {
    let (s, ids) = sources_fixture();
    let source = ExampleSourceOption {
        kind: ExampleSource::Piece,
        illustration_id: Some(ids[3].0),
        sku: Some(ids[3].1.clone()),
        label: "latest".into(),
    };
    let (row, log) = logged(|| {
        s.h.service
            .example_use(s.front, s.containers[0], &source)
            .unwrap()
    });
    let line = format!(
        "view_setup.example view={} shot={} source=piece state=ready calls=0",
        s.front, s.containers[0]
    );
    assert!(log.contains(&line), "{log}");
    let stored: String=s.h.query(|c|c.query_row("SELECT drawing_sha FROM illustration_drawings d JOIN illustrations i ON i.drawing_id=d.id WHERE i.id=?1",[ids[3].0],|r|r.get(0)).unwrap());
    assert_eq!(row.state, ExampleState::Ready);
    assert_eq!(row.source, Some(ExampleSource::Piece));
    assert_eq!(row.drawing_sha.as_deref(), Some(stored.as_str()));
    assert!(setup_runs(&s).is_empty());
    let calls: i64 = s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    });
    assert_eq!(calls, 0);
}

// ── VA3b: carried from the VA3a review (master plan v4) and the canvas's file ─────────────────────

#[test]
fn va3b_carried2_a_refused_redraw_keeps_the_ready_example() {
    let s = with_photo();
    let kept = ready(&s);
    s.h.app.secrets.set("research-model-key", "").unwrap();
    let refused = s.h.service.example_begin(s.front, s.containers[0]).unwrap();
    assert_eq!(refused.state, ExampleState::Failed);
    assert_eq!(refused.reason.as_deref(), Some("no_key"));
    assert_eq!(
        s.h.service.example_get(s.front, s.containers[0]).unwrap(),
        Some(kept)
    );
}

#[test]
fn va3b_example_path_is_the_ready_drawings_file() {
    let s = with_photo();
    assert_eq!(
        s.h.service.example_path(s.front, s.containers[0]).unwrap(),
        None
    );
    let row = ready(&s);
    let path =
        s.h.service
            .example_path(s.front, s.containers[0])
            .unwrap()
            .unwrap();
    assert!(path.is_file(), "{path:?}");
    assert_eq!(
        path.file_name().unwrap().to_string_lossy(),
        format!("{}.png", row.drawing_sha.unwrap())
    );
    // Another shot of the same view has no example yet.
    assert_eq!(
        s.h.service.example_path(s.front, s.containers[1]).unwrap(),
        None
    );
}
