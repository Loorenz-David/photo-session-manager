use crate::{
    cr34_parts::logged,
    id2_runs::{self, Ill, TYPE},
    va5a_example_call::fixture,
};
use psm_core::services::dimension_guide::DimensionGuideService;
use psm_research::{
    api::ResearchApi, domain::Stage, fakes::ModelScript, illustrator::files::IllustrationFiles,
};
use serde_json::Value as Json;

fn candidate(
    s: &Ill,
    n: usize,
    view_id: i64,
    drawing: Option<&str>,
    changed: i64,
) -> (i64, Option<std::path::PathBuf>) {
    let (item, session) =
        s.h.app
            .items()
            .create_local(&format!("VA5a-{n}"), &format!("Piece {n}"), TYPE, None)
            .unwrap();
    let sha = drawing.map(|d| {
        IllustrationFiles::new(&s.h.app.app.paths.root)
            .put_png(&id2_runs::drawing(d))
            .unwrap()
    });
    let path = sha
        .as_ref()
        .map(|x| IllustrationFiles::new(&s.h.app.app.paths.root).png_path(x));
    let id=s.h.query(|c|{
        let drawing_id=sha.as_ref().map(|sha|{c.execute("INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,drawing_sha,source,check_outcome,created_at) VALUES (?1,?2,1,?3,'styled','passed',?4)",rusqlite::params![session.session.id,item.id,sha,changed]).unwrap();c.last_insert_rowid()});
        c.execute("INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,approved,geometry,human_points,values_snapshot,changed_at) VALUES (?1,?2,?3,?4,1,'to_check',0,'{}','{}','{}',?5)",rusqlite::params![session.session.id,item.id,view_id,drawing_id,changed]).unwrap();
        c.last_insert_rowid()
    });
    (id, path)
}
fn with_pair() -> (Ill, i64, i64, i64, Vec<std::path::PathBuf>) {
    let (s, line) = fixture(true, false);
    let sha = psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
        .put_png(&id2_runs::drawing("chest_front"))
        .unwrap();
    s.h.query(|c| {
        c.execute(
            "UPDATE dimension_view_examples SET drawing_sha=?1 WHERE view_id=?2",
            rusqlite::params![sha, s.front],
        )
        .unwrap();
    });
    let (a, ap) = candidate(&s, 1, s.front, Some("sideboard_front"), 10);
    let (b, bp) = candidate(&s, 2, s.front, Some("cabinet_front"), 20);
    (s, line, a, b, vec![ap.unwrap(), bp.unwrap()])
}
fn answer(s: &Ill, id: i64, pair: &str) {
    let value: Json =
        serde_json::from_slice(&id2_runs::fx(&format!("responses/example/{pair}.json"))).unwrap();
    s.h.model.script(
        Stage::Example,
        &format!("example:{id}"),
        ModelScript {
            output: value["answer"].clone(),
            usage: Some(vec![
                (
                    "input_token".into(),
                    value["usage"]["input_tokens"].as_i64().unwrap(),
                ),
                (
                    "output_token".into(),
                    value["usage"]["output_tokens"].as_i64().unwrap(),
                ),
            ]),
            response: None,
        },
    );
}
type PieceRows = (Vec<(i64, String, Option<i64>)>, Vec<(i64, String)>);
fn counts(s: &Ill) -> PieceRows {
    s.h.query(|c| {
        let mut i = c
            .prepare("SELECT id,geometry,drawing_id FROM illustrations ORDER BY id")
            .unwrap();
        let illustrations = i
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        let mut d = c
            .prepare("SELECT id,drawing_sha FROM illustration_drawings ORDER BY id")
            .unwrap();
        let drawings = d
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        (illustrations, drawings)
    })
}

#[test]
fn va5a_c7a_candidates_are_twelve_newest_drawings_of_view() {
    let (s, _, _, _, _) = with_pair();
    for n in 3..=14 {
        candidate(&s, n, s.front, Some("sideboard_front"), n as i64 * 10);
    }
    candidate(&s, 15, s.front, None, 1000);
    candidate(&s, 16, s.side, Some("sideboard_front"), 1100);
    let rows = s.h.service.try_candidates(s.front, None).unwrap();
    assert_eq!(rows.len(), 12);
    assert_eq!(
        rows.iter().map(|r| r.sku.as_str()).collect::<Vec<_>>(),
        (3..=14)
            .rev()
            .map(|n| format!("VA5a-{n}"))
            .collect::<Vec<_>>()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    assert!(
        rows.iter()
            .all(|r| r.name.starts_with("Piece ") && r.drawing.is_file() && r.session_id > 0)
    );
}
#[test]
fn va5a_c8a_placed_without_writing_pieces() {
    let (s, line, a, b, paths) = with_pair();
    answer(&s, a, "chest_front__sideboard_front");
    answer(&s, b, "chest_front__cabinet_front");
    let before = counts(&s);
    let bytes = paths
        .iter()
        .map(|p| std::fs::read(p).unwrap())
        .collect::<Vec<_>>();
    let results = s.h.service.try_on(s.front, None, &[a, b]).unwrap();
    assert_eq!(
        results
            .iter()
            .map(|r| r.illustration_id)
            .collect::<Vec<_>>(),
        vec![a, b]
    );
    assert!(
        results
            .iter()
            .all(|r| r.path.is_file() && r.lines.iter().find(|l| l.line_id == line).unwrap().found)
    );
    assert_eq!(counts(&s), before);
    assert_eq!(
        paths
            .iter()
            .map(|p| std::fs::read(p).unwrap())
            .collect::<Vec<_>>(),
        bytes
    );
    let runs = s.h.query(|c| {
        c.prepare("SELECT session_id,trigger FROM research_runs")
            .unwrap()
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    });
    assert_eq!(runs, vec![(0, "setup".into())]);
    assert_eq!(
        s.h.model
            .requests()
            .iter()
            .filter(|r| r.stage == Some(Stage::Example))
            .count(),
        2
    );
}
#[test]
fn va5a_c8b_rule_lines_need_no_run() {
    let (s, line, a, _, _) = with_pair();
    DimensionGuideService::new(s.h.app.store())
        .line_remove(line)
        .unwrap();
    let results = s.h.service.try_on(s.front, None, &[a]).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].path.is_file());
    assert_eq!(results[0].lines.iter().filter(|l| l.found).count(), 2);
    assert_eq!(
        s.h.query(|c| c
            .query_row("SELECT count(*) FROM research_runs", [], |r| r
                .get::<_, i64>(0))
            .unwrap()),
        0
    );
    assert!(s.h.model.requests().is_empty());
}
#[test]
fn va5a_c8c_no_key_refused_before_any_run() {
    let (s, _, a, _, _) = with_pair();
    s.no_model_key();
    let error = s.h.service.try_on(s.front, None, &[a]).unwrap_err();
    assert_eq!(error.to_string(), "invalid_value: no_key");
    assert_eq!(
        s.h.query(|c| c
            .query_row("SELECT count(*) FROM research_runs", [], |r| r
                .get::<_, i64>(0))
            .unwrap()),
        0
    );
    assert!(s.h.model.requests().is_empty());
}
#[test]
fn va5a_c8d_two_calls_count_in_today_not_sessions() {
    let (s, _, a, b, _) = with_pair();
    answer(&s, a, "chest_front__sideboard_front");
    answer(&s, b, "chest_front__cabinet_front");
    s.h.service.try_on(s.front, None, &[a, b]).unwrap();
    let costs = s.h.query(|c| {
        c.query_row(
            "SELECT count(*),sum(cost_micro_usd) FROM research_call_costs WHERE stage='example'",
            [],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )
        .unwrap()
    });
    let report = s.h.service.spending().unwrap();
    assert_eq!(costs.0, 2);
    assert_eq!(report.today.total_micro_usd, costs.1);
    assert!(report.sessions.iter().all(|row| row.session_id != Some(0)));
}
#[test]
fn va5a_c9a_try_on_logs_drawings_and_calls() {
    let (s, _, a, b, _) = with_pair();
    answer(&s, a, "chest_front__sideboard_front");
    answer(&s, b, "chest_front__cabinet_front");
    let log = logged(|| {
        s.h.service.try_on(s.front, None, &[a, b]).unwrap();
    });
    assert!(log.contains(&format!(
        "view_setup.tried view={} drawings=2 calls=2",
        s.front
    )));
}
/// VA5b carried 3 (VA5a review): a line is named as the example call names it: the measurement's
/// label, else its field's label ("Leg gap"), never the field key.
#[test]
fn va5b_carried_3_try_on_names_a_line_by_its_fields_label() {
    let (s, line, a, _, _) = with_pair();
    answer(&s, a, "chest_front__sideboard_front");
    let results = s.h.service.try_on(s.front, None, &[a]).unwrap();
    assert_eq!(
        results[0]
            .lines
            .iter()
            .find(|l| l.line_id == line)
            .unwrap()
            .name,
        "Leg gap"
    );
}
