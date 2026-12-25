//! CR37: a piece's lines count only with a value, and optional lines may be left out.
use crate::{
    cr34_parts::{all_calls, logged, value_event},
    id2_runs::{self, H, Ill, W},
    va5a_example_call,
};
use psm_core::{
    domain::{
        attribute::{Provenance, Value},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::Stage,
    illustrator::{RunKind, place, trigger::job_of},
};
use serde_json::{Value as Json, json};

const LEG: &str = "ill.leg_gap";
fn recorded() -> Json {
    serde_json::from_slice(&id2_runs::fx(
        "responses/example/table_main__table_extended.json",
    ))
    .unwrap()
}
fn answer(s: &Ill, found: bool) {
    let mut a = recorded()["answer"].clone();
    a["lines"][2]["found"] = json!(found);
    s.h.model.reply(Stage::Example, "example", a);
}
fn legs(required: bool) -> (Ill, i64) {
    let (s, line) = va5a_example_call::fixture(true, false);
    let guide = DimensionGuideService::new(s.h.app.store());
    let dimension = guide
        .get(id2_runs::TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == LEG)
        .unwrap();
    guide
        .dimension_update(dimension.id, None, None, required)
        .unwrap();
    (s, line)
}
fn bare(required: bool) -> (Ill, i64) {
    let (s, line) = legs(required);
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![s.h.item_id, LEG],
        )
        .unwrap()
    });
    (s, line)
}
fn draw(s: &Ill) {
    s.cut("table_extended");
    s.style(id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    s.shoot(1, "table_extended");
    s.draw();
    assert!(!s.illustrations().is_empty());
}
fn put(s: &Ill, key: &str, cm: &str) {
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: key.into(),
        value: json!({"value":cm,"unit":"CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
}
fn marks(s: &Ill) -> Json {
    s.h.query(|c| place::stored_not_on_piece(c, s.h.session_id, s.front).unwrap())
}
fn calls(s: &Ill) -> Vec<String> {
    s.calls(s.runs().last().unwrap().id)
        .iter()
        .map(|c| c.0.clone())
        .collect()
}
fn example_calls(s: &Ill) -> usize {
    s.h.model
        .requests()
        .iter()
        .filter(|r| r.stage == Some(Stage::Example))
        .count()
}

#[test]
fn cr37_c2a_no_value_no_call_not_blocked() {
    let (s, _) = bare(false);
    draw(&s);
    let front = s.view(s.front);
    assert_eq!(calls(&s), ["style", "check"]);
    assert_eq!(example_calls(&s), 0);
    assert_eq!(
        (front.state, front.reason),
        (IllustrationState::ToCheck, None)
    );
    assert!(front.webp_sha.is_some());
    let drawn = drawn_ids(&s);
    assert!(drawn.contains(&line_of(&s, W).to_string()));
    assert!(drawn.contains(&line_of(&s, H).to_string()));
    assert!(!drawn.contains(&line_of(&s, LEG).to_string()));
}
#[test]
fn cr37_c2b_required_without_value_is_not_blocked() {
    let (s, _) = bare(true);
    draw(&s);
    assert_eq!(calls(&s), ["style", "check"]);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert!(!drawn_ids(&s).contains(&line_of(&s, LEG).to_string()));
}
#[test]
fn cr37_c3b_value_later_gets_one_place_run() {
    let (s, line) = bare(false);
    draw(&s);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    answer(&s, true);
    put(&s, LEG, "109");
    value_event(&s);
    assert_eq!(s.runs().len(), 2);
    assert_eq!(
        job_of(s.runs().last().unwrap()).unwrap().kind,
        RunKind::Place
    );
    assert_eq!(example_calls(&s), 1);
    let front = s.view(s.front);
    let geometry: Json = serde_json::from_str(&front.geometry).unwrap();
    assert_eq!(geometry[line.to_string()]["origin"], "model");
    assert_eq!(
        (front.state, front.approved),
        (IllustrationState::ToCheck, true)
    );
}
#[test]
fn cr37_c3c_not_found_asks_for_approval_again() {
    let (s, _) = bare(false);
    draw(&s);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    answer(&s, false);
    put(&s, LEG, "109");
    value_event(&s);
    let front = s.view(s.front);
    assert_eq!(s.runs().len(), 2);
    assert_eq!(
        job_of(s.runs().last().unwrap()).unwrap().kind,
        RunKind::Place
    );
    assert_eq!(example_calls(&s), 1);
    assert_eq!(
        (front.state, front.reason.as_deref(), front.approved),
        (
            IllustrationState::NeedsPoints,
            Some("Show where \"Leg gap\" goes"),
            false
        )
    );
}
#[test]
fn cr37_c5a_not_on_this_piece_recomposes_without_call() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    let before = (all_calls(&s), s.runs().len());
    let log = logged(|| {
        s.h.service
            .illustration_not_on_piece(front.id, line)
            .unwrap()
    });
    let after = s.view(s.front);
    assert_eq!((all_calls(&s), s.runs().len()), before);
    assert_eq!(
        (after.state, after.reason, after.approved),
        (IllustrationState::ToCheck, None, false)
    );
    let line_entry = DimensionGuideService::new(s.h.app.store())
        .get(id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .map(|l| place::line_entry(&l))
        .unwrap();
    assert_eq!(marks(&s), json!({line.to_string():line_entry}));
    assert!(!drawn_ids(&s).contains(&line.to_string()));
    assert!(log.contains(&format!(
        "illustrator.redrawn illustration={} reason=not_on_piece calls=0",
        front.id
    )));
    s.h.service.illustration_approve(front.id).unwrap();
}
#[test]
fn cr37_c5b_required_line_cannot_be_left_out() {
    let (s, line) = legs(true);
    answer(&s, false);
    draw(&s);
    assert!(matches!(
        s.h.service
            .illustration_not_on_piece(s.view(s.front).id, line),
        Err(psm_core::Error::IllustrationActionRefused)
    ));
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(marks(&s), json!({}));
}
#[test]
fn cr37_c5d_show_again_restores_need_for_points() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    let id = s.view(s.front).id;
    s.h.service.illustration_not_on_piece(id, line).unwrap();
    let before = (all_calls(&s), s.runs().len());
    let log = logged(|| s.h.service.illustration_show_again(id, line).unwrap());
    assert_eq!((all_calls(&s), s.runs().len()), before);
    assert_eq!(marks(&s), json!({}));
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert!(log.contains(&format!(
        "illustrator.redrawn illustration={} reason=shown calls=0",
        id
    )));
    assert!(matches!(
        s.h.service.illustration_show_again(id, line),
        Err(psm_core::Error::IllustrationActionRefused)
    ));
}

fn publish(s: &Ill) {
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2, published_seq=change_seq WHERE id=?1",
            rusqlite::params![s.h.session_id, s.h.now()],
        )
        .unwrap()
    });
}
fn change_line(s: &Ill, id: i64, key: &str, value: Json) {
    let g = DimensionGuideService::new(s.h.app.store());
    let line = g
        .get(id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == id)
        .unwrap();
    let mut spec = serde_json::to_value(&line.spec).unwrap();
    spec[key] = value;
    g.line_set(
        s.front,
        line.dimension_id,
        serde_json::from_value(spec).unwrap(),
    )
    .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
}
fn line_of(s: &Ill, key: &str) -> i64 {
    let g = DimensionGuideService::new(s.h.app.store())
        .get(id2_runs::TYPE)
        .unwrap();
    let id = g
        .dimensions
        .iter()
        .find(|d| d.attribute_key == key)
        .unwrap()
        .id;
    g.lines
        .iter()
        .find(|l| l.view_id == s.front && l.dimension_id == id)
        .unwrap()
        .id
}
fn drawn_ids(s: &Ill) -> Vec<String> {
    let row = s.view(s.front);
    let g = DimensionGuideService::new(s.h.app.store())
        .get(id2_runs::TYPE)
        .unwrap();
    place::drawn_view(&g, &place::view_lines(&g, s.front),
        &serde_json::from_str(&row.geometry).unwrap(), &serde_json::from_str(&row.values_snapshot).unwrap(),
        &json!({"ill.width":{"CENTIMETERS":100},"ill.height":{"CENTIMETERS":100},"ill.leg_gap":{"CENTIMETERS":100}}))
        .iter().map(|l| l.spec.id.clone()).collect()
}
#[test]
fn cr37_c2c_empty_named_spot_makes_no_spots_call() {
    let (s, _) = va5a_example_call::fixture(true, true);
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![s.h.item_id, id2_runs::SEAT],
        )
        .unwrap()
    });
    answer(&s, true);
    draw(&s);
    assert_eq!(calls(&s), ["style", "check", "example"]);
    assert_eq!(
        s.h.model
            .requests()
            .iter()
            .filter(|r| r.stage == Some(Stage::Spots))
            .count(),
        0
    );
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}
#[test]
fn cr37_c3a_rule_line_appears_when_value_arrives() {
    let (s, _) = legs(false);
    // DS6 (MC-DI12): the height is no size of this view, so its missing value does not make it wait.
    let guides = DimensionGuideService::new(s.h.app.store());
    id2_runs::confirm(&guides, s.front, &[W], &[id2_runs::SEAT]);
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![s.h.item_id, H],
        )
        .unwrap()
    });
    answer(&s, true);
    draw(&s);
    let before = s.view(s.front);
    assert!(!drawn_ids(&s).contains(&line_of(&s, H).to_string()));
    let calls_before = all_calls(&s);
    put(&s, H, "80");
    value_event(&s);
    assert_eq!(all_calls(&s), calls_before);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_ne!(s.view(s.front).webp_sha, before.webp_sha);
    assert!(drawn_ids(&s).contains(&line_of(&s, H).to_string()));
}
#[test]
fn cr37_c3d_published_value_asks_without_a_call() {
    let (s, _) = bare(false);
    draw(&s);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    publish(&s);
    let before = (all_calls(&s), s.runs().len());
    put(&s, LEG, "109");
    value_event(&s);
    assert_eq!((all_calls(&s), s.runs().len()), before);
    let row = s.view(s.front);
    assert_eq!(
        (row.state, row.reason.as_deref(), row.approved),
        (
            IllustrationState::NeedsPoints,
            Some("Show where \"Leg gap\" goes"),
            false
        )
    );
}
#[test]
fn cr37_c4a_another_line_edit_asks_nothing() {
    let (s, _) = bare(false);
    draw(&s);
    let before = (all_calls(&s), s.runs().len());
    let width = line_of(&s, W);
    let log = logged(|| change_line(&s, width, "side", json!("top")));
    assert_eq!((all_calls(&s), s.runs().len()), before);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert!(log.contains(&format!(
        "illustrator.redrawn illustration={} reason=lines calls=0",
        s.view(s.front).id
    )));
}
#[test]
fn cr37_c4b_value_less_line_edit_asks_nothing() {
    let (s, line) = bare(false);
    draw(&s);
    let before = (all_calls(&s), s.runs().len());
    let g = DimensionGuideService::new(s.h.app.store());
    let old = g
        .get(id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .unwrap();
    let mut spec = serde_json::to_value(&old.spec).unwrap();
    spec["ends"]["a"]["x"] = json!(0.25);
    g.line_set(
        s.front,
        old.dimension_id,
        serde_json::from_value(spec).unwrap(),
    )
    .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!((all_calls(&s), s.runs().len()), before);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}
#[test]
fn cr37_c5c_non_view_line_and_removed_row() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    let row = s.view(s.front);
    let other = DimensionGuideService::new(s.h.app.store())
        .get(id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.view_id == s.side)
        .unwrap()
        .id;
    assert!(matches!(
        s.h.service.illustration_not_on_piece(row.id, other),
        Err(psm_core::Error::NotFound(_))
    ));
    s.h.service.illustration_remove(row.id).unwrap();
    assert!(matches!(
        s.h.service.illustration_not_on_piece(row.id, line),
        Err(psm_core::Error::IllustrationActionRefused)
    ));
}
#[test]
fn cr37_c6b_mark_survives_value_change() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    s.h.service
        .illustration_not_on_piece(s.view(s.front).id, line)
        .unwrap();
    let before = (all_calls(&s), s.runs().len(), marks(&s));
    put(&s, LEG, "110");
    value_event(&s);
    assert_eq!((all_calls(&s), s.runs().len(), marks(&s)), before);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert!(!drawn_ids(&s).contains(&line.to_string()));
}
#[test]
fn cr37_c6e_required_switch_ignores_kept_mark() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    s.h.service
        .illustration_not_on_piece(s.view(s.front).id, line)
        .unwrap();
    let old = marks(&s);
    let g = DimensionGuideService::new(s.h.app.store());
    let dimension = g
        .get(id2_runs::TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == LEG)
        .unwrap();
    g.dimension_update(dimension.id, None, None, true).unwrap();
    put(&s, LEG, "110");
    value_event(&s);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(marks(&s), old);
}

#[test]
fn cr37_c6a_redraw_keeps_mark_without_example_call() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    let id = s.view(s.front).id;
    s.h.service.illustration_not_on_piece(id, line).unwrap();
    let old = marks(&s);
    s.cut("table_extended");
    s.style(id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    s.h.service.illustration_redraw(id).unwrap();
    s.h.tick(1_100);
    assert_eq!(calls(&s), ["style", "check"]);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(marks(&s), old);
}
#[test]
fn cr37_c6c_new_photo_keeps_mark() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    s.h.service
        .illustration_not_on_piece(s.view(s.front).id, line)
        .unwrap();
    let old = marks(&s);
    s.cut("table_extended");
    s.style(id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    let photo = s.shoot(1, "table_extended");
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).source_photo_id, Some(photo));
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(calls(&s), ["style", "check"]);
    assert_eq!(marks(&s), old);
}
#[test]
fn cr37_c6d_guide_line_change_drops_mark_and_places() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    s.h.service
        .illustration_not_on_piece(s.view(s.front).id, line)
        .unwrap();
    answer(&s, true);
    let g = DimensionGuideService::new(s.h.app.store());
    let old = g
        .get(id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.id == line)
        .unwrap();
    let mut spec = serde_json::to_value(&old.spec).unwrap();
    spec["ends"]["a"]["x"] = json!(0.25);
    g.line_set(
        s.front,
        old.dimension_id,
        serde_json::from_value(spec).unwrap(),
    )
    .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(marks(&s), json!({}));
    assert_eq!(s.runs().len(), 2);
    assert_eq!(calls(&s), ["example"]);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}
fn old_layout(s: &Ill, state: &str) {
    s.h.query(|c| c.execute("UPDATE illustrations SET state=?3, reason='Show where \"Leg gap\" goes', layout_version=1, sheet_key=NULL WHERE session_id=?1 AND view_id=?2", rusqlite::params![s.h.session_id,s.front,state]).unwrap());
}
fn layout(s: &Ill) -> i64 {
    s.h.query(|c| {
        place::stored_layout_version(c, s.h.session_id, s.front)
            .unwrap()
            .unwrap()
    })
}
#[test]
fn cr37_c7a_old_needs_points_recomposed_once() {
    let (mut s, _) = bare(false);
    draw(&s);
    old_layout(&s, "needs_points");
    let id = s.view(s.front).id;
    let before = (all_calls(&s), s.runs().len());
    let log = logged(|| {
        s.h.restart();
        s.h.tick(1_100);
        s.h.tick(1_100);
    });
    assert_eq!((all_calls(&s), s.runs().len()), before);
    assert_eq!(
        (s.view(s.front).state, s.view(s.front).reason),
        (IllustrationState::ToCheck, None)
    );
    assert_eq!(layout(&s), place::LAYOUT_VERSION);
    assert_eq!(
        log.matches(&format!(
            "illustrator.redrawn illustration={} reason=layout calls=0",
            id
        ))
        .count(),
        1
    );
}
#[test]
fn cr37_c7b_published_old_needs_points_untouched() {
    let (mut s, _) = bare(false);
    draw(&s);
    publish(&s);
    old_layout(&s, "needs_points");
    let before = s.view(s.front).webp_sha;
    let published_seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq;
    s.h.restart();
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(s.view(s.front).webp_sha, before);
    assert_eq!(layout(&s), 1);
    assert_eq!(
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq,
        published_seq
    );
    let later: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT count(*) FROM session_changes WHERE session_id=?1 AND seq>?2",
            rusqlite::params![s.h.session_id, published_seq],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(later, 0);
}
#[test]
fn cr37_c7c_old_settled_drawing_not_recomposed() {
    let (mut s, _) = legs(false);
    answer(&s, true);
    draw(&s);
    s.h.query(|c| {
        c.execute(
            // DS7 (MC-DI11): its sheet key, still the present one, is what keeps it.
            "UPDATE illustrations SET layout_version=?3 WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![s.h.session_id, s.front, place::LAYOUT_VERSION],
        )
        .unwrap()
    });
    let before = s.view(s.front).webp_sha;
    let log = logged(|| {
        s.h.restart();
        s.h.tick(1_100);
    });
    assert_eq!(s.view(s.front).webp_sha, before);
    assert_eq!(layout(&s), place::LAYOUT_VERSION);
    assert!(!log.contains("reason=layout"));
}

fn card(s: &Ill) -> psm_research::illustrator::api::IllustrationCard {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == s.front)
        .unwrap()
}
#[test]
fn cr37_c8a_optional_unplaced_line_is_offered() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    let c = card(&s);
    assert_eq!(c.unplaced, ["Leg gap"]);
    assert_eq!(
        c.offer_not_on_piece,
        Some(psm_research::illustrator::api::CardLine {
            line_id: line,
            name: "Leg gap".into()
        })
    );
    assert!(c.left_out.is_empty());
}
#[test]
fn cr37_c8b_required_unplaced_line_is_not_offered() {
    let (s, _) = legs(true);
    answer(&s, false);
    draw(&s);
    let c = card(&s);
    assert_eq!(c.unplaced, ["Leg gap"]);
    assert_eq!(c.offer_not_on_piece, None);
}
#[test]
fn cr37_c8c_left_out_line_listed() {
    let (s, line) = legs(false);
    answer(&s, false);
    draw(&s);
    s.h.service
        .illustration_not_on_piece(s.view(s.front).id, line)
        .unwrap();
    let c = card(&s);
    assert_eq!(c.state, "to_check");
    assert!(c.unplaced.is_empty());
    assert_eq!(c.offer_not_on_piece, None);
    assert_eq!(
        c.left_out,
        [psm_research::illustrator::api::CardLine {
            line_id: line,
            name: "Leg gap".into()
        }]
    );
}
#[test]
fn cr37_c8d_old_published_value_less_line_not_listed() {
    let (s, _) = bare(false);
    draw(&s);
    publish(&s);
    old_layout(&s, "needs_points");
    let c = card(&s);
    assert!(c.unplaced.is_empty());
    assert_eq!(c.offer_not_on_piece, None);
    assert!(c.left_out.is_empty());
}
