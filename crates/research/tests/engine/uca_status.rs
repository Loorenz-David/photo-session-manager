use psm_core::{
    domain::dimension_guide::GuideLineSpec, ports::store::Store,
    services::dimension_guide::DimensionGuideService,
};
use psm_core::{
    domain::{illustration::IllustrationState, photo::Classification},
    services::template_placement::drop_on_container,
};
use psm_research::domain::{RunState, Stage};
use serde_json::json;

use crate::id2_after::logged;
use crate::id2_runs::{H, SEAT, TYPE, W, confirm, fx, ill, prices, seat_answer, silhouette};

#[test]
fn uca_c7a_card_queues_behind_a_running_research_run() {
    let s = ill();
    s.h.insert_run_for(s.h.item_id, s.other_session, RunState::Running, None, None);
    s.styled(1, "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let card =
        s.h.service
            .illustrations_list(s.h.session_id)
            .unwrap()
            .cards[0]
            .clone();
    assert_eq!(card.state, "queued");
    assert_eq!(card.queue_before, Some(1));
}

#[test]
fn uca_c7c_running_card_has_no_queue_position() {
    let s = ill();
    s.shoot(1, "sideboard_front");
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    // The runner's turn starts the run (nothing else running); its job has not run yet.
    s.h.service.tick().unwrap();
    assert_eq!(s.run().state, RunState::Running);
    let card =
        s.h.service
            .illustrations_list(s.h.session_id)
            .unwrap()
            .cards[0]
            .clone();
    assert_eq!(card.state, "drawing");
    assert_eq!(card.queue_before, None);
}

#[test]
fn uca_c7b_third_queued_illustrator_card_counts_all_prior_runs() {
    let s = ill();
    s.h.insert_run_for(s.h.item_id, s.other_session, RunState::Running, None, None);
    s.shoot(1, "sideboard_front");
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    let mut third = 0;
    for (n, sku) in [(2, "UCa-S2"), (3, "UCa-S3")] {
        let (item, session) =
            s.h.app
                .items()
                .create_local(sku, "Chair", TYPE, None)
                .unwrap();
        let id = session.session.id;
        // DS6 (MC-DI12): a view is drawn by hand only with the values it is drawn at.
        for key in [W, H] {
            let mut value = s.h.row(key).unwrap();
            value.item_id = item.id;
            s.h.put(&value);
        }
        let photo =
            s.h.add_photo_without_preview(id, Classification::Unreviewed);
        drop_on_container(&s.hand(), photo, 1).unwrap();
        s.h.give_preview_bytes(photo, &fx("photos/sideboard_front.jpg"));
        s.h.service.illustration_draw(id, s.front).unwrap();
        if n == 3 {
            third = id;
        }
    }
    let card = s.h.service.illustrations_list(third).unwrap().cards[0].clone();
    assert_eq!(card.state, "queued");
    assert_eq!(card.queue_before, Some(3));
}

#[test]
fn uca_c8a_overview_shows_illustrator_waiting_without_a_research_run() {
    let s = ill();
    s.h.insert_run_for(s.h.item_id, s.other_session, RunState::Running, None, None);
    s.styled(1, "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let overview = s.h.service.overview(None).unwrap();
    let row = overview
        .iter()
        .find(|r| r.session_id == s.h.session_id)
        .unwrap();
    assert_eq!(row.state, "none");
    let illustrator = row.illustrator.as_ref().unwrap();
    assert_eq!(illustrator.state, "waiting");
    assert_eq!(illustrator.before, Some(1));
    assert_eq!(illustrator.needs, 0);
    assert_eq!(illustrator.failed, 0);
    let sku: String = s.h.query(|c| {
        c.query_row("SELECT sku FROM items WHERE id=?1", [s.h.item_id], |r| {
            r.get(0)
        })
        .unwrap()
    });
    assert_eq!(illustrator.sku, sku);
}

#[test]
fn uca_c8b_overview_shows_running_illustrator() {
    let s = ill();
    s.shoot(1, "sideboard_front");
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    s.h.service.tick().unwrap();
    assert_eq!(s.run().state, RunState::Running);
    let row =
        s.h.service
            .overview(None)
            .unwrap()
            .into_iter()
            .find(|r| r.session_id == s.h.session_id)
            .unwrap();
    let illustrator = row.illustrator.unwrap();
    assert_eq!(illustrator.state, "drawing");
    assert_eq!(illustrator.before, None);
}

#[test]
fn uca_c8c_overview_counts_attention_and_failures() {
    let s = ill();
    let conn = rusqlite::Connection::open(s.h.app.app.paths.db()).unwrap();
    let other_item: i64 = conn
        .query_row(
            "SELECT item_id FROM sessions WHERE id=?1",
            [s.other_session],
            |r| r.get(0),
        )
        .unwrap();
    for (view, state) in [(-1, "needs_points"), (-2, "needs_check"), (-3, "to_check")] {
        conn.execute("INSERT INTO illustrations(session_id,item_id,view_id,state,changed_at) VALUES (?1,?2,?3,?4,0)", rusqlite::params![s.h.session_id,s.h.item_id,view,state]).unwrap();
    }
    conn.execute("INSERT INTO illustrations(session_id,item_id,view_id,state,changed_at) VALUES (?1,?2,-4,'failed',0)", rusqlite::params![s.other_session,other_item]).unwrap();
    let overview = s.h.service.overview(None).unwrap();
    let first = overview
        .iter()
        .find(|r| r.session_id == s.h.session_id)
        .unwrap()
        .illustrator
        .as_ref()
        .unwrap();
    let second = overview
        .iter()
        .find(|r| r.session_id == s.other_session)
        .unwrap()
        .illustrator
        .as_ref()
        .unwrap();
    assert_eq!(
        (first.state.as_str(), first.needs, first.failed),
        ("needs_you", 3, 0)
    );
    assert_eq!(
        (second.state.as_str(), second.needs, second.failed),
        ("failed", 0, 1)
    );
    *s.h.ill.settings.lock().unwrap() = Some(serde_json::json!({"needs_approval":false}));
    let first =
        s.h.service
            .overview(None)
            .unwrap()
            .into_iter()
            .find(|r| r.session_id == s.h.session_id)
            .unwrap()
            .illustrator
            .unwrap();
    assert_eq!(first.needs, 2);
}

#[test]
fn uca_c8d_published_entry_only_while_a_run_is_open() {
    let s = ill();
    let conn = rusqlite::Connection::open(s.h.app.app.paths.db()).unwrap();
    conn.execute("INSERT INTO illustrations(session_id,item_id,view_id,state,changed_at) VALUES (?1,?2,-5,'to_check',0)", rusqlite::params![s.h.session_id,s.h.item_id]).unwrap();
    conn.execute(
        "UPDATE sessions SET published_at=1 WHERE id=?1",
        [s.h.session_id],
    )
    .unwrap();
    assert!(
        s.h.service
            .overview(None)
            .unwrap()
            .iter()
            .all(|r| r.session_id != s.h.session_id || r.illustrator.is_none())
    );
    s.shoot(1, "sideboard_front");
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    let row =
        s.h.service
            .overview(None)
            .unwrap()
            .into_iter()
            .find(|r| r.session_id == s.h.session_id)
            .unwrap();
    assert_eq!(row.illustrator.unwrap().state, "waiting");
}

#[test]
fn uca_c9a_queue_emits_both_changes_and_refusal_emits_none() {
    let s = ill();
    s.shoot(1, "sideboard_front");
    let before = s.h.app.events.0.lock().unwrap().len();
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    let after = s.h.app.events.0.lock().unwrap().clone();
    assert_eq!(after[before..].iter().filter(|e| matches!(e, psm_core::events::AppEvent::IllustrationsChanged {session_id} if *session_id == s.h.session_id)).count(), 1);
    assert!(after[before..].iter().any(|e| matches!(e, psm_core::events::AppEvent::ResearchChanged {session_id} if *session_id == s.h.session_id)));
    let count = after.len();
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap_err();
    assert_eq!(s.h.app.events.0.lock().unwrap().len(), count);
}

#[test]
fn uca_c9b_start_emits_another_illustrations_change() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    let before = s.changed_events();
    s.h.service.tick().unwrap();
    assert_eq!(s.run().state, RunState::Running);
    assert_eq!(s.changed_events(), before + 1, "one more on start");
    s.h.run_jobs();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}

#[test]
fn uca_c10a_value_arriving_during_spots_queues_one_follow_up() {
    let s = ill();
    let old = s.h.row(H).unwrap();
    let conn = rusqlite::Connection::open(s.h.app.app.paths.db()).unwrap();
    conn.execute(
        "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
        rusqlite::params![s.h.item_id, H],
    )
    .unwrap();
    let guides = DimensionGuideService::new(s.h.app.store());
    // DS6 (MC-DI12): the height is no size of this view, so its missing value does not make it wait.
    confirm(&guides, s.side, &[W], &[SEAT]);
    let guide = guides.get(crate::id2_runs::TYPE).unwrap();
    let height = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == H)
        .unwrap()
        .id;
    let spec: GuideLineSpec = serde_json::from_value(
        json!({"rule":"spots", "a":{"spot":"top of the chair"}, "b":"floor", "side":"left"}),
    )
    .unwrap();
    guides.line_set(s.side, height, spec).unwrap();
    let store = s.h.store().clone();
    s.h.model.before_call(move |call| {
        if call.stage == Some(Stage::Spots) {
            store
                .transaction(&mut |tx| tx.put_attribute_value(&old))
                .unwrap();
        }
    });
    s.h.model.reply(Stage::Spots, "spots", seat_answer(true));
    let photo = s.styled(2, "dchairA_side");
    let log = logged(|| s.draw());
    let first = s.runs()[0].clone();
    assert_eq!(first.state, RunState::Finished);
    let height_line = guides
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.view_id == s.side && l.dimension_id == height)
        .unwrap()
        .id;
    let geometry: serde_json::Value = serde_json::from_str(&s.view(s.side).geometry).unwrap();
    assert!(
        !geometry[height_line.to_string()]["a"].is_array(),
        "L2 unplaced: {geometry}"
    );
    assert_eq!(
        s.view(s.side).state,
        psm_core::domain::illustration::IllustrationState::NeedsPoints
    );
    assert_eq!(s.runs().len(), 2, "exactly one new run");
    let job = psm_research::illustrator::trigger::job_of(&s.runs()[1]).unwrap();
    assert_eq!(
        (s.runs()[1].state, job.kind, job.photo_id),
        (
            RunState::Queued,
            psm_research::illustrator::RunKind::Place,
            photo
        )
    );
    let line = format!(
        "illustrator.follow_up run={} session={} photo={photo} lines=1",
        first.id, s.h.session_id
    );
    assert_eq!(log.matches(&line).count(), 1, "{log}");
}

#[test]
fn uca_c10b_no_arriving_value_queues_no_follow_up() {
    let s = ill();
    s.h.model.reply(Stage::Spots, "spots", seat_answer(true));
    s.styled(2, "dchairA_side");
    s.draw();
    assert_eq!(s.runs().len(), 1);
    assert_eq!(s.runs()[0].state, RunState::Finished);
}

#[test]
fn uca_c10c_auto_off_withholds_the_follow_up() {
    let s = ill();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"auto":false,"quiet_seconds":1,"prices":prices()}));
    let old = s.h.row(H).unwrap();
    let conn = rusqlite::Connection::open(s.h.app.app.paths.db()).unwrap();
    conn.execute(
        "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
        rusqlite::params![s.h.item_id, H],
    )
    .unwrap();
    let guides = DimensionGuideService::new(s.h.app.store());
    // DS6 (MC-DI12): the height is no size of this view, so its missing value does not make it wait.
    confirm(&guides, s.side, &[W], &[SEAT]);
    let height = guides
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == H)
        .unwrap()
        .id;
    guides
        .line_set(
            s.side,
            height,
            serde_json::from_value(
                json!({"rule":"spots","a":{"spot":"top of the chair"},"b":"floor","side":"left"}),
            )
            .unwrap(),
        )
        .unwrap();
    let store = s.h.store().clone();
    s.h.model.before_call(move |call| {
        if call.stage == Some(Stage::Spots) {
            store
                .transaction(&mut |tx| tx.put_attribute_value(&old))
                .unwrap();
        }
    });
    s.h.model.reply(Stage::Spots, "spots", seat_answer(true));
    s.styled(2, "dchairA_side");
    s.shoot(2, "dchairA_side");
    s.h.service
        .illustration_draw(s.h.session_id, s.side)
        .unwrap();
    s.h.tick(0);
    assert_eq!(s.runs().len(), 1);
    assert_eq!(
        s.view(s.side).state,
        psm_core::domain::illustration::IllustrationState::NeedsPoints
    );
}

#[test]
fn uca_c10d_follow_up_places_the_arrived_line_once() {
    let s = ill();
    let old = s.h.row(H).unwrap();
    let conn = rusqlite::Connection::open(s.h.app.app.paths.db()).unwrap();
    conn.execute(
        "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
        rusqlite::params![s.h.item_id, H],
    )
    .unwrap();
    let guides = DimensionGuideService::new(s.h.app.store());
    // DS6 (MC-DI12): the height is no size of this view, so its missing value does not make it wait.
    confirm(&guides, s.side, &[W], &[SEAT]);
    let height = guides
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == H)
        .unwrap()
        .id;
    guides
        .line_set(
            s.side,
            height,
            serde_json::from_value(
                json!({"rule":"spots","a":{"spot":"top of the chair"},"b":"floor","side":"left"}),
            )
            .unwrap(),
        )
        .unwrap();
    let store = s.h.store().clone();
    s.h.model.before_call(move |call| {
        if call.stage == Some(Stage::Spots) {
            store
                .transaction(&mut |tx| tx.put_attribute_value(&old))
                .unwrap();
        }
    });
    s.h.model.reply(Stage::Spots, "spots", seat_answer(true));
    s.styled(2, "dchairA_side");
    s.draw();
    assert_eq!(s.runs().len(), 2);
    let mut answer = seat_answer(true);
    let mut height_point = answer["points"][0].clone();
    height_point["name"] = json!("top of the chair");
    answer["points"].as_array_mut().unwrap().push(height_point);
    s.h.model.reply(Stage::Spots, "spots", answer);
    s.h.tick(0);
    assert_eq!(s.runs().len(), 2);
    assert_eq!(s.runs()[1].state, RunState::Finished);
    let geometry: serde_json::Value = serde_json::from_str(&s.view(s.side).geometry).unwrap();
    let height_line = guides
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.view_id == s.side && l.dimension_id == height)
        .unwrap();
    assert_eq!(
        geometry[height_line.id.to_string()]["origin"],
        "model",
        "{geometry:?}"
    );
    assert!(geometry[height_line.id.to_string()]["a"].is_array());
}

#[test]
fn uca_c11a_delivered_drawing_logs_its_stored_silhouette_and_crop() {
    let s = ill();
    s.styled(1, "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    let log = logged(|| s.draw());
    let drawing = s.drawing_of(photo);
    let path =
        s.h.app
            .app
            .paths
            .root
            .join("illustrations")
            .join(&drawing.drawing_sha[..2])
            .join(format!("{}.png", drawing.drawing_sha));
    let png = image::open(path).unwrap().to_rgb8();
    let stats = psm_research::illustrate::clear::clear_white(&png)
        .silhouette
        .stats()
        .unwrap();
    let b = stats.bbox;
    let mask = silhouette("sideboard_front");
    let mb = mask.bbox().unwrap();
    let crop = psm_research::illustrator::images::style_rect(Some(&mask));
    let expected = format!(
        "illustrator.drawing run={} session={} drawing={} size={}x{} silhouette={},{},{},{} fill={:.3} offset={:.3},{:.3} mask={},{},{},{} crop={:.3},{:.3},{:.3},{:.3}",
        s.run().id,
        s.h.session_id,
        drawing.drawing_sha,
        png.width(),
        png.height(),
        b.x0,
        b.y0,
        b.x1,
        b.y1,
        stats.fill,
        stats.offset.0,
        stats.offset.1,
        mb.x0,
        mb.y0,
        mb.x1,
        mb.y1,
        crop.x,
        crop.y,
        crop.w,
        crop.h
    );
    assert!(log.contains(&expected), "{log}");
    assert_eq!(log.matches("illustrator.drawing run=").count(), 1);
}

#[test]
fn uca_c11b_place_logs_no_mask_and_a_failure_logs_no_drawing() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    let log = logged(|| s.h.tick(0));
    assert_eq!(log.matches("illustrator.drawing run=").count(), 1);
    assert!(log.contains("mask=none crop=none"), "{log}");

    let failed = ill();
    failed.no_model_key();
    failed.cut("sideboard_front");
    failed.shoot(1, "sideboard_front");
    let log = logged(|| failed.draw());
    assert!(!log.contains("illustrator.drawing run="));
}
