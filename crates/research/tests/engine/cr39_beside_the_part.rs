//! CR39: a guide line can land beside the measured part of each drawing.
use crate::{
    cr34_lengths::{dimension_of, guides, put_json},
    cr34_parts::{all_calls, line_of, value_event},
    id2_runs::{H, Ill, TYPE, W, ill, png},
};
use image::{Rgb, RgbImage};
use psm_core::domain::{dimension_guide::GuideLineSpec, illustration::IllustrationState};
use psm_research::{
    illustrate::{cutout::FakeCutout, layer::DrawnLine, lines::Side, mask::Mask},
    illustrator::place,
};
use serde_json::{Value as Json, json};

/// UCc re-derivation (CS.3): the bench as delivered is cropped to its silhouette (x 40–359 of 400)
/// with a border of 4 % of 320 = 13 px each side: its left edge at x 13 (was 40), its right edge
/// at 332 (was 359), the drawing 346 px wide (was 400).
const LEFT_X: f64 = 13.0;
const RIGHT_X: f64 = 332.0;
const DELIVERED_W: f64 = 346.0;
fn bench(left: bool) -> (RgbImage, Mask) {
    let mut image = RgbImage::from_pixel(400, 300, Rgb([255, 255, 255]));
    let mut mask = Mask::new(400, 300);
    for y in 40..=259 {
        for x in 40..=359 {
            let xx = if left { x } else { 399 - x };
            if xx <= 139 || (y >= 160 && xx >= 140) {
                image.put_pixel(x, y, Rgb([0, 0, 0]));
                mask.set(x, y, true);
            }
        }
    }
    (image, mask)
}
fn set(s: &Ill, key: &str, value: Json) {
    guides(s)
        .line_set(
            s.front,
            dimension_of(s, key),
            serde_json::from_value(value).unwrap(),
        )
        .unwrap();
}
fn beside_height(s: &Ill) {
    set(
        s,
        H,
        json!({"rule":"extent","side":"right","row":0,"beside":true}),
    );
}
fn drawn_bench(left: bool, beside: bool) -> Ill {
    let s = ill();
    if beside {
        beside_height(&s);
    }
    let (image, mask) = bench(left);
    s.h.ill.cutout.set(FakeCutout::new(mask));
    s.style(png(&image));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    s
}
fn geometry(s: &Ill) -> Json {
    serde_json::from_str(&s.view(s.front).geometry).unwrap()
}
fn drawn(s: &Ill) -> Vec<DrawnLine> {
    let guide = guides(s).get(TYPE).unwrap();
    let row = s.view(s.front);
    place::drawn_view(
        &guide,
        &place::view_lines(&guide, s.front),
        &serde_json::from_str(&row.geometry).unwrap(),
        &serde_json::from_str(&row.values_snapshot).unwrap(),
        &json!({W:{"CENTIMETERS":100,"INCHES":254},H:{"CENTIMETERS":100,"INCHES":254}}),
    )
}
fn height(s: &Ill) -> DrawnLine {
    let id = line_of(s, H).to_string();
    drawn(s)
        .into_iter()
        .find(|line| line.spec.id == id)
        .unwrap()
}
fn width(s: &Ill) -> DrawnLine {
    let id = line_of(s, W).to_string();
    drawn(s)
        .into_iter()
        .find(|line| line.spec.id == id)
        .unwrap()
}
#[test]
fn cr39_c4a_height_beside_cabinet_on_either_side() {
    for (left, side, x) in [(true, Side::Left, LEFT_X), (false, Side::Right, RIGHT_X)] {
        let s = drawn_bench(left, true);
        assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
        let entry = &geometry(&s)[line_of(&s, H).to_string()];
        assert_eq!(entry["side"], json!(if left { "left" } else { "right" }));
        assert_eq!(entry["a"][0], json!(x));
        assert_eq!(entry["b"][0], json!(x));
        assert_eq!(height(&s).spec.side, side);
    }
}
#[test]
fn cr39_c4b_row_follows_landed_side() {
    let s = ill();
    beside_height(&s);
    set(&s, W, json!({"rule":"extent","side":"left","row":0}));
    let (image, mask) = bench(true);
    s.h.ill.cutout.set(FakeCutout::new(mask));
    s.style(png(&image));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!((width(&s).spec.side, width(&s).spec.row), (Side::Left, 0));
    assert_eq!(
        (height(&s).spec.side, height(&s).spec.row),
        (Side::Left, 1),
        "{:?}",
        drawn(&s)
    );
}
#[test]
fn cr39_c4c_fixed_line_keeps_old_geometry_and_rows() {
    let s = drawn_bench(true, false);
    let g = geometry(&s);
    assert!(
        g.as_object()
            .unwrap()
            .values()
            .all(|e| e.get("side").is_none())
    );
    assert_eq!(g[line_of(&s, H).to_string()]["a"][0], json!(RIGHT_X));
    assert_eq!((width(&s).spec.row, height(&s).spec.row), (0, 0));
}
#[test]
fn cr39_c5a_recompose_keeps_landed_side() {
    let s = drawn_bench(true, true);
    let before = s.view(s.front);
    let calls = all_calls(&s);
    let runs = s.runs().len();
    put_json(&s, H, json!({"value":"81","unit":"CENTIMETERS"}));
    value_event(&s);
    let after = s.view(s.front);
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert_eq!(after.state, IllustrationState::ToCheck);
    assert_ne!(after.webp_sha, before.webp_sha);
    assert_eq!(
        geometry(&s)[line_of(&s, H).to_string()]["side"],
        json!("left")
    );
    assert_eq!(height(&s).spec.side, Side::Left);
}
#[test]
fn cr39_c5b_human_points_override_reach() {
    let s = drawn_bench(true, true);
    let calls = all_calls(&s);
    let runs = s.runs().len();
    s.h.service
        .illustration_points_set(
            s.view(s.front).id,
            line_of(&s, H),
            None,
            (0.85, 0.2),
            (0.85, 0.85),
        )
        .unwrap();
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    let entry = &geometry(&s)[line_of(&s, H).to_string()];
    assert_eq!(entry["origin"], json!("human"));
    assert_eq!(entry["side"], json!("right"));
    assert_eq!(height(&s).spec.side, Side::Right);
}
#[test]
fn cr39_c5c_parts_question_uses_fallback() {
    let s = crate::cr34_parts::tables_undrawn(
        json!(["50", "50"]),
        false,
        Some(crate::cr34_parts::parts(2)),
    );
    set(
        &s,
        crate::cr34_parts::MX,
        json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0,"beside":true}),
    );
    s.styled(1, crate::cr34_parts::DRAWING);
    s.draw();
    let request =
        s.h.model
            .requests()
            .into_iter()
            .find(|r| r.stage == Some(psm_research::domain::Stage::Spots))
            .unwrap();
    assert!(
        request.input.to_string().contains("along the top"),
        "{}",
        request.input
    );
    assert!(
        !geometry(&s)[line_of(&s, crate::cr34_parts::MX).to_string()]["parts"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

fn publish(s: &Ill) {
    let (session, now) = (s.h.session_id, s.h.now());
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2,published_seq=change_seq WHERE id=?1",
            rusqlite::params![session, now],
        )
        .unwrap()
    });
}
fn switch(s: &Ill, beside: bool) -> String {
    set(
        s,
        H,
        if beside {
            json!({"rule":"extent","side":"right","row":0,"beside":true})
        } else {
            json!({"rule":"extent","side":"right","row":0})
        },
    );
    s.h.service.illustrator_noted(s.h.session_id);
    crate::cr34_parts::logged(|| s.h.tick(1_100))
}
pub(crate) fn ready_example(s: &Ill, mask: &Mask) {
    use image::ImageEncoder;
    use psm_research::illustrator::files::GuideFiles;
    let image = image::RgbaImage::from_fn(mask.width, mask.height, |x, y| {
        if mask.get(x, y) {
            image::Rgba([0, 0, 0, 255])
        } else {
            image::Rgba([0, 0, 0, 0])
        }
    });
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &image,
            mask.width,
            mask.height,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    let sha = GuideFiles::new(&s.h.app.app.paths.root)
        .put_png(&bytes)
        .unwrap();
    s.h.query(|c| c.execute("INSERT INTO dimension_view_examples(view_id,container_id,state,drawing_sha,source,updated_at) VALUES (?1,?2,'ready',?3,'style',1)",
        rusqlite::params![s.front,s.containers[0],sha]).unwrap());
}
#[test]
fn cr39_c6a_switch_on_unpublished_recomposes_without_call() {
    let s = drawn_bench(true, false);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    let calls = all_calls(&s);
    let runs = s.runs().len();
    let log = switch(&s, true);
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert!(
        log.contains("illustrator.redrawn")
            && log.contains("reason=lines")
            && log.contains("calls=0"),
        "{log}"
    );
    assert_eq!(
        geometry(&s)[line_of(&s, H).to_string()]["side"],
        json!("left")
    );
    assert_eq!(
        geometry(&s)[line_of(&s, H).to_string()]["a"][0],
        json!(LEFT_X)
    );
    assert!(s.view(s.front).approved);
}
#[test]
fn cr39_c6b_switch_off_restores_fallback() {
    let s = drawn_bench(true, false);
    switch(&s, true);
    switch(&s, false);
    let entry = &geometry(&s)[line_of(&s, H).to_string()];
    assert!(entry.get("side").is_none());
    assert_eq!(entry["a"][0], json!(RIGHT_X));
    assert_eq!(height(&s).spec.side, Side::Right);
}
#[test]
fn cr39_c7a_published_switch_is_untouched() {
    use psm_core::events::AppEvent;
    let s = drawn_bench(true, false);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    publish(&s);
    let before = s.view(s.front);
    let seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq;
    let events = s.h.app.events.0.lock().unwrap().len();
    let calls = all_calls(&s);
    let runs = s.runs().len();
    switch(&s, true);
    let after = s.view(s.front);
    assert_eq!(
        (after.webp_sha, after.geometry),
        (before.webp_sha, before.geometry)
    );
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    let current =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .change_seq;
    assert_eq!(current, seq);
    assert!(!s.h.app.events.0.lock().unwrap()[events..].iter().any(
        |e| matches!(e,AppEvent::IllustrationsChanged {session_id} if *session_id==s.h.session_id)
    ));
}
#[test]
fn cr39_c7b_next_value_change_draws_published_switch() {
    let s = drawn_bench(true, false);
    publish(&s);
    switch(&s, true);
    let before = s.view(s.front);
    let calls = all_calls(&s);
    put_json(&s, H, json!({"value":"81","unit":"CENTIMETERS"}));
    value_event(&s);
    assert_ne!(s.view(s.front).webp_sha, before.webp_sha);
    assert_eq!(
        geometry(&s)[line_of(&s, H).to_string()]["side"],
        json!("left")
    );
    assert_eq!(height(&s).spec.side, Side::Left);
    assert_eq!(all_calls(&s), calls);
}
#[test]
fn cr39_c7c_published_switch_with_distance_is_untouched() {
    // DS7 re-derivation (MC-DI11 "Published sessions"): a guide change alone does nothing to a
    // published session. The old outcome was a recomposition, because the line's distance changed
    // with the switch.
    let s = drawn_bench(true, false);
    publish(&s);
    let before = s.view(s.front);
    let calls = all_calls(&s);
    set(
        &s,
        H,
        json!({"rule":"extent","side":"right","row":0,"beside":true,"distance":1}),
    );
    s.h.service.illustrator_noted(s.h.session_id);
    let log = crate::cr34_parts::logged(|| s.h.tick(1_100));
    let after = s.view(s.front);
    assert_eq!(
        (after.webp_sha, after.geometry, after.sheet_key),
        (before.webp_sha, before.geometry, before.sheet_key)
    );
    assert!(!log.contains("illustrator.redrawn"), "{log}");
    assert_eq!(all_calls(&s), calls);
}
#[test]
fn cr39_c9a_example_line_lands_beside_cabinet() {
    let s = ill();
    ready_example(&s, &bench(true).1);
    beside_height(&s);
    let lines = s.h.service.lines_on_example(s.front, None).unwrap();
    let h = lines.iter().find(|l| l.line_id == line_of(&s, H)).unwrap();
    let w = lines.iter().find(|l| l.line_id == line_of(&s, W)).unwrap();
    assert_eq!(h.side, Side::Left);
    assert_eq!(
        (h.ends.as_ref().unwrap().a.x, h.ends.as_ref().unwrap().b.x),
        (40.0 / 400.0, 40.0 / 400.0)
    );
    assert_eq!(w.side, Side::Bottom);
}
#[test]
fn cr39_c9b_example_dead_zone_uses_fallback() {
    let s = ill();
    ready_example(&s, &crate::id2_runs::silhouette("sideboard_front"));
    beside_height(&s);
    let h =
        s.h.service
            .lines_on_example(s.front, None)
            .unwrap()
            .into_iter()
            .find(|l| l.line_id == line_of(&s, H))
            .unwrap();
    let bbox = crate::id2_runs::silhouette("sideboard_front")
        .bbox()
        .unwrap();
    assert_eq!(h.side, Side::Right);
    assert_eq!(
        h.ends.unwrap().a.x,
        bbox.x1 as f64 / crate::id2_runs::silhouette("sideboard_front").width as f64
    );
}
#[test]
fn cr39_c9c_as_published_uses_landed_side() {
    let s = ill();
    ready_example(&s, &bench(true).1);
    beside_height(&s);
    let lines =
        s.h.service
            .published_drawn(s.front, None, 400, 300, None)
            .unwrap();
    let h = lines
        .iter()
        .find(|l| l.spec.id == line_of(&s, H).to_string())
        .unwrap();
    let w = lines
        .iter()
        .find(|l| l.spec.id == line_of(&s, W).to_string())
        .unwrap();
    assert_eq!((h.spec.side, h.spec.moved), (Side::Left, true));
    assert_eq!((w.spec.side, w.spec.moved), (Side::Bottom, false));
}
#[test]
fn cr39_c9d_try_on_lands_on_recent_piece() {
    let s = drawn_bench(true, true);
    let result =
        s.h.service
            .try_on(s.front, None, &[s.view(s.front).id])
            .unwrap();
    let h = result[0]
        .lines
        .iter()
        .find(|l| l.line_id == line_of(&s, H))
        .unwrap();
    assert!(h.found);
    assert_eq!(h.a.as_ref().unwrap().x, LEFT_X / DELIVERED_W);
}

fn example_fixture() -> (Ill, i64) {
    use psm_research::domain::Stage;
    let (s, line) = crate::va5a_example_call::fixture(true, false);
    let reply: Json = serde_json::from_slice(&crate::id2_runs::fx(
        "responses/example/table_main__table_extended.json",
    ))
    .unwrap();
    s.h.model
        .reply(Stage::Example, "example", reply["answer"].clone());
    s.cut("table_extended");
    s.style(crate::id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    s.shoot(1, "table_extended");
    s.draw();
    (s, line)
}
fn example_calls(s: &Ill) -> usize {
    s.h.model
        .requests()
        .iter()
        .filter(|r| r.stage == Some(psm_research::domain::Stage::Example))
        .count()
}
#[test]
fn cr39_c6d_example_ends_change_asks_again() {
    use psm_research::domain::Stage;
    let (s, line) = example_fixture();
    let calls = example_calls(&s);
    let runs = s.runs().len();
    let mut spec = guides(&s)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .unwrap()
        .spec;
    spec.ends.as_mut().unwrap().a.x = 0.25;
    let reply: Json = serde_json::from_slice(&crate::id2_runs::fx(
        "responses/example/table_main__table_extended.json",
    ))
    .unwrap();
    s.h.model
        .reply(Stage::Example, "example", reply["answer"].clone());
    guides(&s)
        .line_set(s.front, dimension_of(&s, "ill.leg_gap"), spec)
        .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    for _ in 0..10 {
        s.h.tick(1_100);
        if s.runs().len() > runs {
            break;
        }
    }
    assert_eq!(example_calls(&s), calls + 1);
    assert_eq!(s.runs().len(), runs + 1);
}
fn rule_set(s: &Ill) -> i64 {
    use psm_core::services::template_rules::TemplateRulesService;
    let template =
        s.h.app
            .store()
            .template_get(&psm_core::mechanisms::template::type_key(TYPE))
            .unwrap()
            .unwrap();
    TemplateRulesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &psm_infra::imaging::ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
        Some("shopify"),
    )
    .rule_add(template.id)
    .unwrap()
    .into_iter()
    .map(|r| r.id)
    .max()
    .unwrap()
}
#[test]
fn cr39_c8a_set_override_stores_beside_and_marks_changed() {
    use psm_core::domain::dimension_guide::{GuideEntity, GuideMark};
    let s = ill();
    let set = rule_set(&s);
    let g = guides(&s);
    let spec: GuideLineSpec =
        serde_json::from_value(json!({"rule":"extent","side":"right","row":0,"beside":true}))
            .unwrap();
    g.set_line_set(set, s.front, dimension_of(&s, H), spec)
        .unwrap();
    let chosen = g.set_get(TYPE, set).unwrap();
    assert!(
        chosen
            .guide
            .lines
            .iter()
            .find(|l| l.id == line_of(&s, H))
            .unwrap()
            .spec
            .beside
    );
    assert!(
        chosen
            .marks
            .contains(&(GuideEntity::Line, line_of(&s, H), GuideMark::Changed))
    );
    assert!(
        !g.get(TYPE)
            .unwrap()
            .lines
            .iter()
            .find(|l| l.id == line_of(&s, H))
            .unwrap()
            .spec
            .beside
    );
}
#[test]
fn cr39_c8b_set_view_example_lands_on_its_bench() {
    let s = ill();
    let set = rule_set(&s);
    let g = guides(&s);
    let view = g
        .set_view_add(set, "flat front", Some(s.containers[0]), None)
        .unwrap()
        .guide
        .views
        .into_iter()
        .find(|v| v.name == "flat front")
        .unwrap()
        .id;
    let spec: GuideLineSpec =
        serde_json::from_value(json!({"rule":"extent","side":"right","row":0,"beside":true}))
            .unwrap();
    g.set_line_set(set, view, dimension_of(&s, H), spec)
        .unwrap();
    // The set view's own ready example is a transparent drawing of the cabinet-left bench.
    let mask = bench(true).1;
    use image::ImageEncoder;
    use psm_research::illustrator::files::GuideFiles;
    let image = image::RgbaImage::from_fn(mask.width, mask.height, |x, y| {
        if mask.get(x, y) {
            image::Rgba([0, 0, 0, 255])
        } else {
            image::Rgba([0, 0, 0, 0])
        }
    });
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &image,
            mask.width,
            mask.height,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    let sha = GuideFiles::new(&s.h.app.app.paths.root)
        .put_png(&bytes)
        .unwrap();
    s.h.query(|c|c.execute("INSERT INTO dimension_view_examples(view_id,container_id,state,drawing_sha,source,updated_at) VALUES (?1,?2,'ready',?3,'style',1)",rusqlite::params![view,s.containers[0],sha]).unwrap());
    let lines = s.h.service.lines_on_example(view, Some(set)).unwrap();
    let h = lines
        .iter()
        .find(|l| l.dimension_id == dimension_of(&s, H))
        .unwrap();
    assert_eq!(h.side, Side::Left);
    assert_eq!(h.ends.as_ref().unwrap().a.x, 40.0 / 400.0);
    assert_eq!(h.origin, "rule");
}

#[test]
fn cr39_c6c_example_side_switch_without_reask_on_valid_outside_line() {
    use psm_research::domain::Stage;
    let (s, line) = crate::va5a_example_call::fixture(true, false);
    let mut spec = guides(&s)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .unwrap()
        .spec;
    spec.placement = Some(psm_core::domain::dimension_guide::LinePlacement::Outside);
    spec.side = psm_core::domain::dimension_guide::LineSide::Top;
    guides(&s)
        .line_set(s.front, dimension_of(&s, "ill.leg_gap"), spec.clone())
        .unwrap();
    let reply: Json = serde_json::from_slice(&crate::id2_runs::fx(
        "responses/example/table_main__table_extended.json",
    ))
    .unwrap();
    s.h.model
        .reply(Stage::Example, "example", reply["answer"].clone());
    s.cut("table_extended");
    s.style(crate::id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    s.shoot(1, "table_extended");
    s.draw();
    let calls = example_calls(&s);
    let runs = s.runs().len();
    spec.beside = true;
    guides(&s)
        .line_set(s.front, dimension_of(&s, "ill.leg_gap"), spec.clone())
        .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    let log = crate::cr34_parts::logged(|| s.h.tick(1_100));
    assert_eq!(example_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert!(
        log.contains("reason=lines") && log.contains("calls=0"),
        "{log}"
    );
    spec.beside = false;
    guides(&s)
        .line_set(s.front, dimension_of(&s, "ill.leg_gap"), spec.clone())
        .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    let log = crate::cr34_parts::logged(|| s.h.tick(1_100));
    assert_eq!(example_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert!(
        log.contains("reason=lines") && log.contains("calls=0"),
        "{log}"
    );
    // A fixed side change (Top → Bottom, on a free row) asks nothing either (XC.4 ignores where a line is drawn).
    spec.side = psm_core::domain::dimension_guide::LineSide::Bottom;
    spec.row = 5;
    guides(&s)
        .line_set(s.front, dimension_of(&s, "ill.leg_gap"), spec)
        .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    let log = crate::cr34_parts::logged(|| s.h.tick(1_100));
    assert_eq!(example_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert!(
        log.contains("reason=lines") && log.contains("calls=0"),
        "{log}"
    );
}

// ── C10: the setup agent and the drafts (BE9) ───────────────────────────────────────────────────────────

/// UCc re-derivation (MV.5): the text gains the three sentences on width, seat depth and parts.
const SETUP_TEXT: &str = "Identify the drawn measurement line. Give one proposal, one question, or say you cannot tell. Use only the supplied fields and answer the strict schema. Set beside to true when the line measures one part of the piece that stands away from the piece's middle (its ends lie on that part, for example the height of a cabinet at one end of a bench) or when the person's words name a part (\"the cabinet\", \"the drawer unit\"), and then say in the sentence that the line will stand beside that part on each piece, whichever side it is on; otherwise false. For a chair's or a seat's overall width, propose the extent rule (outermost left to outermost right of the silhouette). For a seat depth, name both ends: \"front edge of the seat\" and \"where the seat meets the backrest\". For repeated parts, name the parts themselves (for an extending table \"leaf\"), never the field.";

fn beside_answer(mode: &str) -> Json {
    let mut answer = crate::va4a_setup_call::answer();
    answer["beside"] = json!(true);
    answer["mode"] = json!(mode);
    answer
}

/// The Original guide's spec of Front's line measuring `key`.
fn spec_of(s: &Ill, key: &str) -> GuideLineSpec {
    let line = line_of(s, key);
    guides(s)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .unwrap()
        .spec
}

fn setup_end(x: f64, y: f64) -> psm_core::domain::dimension_guide::SetupEnd {
    psm_core::domain::dimension_guide::SetupEnd { x, y, words: None }
}

/// C10(c)–(e)'s line: the va4a draft measuring Leg gap, drawn Outside, Beside on, confirmed by the rule RC gives.
fn confirmed_beside(s: &Ill, id: i64) -> GuideLineSpec {
    use psm_core::domain::dimension_guide::{DraftPatch, LinePlacement, LineSide};
    let leg = dimension_of(s, crate::va4a_setup_call::LEG);
    let draft = guides(s)
        .draft_update(
            id,
            DraftPatch {
                dimension_id: Some(Some(leg)),
                placement: Some(LinePlacement::Outside),
                beside: Some(true),
                ..DraftPatch::default()
            },
        )
        .unwrap();
    let rule =
        s.h.service
            .rule_for(
                s.front,
                None,
                &psm_research::illustrator::setup::RuleDraft {
                    a: draft.a.clone(),
                    b: draft.b.clone(),
                    kind: "single".into(),
                    placement: LinePlacement::Outside,
                    side: LineSide::Bottom,
                    part: None,
                    dimension_name: Some("Leg gap".into()),
                },
            )
            .unwrap();
    guides(s).draft_confirm(id, rule).unwrap();
    spec_of(s, crate::va4a_setup_call::LEG)
}

#[test]
fn cr39_c10a_schema_and_instruction() {
    use psm_research::illustrator::setup::{SETUP_INSTRUCTION, setup_schema};
    let schema = setup_schema();
    assert_eq!(schema["properties"]["beside"], json!({"type":"boolean"}));
    assert!(
        schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("beside"))
    );
    assert_eq!(schema["additionalProperties"], json!(false));
    assert_eq!(SETUP_INSTRUCTION, SETUP_TEXT);
    let (s, id) = crate::va4a_setup_call::fixture();
    crate::va4a_setup_call::run(&s, id, beside_answer("across"));
    assert_eq!(s.h.model.requests()[0].instructions, SETUP_TEXT);
}

#[test]
fn cr39_c10b_proposal_carries_beside_only_outside() {
    use psm_core::domain::dimension_guide::DraftState;
    let (s, id) = crate::va4a_setup_call::fixture();
    let outside = crate::va4a_setup_call::run(&s, id, beside_answer("outside"));
    assert_eq!(outside.state, DraftState::Proposed);
    assert!(outside.beside);
    assert!(outside.last_proposal.as_ref().unwrap().beside);
    assert!(guides(&s).draft_get(id).unwrap().beside);

    let (s, id) = crate::va4a_setup_call::fixture();
    let across = crate::va4a_setup_call::run(&s, id, beside_answer("across"));
    assert_eq!(across.state, DraftState::Proposed);
    assert!(!across.beside);

    let (s, id) = crate::va4a_setup_call::fixture();
    let plain = crate::va4a_setup_call::run(&s, id, crate::va4a_setup_call::answer());
    assert_eq!(plain.state, DraftState::Proposed);
    assert!(!plain.beside);
}

#[test]
fn cr39_c10c_draft_keeps_beside() {
    use psm_core::domain::dimension_guide::DraftPatch;
    let (s, id) = crate::va4a_setup_call::fixture();
    assert!(!guides(&s).draft_get(id).unwrap().beside);
    guides(&s)
        .draft_update(
            id,
            DraftPatch {
                beside: Some(true),
                ..DraftPatch::default()
            },
        )
        .unwrap();
    assert!(guides(&s).draft_get(id).unwrap().beside);
    let stored: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT beside FROM dimension_line_drafts WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(stored, 1);
}

#[test]
fn cr39_c10d_confirmation_keeps_beside_and_across_drops_it() {
    use psm_core::domain::dimension_guide::{
        DraftKind, DraftPatch, LinePlacement, LineSide, NewDraft,
    };
    let (s, id) = crate::va4a_setup_call::fixture();
    let spec = confirmed_beside(&s, id);
    assert!(spec.beside);
    assert_eq!(spec.side, LineSide::Bottom);
    // Width holds Bottom row 0 (id2_runs `ill_with`): the next free row of Bottom is 1.
    assert_eq!(spec_of(&s, W).side, LineSide::Bottom);
    assert_eq!(spec_of(&s, W).row, 0);
    assert_eq!(spec.row, 1);

    guides(&s)
        .dimension_add(TYPE, "ill.floor_clearance")
        .unwrap();
    let floor = dimension_of(&s, "ill.floor_clearance");
    let second = guides(&s)
        .draft_add(NewDraft {
            view_id: s.front,
            set_id: None,
            line_id: None,
            dimension_id: Some(floor),
            sum_of: vec![],
            kind: DraftKind::Single,
            placement: LinePlacement::Outside,
            side: LineSide::Right,
            beside: true,
            a: setup_end(0.5, 0.3),
            b: setup_end(0.5, 0.7),
            part: None,
        })
        .unwrap();
    assert!(second.beside);
    guides(&s)
        .draft_update(
            second.id,
            DraftPatch {
                placement: Some(LinePlacement::Across),
                ..DraftPatch::default()
            },
        )
        .unwrap();
    let rule =
        s.h.service
            .rule_for(
                s.front,
                None,
                &psm_research::illustrator::setup::RuleDraft {
                    a: setup_end(0.5, 0.3),
                    b: setup_end(0.5, 0.7),
                    kind: "single".into(),
                    placement: LinePlacement::Across,
                    side: LineSide::Right,
                    part: None,
                    dimension_name: Some("Floor clearance".into()),
                },
            )
            .unwrap();
    assert!(guides(&s).draft_confirm(second.id, rule).is_ok());
    let across = spec_of(&s, "ill.floor_clearance");
    assert!(!across.beside);
    assert_eq!(across.placement(), LinePlacement::Across);
    assert!(
        serde_json::to_value(&across)
            .unwrap()
            .get("beside")
            .is_none()
    );
}

#[test]
fn cr39_c10e_moving_the_ends_keeps_beside() {
    let (s, id) = crate::va4a_setup_call::fixture();
    let before = confirmed_beside(&s, id);
    let leg = dimension_of(&s, crate::va4a_setup_call::LEG);
    s.h.service
        .line_move(
            s.front,
            None,
            leg,
            setup_end(0.2, 0.68),
            setup_end(0.8, 0.68),
        )
        .unwrap();
    let moved = spec_of(&s, crate::va4a_setup_call::LEG);
    assert!(moved.beside);
    assert_eq!(moved.row, before.row);
    assert_ne!(moved, before);
}
