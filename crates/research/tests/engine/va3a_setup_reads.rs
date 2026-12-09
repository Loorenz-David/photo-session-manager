use crate::id2_runs::{Ill, SEAT, TYPE, ill};
use psm_core::{
    domain::{
        dimension_guide::{GuideLine, GuideLineSpec},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::illustrator::place;
use serde_json::json;

fn example(s: &Ill, distance: Option<f64>, number_side: Option<&str>) -> GuideLine {
    let g = DimensionGuideService::new(s.h.app.store());
    let dimension = g
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == SEAT)
        .unwrap();
    g.dimension_update(dimension.id, Some("Leg gap".into()), None, false)
        .unwrap();
    let mut value = json!({"rule":"example","side":"bottom","row":1,"ends":{"a":{"x":0.1,"y":0.8},"b":{"x":0.9,"y":0.8}}});
    if let Some(distance) = distance {
        value["distance"] = json!(distance);
    }
    if let Some(side) = number_side {
        value["number_side"] = json!(side);
    }
    let spec: GuideLineSpec = serde_json::from_value(value).unwrap();
    g.line_set(s.front, dimension.id, spec).unwrap();
    g.get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|line| line.view_id == s.front && line.dimension_id == dimension.id)
        .unwrap()
}

#[test]
fn va3a_c5a_example_waits_without_spots_call() {
    let s = ill();
    let line = example(&s, None, None);
    s.styled(1, "sideboard_front");
    s.draw();
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(front.reason.as_deref(), Some("Show where \"Leg gap\" goes"));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&front.geometry).unwrap()[line.id.to_string()]["unplaced"],
        format!("spot_not_found:{}", line.id)
    );
    assert!(
        !s.calls(s.run().id)
            .iter()
            .any(|(stage, _, _)| stage == "spots")
    );
}

#[test]
fn va3a_c5b_research_hands_distance_and_side_to_layout() {
    let s = ill();
    let line = example(&s, Some(1.0), Some("below"));
    let spec = place::line_spec(&line);
    assert_eq!(spec.distance, 1.0);
    assert_eq!(
        spec.number_side,
        Some(psm_research::illustrate::lines::NumberSide::Below)
    );
    let ends = psm_research::illustrate::lines::Ends {
        a: (10.0, 80.0),
        b: (90.0, 80.0),
        origin: psm_research::illustrate::lines::Origin::Human,
    };
    let box_ = psm_research::illustrate::mask::PxBox {
        x0: 10,
        y0: 10,
        x1: 90,
        y1: 80,
    };
    let m = psm_research::illustrate::layer::Metrics::for_drawing(100, 100);
    let layout = psm_research::illustrate::lines::layout(&ends, &spec, box_, &m);
    assert!(layout.label_at.1 > layout.line.0.1);
}

#[test]
fn va3a_c5c_old_rules_map_unchanged() {
    let s = ill();
    let g = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    for line in g.lines {
        let spec = place::line_spec(&line);
        assert_eq!(spec.distance, 0.0);
        assert_eq!(spec.number_side, None);
    }
}
