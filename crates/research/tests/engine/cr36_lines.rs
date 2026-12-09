use crate::id2_runs::{Ill, ill};
use psm_core::{
    domain::dimension_guide::{GuideLine, GuideLineSpec},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::illustrator::place;
use serde_json::json;
use std::sync::{Arc, Mutex};
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged(f: impl FnOnce()) -> String {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(lines.0.lock().unwrap().clone()).unwrap()
}
fn spec(value: serde_json::Value) -> GuideLineSpec {
    serde_json::from_value(value).unwrap()
}
fn gap(placement: Option<&str>, height: Option<f64>) -> GuideLineSpec {
    let mut v = json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0});
    if let Some(p) = placement {
        v["placement"] = json!(p);
    }
    if let Some(h) = height {
        v["across_height"] = json!(h);
    }
    spec(v)
}
fn line(spec: GuideLineSpec) -> GuideLine {
    GuideLine {
        id: 7,
        view_id: 3,
        dimension_id: 2,
        position: 0,
        spec,
    }
}
#[test]
fn cr36_c8a_engine_gets_resolved_placement() {
    use psm_research::illustrate::lines::LinePlacement;
    let cases = [
        (gap(None, None), LinePlacement::Across, 0.5),
        (gap(Some("outside"), None), LinePlacement::Outside, 0.5),
        (gap(None, Some(0.3)), LinePlacement::Across, 0.3),
    ];
    for (s, p, h) in cases {
        let engine = place::line_spec(&line(s));
        assert_eq!(engine.placement, p);
        assert_eq!(engine.across_height, h);
    }
}
#[test]
fn cr36_c8b_old_snapshot_keeps_stored_shape() {
    let s = gap(None, None);
    let current = place::lines_snapshot(&[line(s)]);
    assert_eq!(
        current,
        "[{\"dimension_id\":2,\"line_id\":7,\"spec\":{\"at\":0.1,\"direction\":\"straight\",\"flip\":false,\"pick\":\"outermost\",\"row\":0,\"rule\":\"gap\",\"side\":\"bottom\"}}]"
    );
    assert!(!current.contains("placement"));
    assert!(!current.contains("across_height"));
    assert!(!current.contains("sum_of"));
}
fn drawn() -> (Ill, i64) {
    let s = ill();
    let g = DimensionGuideService::new(s.h.app.store());
    let height = g
        .get(crate::id2_runs::TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == crate::id2_runs::H)
        .unwrap()
        .id;
    g.line_set(s.front, height, gap(None, None)).unwrap();
    s.styled(1, "sideboard_front");
    s.draw();
    (s, height)
}
fn calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}
fn changed(s: &Ill, height: i64, spec: GuideLineSpec) {
    let before = s.view(s.front);
    s.h.service.illustration_approve(before.id).unwrap();
    let approved = s.view(s.front);
    assert!(approved.approved);
    let before_calls = calls(s);
    let runs = s.runs().len();
    let log = logged(|| {
        DimensionGuideService::new(s.h.app.store())
            .line_set(s.front, height, spec)
            .unwrap();
        s.h.service.illustrator_noted(s.h.session_id);
        s.h.tick(1_100);
    });
    let after = s.view(s.front);
    assert_ne!(after.webp_sha, approved.webp_sha);
    assert!(after.approved);
    assert_eq!(s.runs().len(), runs);
    assert_eq!(calls(s), before_calls);
    assert_eq!(
        log.lines()
            .filter(|l| l.contains(&format!(
                "illustrator.redrawn illustration={} reason=lines calls=0",
                before.id
            )))
            .count(),
        1,
        "{log}"
    );
}
#[test]
fn cr36_c9a_placement_change_redraws() {
    let (s, h) = drawn();
    changed(&s, h, gap(Some("outside"), None));
}
#[test]
fn cr36_c9b_height_change_redraws() {
    let (s, h) = drawn();
    changed(&s, h, gap(None, Some(0.3)));
}
