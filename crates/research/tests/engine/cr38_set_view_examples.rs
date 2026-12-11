use crate::id2_runs::{Ill, TYPE, W, drawing, ill};
use image::ImageEncoder;
use psm_core::{
    domain::dimension_guide::{
        DraftKind, ExampleSource, ExampleState, GuideLineSpec, LinePlacement, LineRule, LineSide,
        NewDraft, SetupEnd,
    },
    services::{
        dimension_guide::DimensionGuideService, template_rules::TemplateRulesService,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;

#[derive(Clone, Default)]
struct Lines(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let out = tracing::subscriber::with_default(subscriber, f);
    let bytes = lines.0.lock().unwrap().clone();
    (out, String::from_utf8(bytes).unwrap())
}

fn photo(s: &Ill, name: &str, colour: [u8; 3]) -> std::path::PathBuf {
    let path = s.h.app.app.paths.root.join(name);
    let rgb = image::RgbImage::from_pixel(640, 480, image::Rgb(colour));
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&rgb, 640, 480, image::ExtendedColorType::Rgb8)
        .unwrap();
    std::fs::write(&path, bytes).unwrap();
    path
}
fn templates(s: &Ill) -> TemplatesService<'_> {
    TemplatesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
    )
}
fn rules(s: &Ill) -> TemplateRulesService<'_> {
    TemplateRulesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
        Some("shopify"),
    )
}
fn original_photo(s: &Ill) {
    templates(s)
        .container_example_set(s.containers[0], &photo(s, "original.png", [40, 100, 160]))
        .unwrap();
}
fn set(s: &Ill) -> i64 {
    let template =
        s.h.app
            .store()
            .template_get(&psm_core::mechanisms::template::type_key(TYPE))
            .unwrap()
            .unwrap();
    rules(s)
        .rule_add(template.id)
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .max()
        .unwrap()
}
fn set_view(s: &Ill, set: i64, shot: i64) -> i64 {
    DimensionGuideService::new(s.h.app.store())
        .set_view_add(set, "flat front", Some(shot), None)
        .unwrap()
        .guide
        .views
        .into_iter()
        .find(|v| v.name == "flat front")
        .unwrap()
        .id
}
fn ready(s: &Ill, view: i64, shot: i64) -> psm_core::domain::dimension_guide::ViewExample {
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    assert_eq!(
        s.h.service.example_begin(view, shot).unwrap().state,
        ExampleState::Generating
    );
    s.h.service.example_finish(view, shot).unwrap()
}
fn file_of(s: &Ill, shot: i64) -> std::path::PathBuf {
    let template =
        s.h.app
            .store()
            .template_get(&psm_core::mechanisms::template::type_key(TYPE))
            .unwrap()
            .unwrap();
    let file = template
        .containers
        .iter()
        .find(|c| c.id == shot)
        .unwrap()
        .example_file
        .as_ref()
        .unwrap();
    s.h.app
        .app
        .paths
        .root
        .join("templates")
        .join(template.id.to_string())
        .join(file)
}
fn added(s: &Ill, set: i64, source: Option<&std::path::Path>) -> i64 {
    rules(s).rule_shot_add(set, source).unwrap()[0]
        .shots
        .iter()
        .find(|shot| shot.mark == psm_core::domain::template::ShotMark::Added)
        .unwrap()
        .container
        .id
}
fn width(s: &Ill) -> i64 {
    DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == W)
        .unwrap()
        .id
}
fn setup_count(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row(
            "SELECT count(*) FROM research_runs WHERE trigger='setup'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    })
}
fn with_line() -> (Ill, i64, i64) {
    let s = ill();
    original_photo(&s);
    let set = set(&s);
    let view = set_view(&s, set, s.containers[0]);
    ready(&s, view, s.containers[0]);
    DimensionGuideService::new(s.h.app.store())
        .set_line_set(
            set,
            view,
            width(&s),
            GuideLineSpec::extent(LineSide::Bottom),
        )
        .unwrap();
    (s, set, view)
}
fn sources(reference_view: Option<i64>) -> (Ill, i64, Vec<(i64, String)>, String) {
    let s = ill();
    original_photo(&s);
    let home = set(&s);
    let view = set_view(&s, home, s.containers[0]);
    let png = drawing("sideboard_front");
    let sha = psm_research::illustrator::files::IllustrationFiles::new(&s.h.app.app.paths.root)
        .put_png(&png)
        .unwrap();
    let mut ids = Vec::new();
    for (n, used_view) in [(3, view), (4, view), (5, s.front)] {
        let sku = format!("SOURCE-{n}");
        let (item, session) =
            s.h.app
                .items()
                .create_local(&sku, "Piece", TYPE, None)
                .unwrap();
        let id = s.h.query(|c| {
            c.execute("INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,run_id,drawing_sha,source,check_outcome,created_at) VALUES (?1,?2,1,NULL,?3,'styled','passed',?4)", rusqlite::params![session.session.id,item.id,sha,n*100]).unwrap();
            let drawing_id = c.last_insert_rowid();
            c.execute("INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,geometry,human_points,values_snapshot,changed_at) VALUES (?1,?2,?3,?4,1,'to_check','{}','{}','{}',?5)",rusqlite::params![session.session.id,item.id,used_view,drawing_id,n*100]).unwrap();
            c.last_insert_rowid()
        });
        ids.push((id, sku));
    }
    let reference = image::load_from_memory(&png).unwrap().to_rgba8();
    let webp = psm_research::illustrate::encode::webp_lossless(&reference);
    let kept = psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
        .put(&webp)
        .unwrap();
    if let Some(reference_view) = reference_view {
        s.h.query(|c| c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)", rusqlite::params![reference_view,kept]).unwrap());
    }
    (s, view, ids, sha)
}

#[test]
fn cr38_c1a_set_view_on_original_shot_makes_ready_style_example() {
    let s = ill();
    original_photo(&s);
    let set = set(&s);
    let view = set_view(&s, set, s.containers[0]);
    let (row, log) = logged(|| ready(&s, view, s.containers[0]));
    assert_eq!(
        (row.state, row.source),
        (ExampleState::Ready, Some(ExampleSource::Style))
    );
    assert_eq!(
        s.h.service.example_get(view, s.containers[0]).unwrap(),
        Some(row)
    );
    assert!(
        log.contains(&format!(
            "view_setup.example view={view} shot={} source=style state=ready calls=2",
            s.containers[0]
        )),
        "{log}"
    );
}
#[test]
fn cr38_c1b_set_added_shot_uses_its_photo() {
    let s = ill();
    let set = set(&s);
    let shot = added(&s, set, Some(&photo(&s, "added.png", [170, 20, 20])));
    let view = set_view(&s, set, shot);
    let (row, log) = logged(|| ready(&s, view, shot));
    assert_eq!(
        (row.state, row.source),
        (ExampleState::Ready, Some(ExampleSource::Style))
    );
    assert!(
        log.contains(&format!(
            "view_setup.example view={view} shot={shot} source=style state=ready calls=2"
        )),
        "{log}"
    );
}
#[test]
fn cr38_c1c_set_view_uses_own_photo_when_original_file_is_gone() {
    let s = ill();
    original_photo(&s);
    let set = set(&s);
    rules(&s)
        .rule_type_example_set(set, s.containers[0], &photo(&s, "own.png", [10, 10, 220]))
        .unwrap();
    let view = set_view(&s, set, s.containers[0]);
    std::fs::remove_file(file_of(&s, s.containers[0])).unwrap();
    assert_eq!(ready(&s, view, s.containers[0]).state, ExampleState::Ready);
}
#[test]
fn cr38_c1d_original_view_keeps_original_photo_when_set_file_is_gone() {
    let s = ill();
    original_photo(&s);
    let set = set(&s);
    rules(&s)
        .rule_type_example_set(set, s.containers[0], &photo(&s, "own.png", [10, 10, 220]))
        .unwrap();
    let own =
        s.h.app
            .store()
            .template_get(&psm_core::mechanisms::template::type_key(TYPE))
            .unwrap()
            .unwrap();
    let mut own_file = None;
    s.h.app
        .store()
        .transaction(&mut |tx| {
            let rule = tx
                .template_rules(own.id)?
                .into_iter()
                .find(|r| r.id == set)
                .unwrap();
            own_file = rule
                .changes
                .into_iter()
                .find(|c| c.container_id == s.containers[0])
                .unwrap()
                .example_file;
            Ok(())
        })
        .unwrap();
    std::fs::remove_file(
        s.h.app
            .app
            .paths
            .root
            .join("templates")
            .join(own.id.to_string())
            .join(own_file.unwrap()),
    )
    .unwrap();
    let (row, log) = logged(|| ready(&s, s.front, s.containers[0]));
    assert_eq!(row.state, ExampleState::Ready);
    assert!(
        log.contains(&format!(
            "view_setup.example view={} shot={} source=style state=ready calls=2",
            s.front, s.containers[0]
        )),
        "{log}"
    );
}
#[test]
fn cr38_c1e_original_view_can_use_a_set_added_shot() {
    let s = ill();
    let set = set(&s);
    let shot = added(&s, set, Some(&photo(&s, "added.png", [170, 20, 20])));
    DimensionGuideService::new(s.h.app.store())
        .view_update(s.front, "Front", Some(shot))
        .unwrap();
    assert_eq!(ready(&s, s.front, shot).state, ExampleState::Ready);
}
#[test]
fn cr38_c2a_shot_without_photo_refuses_without_side_effects() {
    let s = ill();
    let set = set(&s);
    let shot = added(&s, set, None);
    let view = set_view(&s, set, shot);
    assert_eq!(
        s.h.service
            .example_begin(view, shot)
            .unwrap_err()
            .to_string(),
        "invalid_value: the shot has no example photo"
    );
    assert_eq!(s.h.service.example_get(view, shot).unwrap(), None);
    let n: i64 = s.h.query(|c| {
        c.query_row("SELECT count(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    });
    assert_eq!(n, 0);
    assert_eq!(setup_count(&s), 0);
}
#[test]
fn cr38_c2b_unknown_view_keeps_the_no_photo_refusal() {
    let s = ill();
    original_photo(&s);
    let view = (1_i64 << 40) + 999;
    assert_eq!(
        s.h.service
            .example_begin(view, s.containers[0])
            .unwrap_err()
            .to_string(),
        "invalid_value: the shot has no example photo"
    );
    assert_eq!(
        s.h.service.example_get(view, s.containers[0]).unwrap(),
        None
    );
}
#[test]
fn cr38_c5a_home_set_guide_is_found_with_or_without_set_id() {
    let s = ill();
    let set = set(&s);
    let view = set_view(&s, set, s.containers[0]);
    let service = DimensionGuideService::new(s.h.app.store());
    let expected = service.set_get(TYPE, set).unwrap().guide;
    assert_eq!(service.view_guide(view, Some(set)).unwrap(), expected);
    assert_eq!(service.view_guide(view, None).unwrap(), expected);
    assert!(expected.views.iter().any(|v| v.id == view));
}
#[test]
fn cr38_c5b_other_set_cannot_read_the_set_view() {
    let s = ill();
    let home = set(&s);
    let other = set(&s);
    let view = set_view(&s, home, s.containers[0]);
    assert_eq!(
        DimensionGuideService::new(s.h.app.store())
            .view_guide(view, Some(other))
            .unwrap_err()
            .to_string(),
        "not_found: view"
    );
}
#[test]
fn cr38_c5c_original_view_resolves_in_original_and_set() {
    let s = ill();
    let set = set(&s);
    let service = DimensionGuideService::new(s.h.app.store());
    assert_eq!(
        service.view_guide(s.front, None).unwrap(),
        service.get(TYPE).unwrap()
    );
    assert_eq!(
        service.view_guide(s.front, Some(set)).unwrap(),
        service.set_get(TYPE, set).unwrap().guide
    );
}
#[test]
fn cr38_c3a_set_example_shows_its_width_rule_on_bottom_edge() {
    let (s, set, view) = with_line();
    let lines = s.h.service.lines_on_example(view, Some(set)).unwrap();
    let line = lines
        .iter()
        .find(|line| line.dimension_id == width(&s))
        .unwrap();
    assert_eq!(line.origin, "rule");
    let ends = line.ends.as_ref().unwrap();
    assert!(
        (ends.a.y - ends.b.y).abs() < 0.001 && ends.b.x > ends.a.x + 0.8,
        "{ends:?}"
    );
}
#[test]
fn cr38_c3b_set_example_renders_as_published() {
    let (s, set, view) = with_line();
    assert!(
        s.h.service
            .example_render(view, Some(set), None)
            .unwrap()
            .exists()
    );
    let labels = s.h.service.published_labels(view, Some(set)).unwrap();
    assert!(labels.iter().any(|(name, _)| name == "Width"), "{labels:?}");
}
#[test]
fn cr38_c3c_set_example_selects_extent_rule_and_empty_try_candidates() {
    let (s, set, view) = with_line();
    let ends =
        s.h.service
            .lines_on_example(view, Some(set))
            .unwrap()
            .into_iter()
            .find(|line| line.dimension_id == width(&s))
            .unwrap()
            .ends
            .unwrap();
    let outer = psm_research::illustrator::setup::RuleDraft {
        a: ends.a,
        b: ends.b,
        kind: "single".into(),
        placement: LinePlacement::Outside,
        side: LineSide::Bottom,
        part: None,
        dimension_name: None,
    };
    assert!(matches!(
        s.h.service.rule_for(view, Some(set), &outer).unwrap().rule,
        LineRule::Extent
    ));
    assert!(
        s.h.service
            .try_candidates(view, Some(set))
            .unwrap()
            .is_empty()
    );
}
#[test]
fn cr38_c3d_home_set_is_default_and_other_set_is_refused() {
    let (s, home, view) = with_line();
    let other = set(&s);
    assert_eq!(
        s.h.service.lines_on_example(view, None).unwrap(),
        s.h.service.lines_on_example(view, Some(home)).unwrap()
    );
    assert!(matches!(
        s.h.service.lines_on_example(view, Some(other)),
        Err(psm_core::Error::NotFound(_))
    ));
}
#[test]
fn cr38_c4a_set_view_offers_reference_and_three_recent_pieces() {
    let (s, view, ids, _) = sources(None);
    let png = drawing("sideboard_front");
    let reference = image::load_from_memory(&png).unwrap().to_rgba8();
    let kept = psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
        .put(&psm_research::illustrate::encode::webp_lossless(&reference))
        .unwrap();
    s.h.query(|c| c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)", rusqlite::params![view,kept]).unwrap());
    let found =
        s.h.service
            .example_sources(TYPE, Some(view), s.containers[0])
            .unwrap();
    assert_eq!(found.len(), 4);
    assert_eq!(found[0].kind, ExampleSource::Reference);
    assert_eq!(
        found[1..]
            .iter()
            .map(|x| x.sku.as_deref().unwrap())
            .collect::<Vec<_>>(),
        vec![ids[2].1.as_str(), ids[1].1.as_str(), ids[0].1.as_str()]
    );
}
#[test]
fn cr38_c4b_use_a_piece_drawing_in_set_is_free() {
    let (s, view, ids, sha) = sources(None);
    let option =
        s.h.service
            .example_sources(TYPE, Some(view), s.containers[0])
            .unwrap()
            .into_iter()
            .find(|x| x.illustration_id == Some(ids[1].0))
            .unwrap();
    let (row, log) = logged(|| {
        s.h.service
            .example_use(view, s.containers[0], &option)
            .unwrap()
    });
    assert_eq!(
        (row.state, row.source, row.drawing_sha),
        (ExampleState::Ready, Some(ExampleSource::Piece), Some(sha))
    );
    let calls: i64 = s.h.query(|c| {
        c.query_row("SELECT count(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    });
    assert_eq!(calls, 0);
    assert_eq!(setup_count(&s), 0);
    assert!(
        log.contains(&format!(
            "view_setup.example view={view} shot={} source=piece state=ready calls=0",
            s.containers[0]
        )),
        "{log}"
    );
}
#[test]
fn cr38_c4c_other_views_reference_is_not_offered() {
    let (s, view, _, _) = sources(None);
    s.h.query(|c| c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,'sha','{}',1)", [s.front]).unwrap());
    let found =
        s.h.service
            .example_sources(TYPE, Some(view), s.containers[0])
            .unwrap();
    assert_eq!(found.len(), 3);
    assert!(found.iter().all(|o| o.kind == ExampleSource::Piece));
}
#[test]
fn cr38_c5d_confirmed_drawn_line_stays_in_its_set_guide() {
    let (s, home, view) = with_line();
    let service = DimensionGuideService::new(s.h.app.store());
    let existing = service
        .view_guide(view, Some(home))
        .unwrap()
        .lines
        .into_iter()
        .find(|line| line.view_id == view && line.dimension_id == width(&s))
        .unwrap();
    let a = SetupEnd {
        x: 0.1,
        y: 0.9,
        words: None,
    };
    let b = SetupEnd {
        x: 0.9,
        y: 0.9,
        words: None,
    };
    let draft = service
        .draft_add(NewDraft {
            view_id: view,
            set_id: Some(home),
            line_id: Some(existing.id),
            dimension_id: Some(width(&s)),
            sum_of: vec![],
            kind: DraftKind::Single,
            placement: LinePlacement::Outside,
            side: LineSide::Bottom,
            beside: false,
            a: a.clone(),
            b: b.clone(),
            part: None,
        })
        .unwrap();
    let guide = service.view_guide(view, Some(home)).unwrap();
    assert!(guide.views.iter().any(|v| v.id == view));
    let spec =
        s.h.service
            .rule_for(
                view,
                Some(home),
                &psm_research::illustrator::setup::RuleDraft {
                    a,
                    b,
                    kind: "single".into(),
                    placement: LinePlacement::Outside,
                    side: LineSide::Bottom,
                    part: None,
                    dimension_name: Some("Width".into()),
                },
            )
            .unwrap();
    service.draft_confirm(draft.id, spec).unwrap();
    assert!(
        service
            .set_get(TYPE, home)
            .unwrap()
            .guide
            .lines
            .iter()
            .any(|line| line.view_id == view && line.dimension_id == width(&s))
    );
    assert!(
        !service
            .get(TYPE)
            .unwrap()
            .lines
            .iter()
            .any(|line| line.view_id == view)
    );
}
