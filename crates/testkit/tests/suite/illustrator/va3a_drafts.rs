use psm_core::services::{template_rules::TemplateRulesService, templates::TemplatesService};
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{
            DraftKind, DraftPatch, DraftState, ExampleState, GuideLineSpec, LinePlacement,
            LineSide, NewDraft, SetupEnd, ViewExample,
        },
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use serde_json::json;

const TYPE: &str = "Draft tables";
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let defs = [
        ("draft.width", "Width"),
        ("draft.depth", "Depth"),
        ("draft.height", "Height"),
    ]
    .into_iter()
    .map(|(key, label)| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type: CoreType::Dimension,
        choices: vec![],
        validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100}}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    })
    .collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &defs))
        .unwrap();
    a
}
fn svc(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}
fn fixture() -> (TestApp, i64, Vec<i64>) {
    let a = app();
    for key in ["draft.width", "draft.depth", "draft.height"] {
        svc(&a).dimension_add(TYPE, key).unwrap();
    }
    let dims = svc(&a)
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .map(|d| d.id)
        .collect();
    let view = svc(&a).view_add(TYPE, "Front", None, None).unwrap().views[0].id;
    let initial = svc(&a).get(TYPE).unwrap().lines;
    for line in initial {
        svc(&a).line_remove(line.id).unwrap();
    }
    (a, view, dims)
}
fn end(x: f64, y: f64) -> SetupEnd {
    SetupEnd { x, y, words: None }
}
fn new(view: i64, dimension: Option<i64>) -> NewDraft {
    NewDraft {
        view_id: view,
        set_id: None,
        line_id: None,
        dimension_id: dimension,
        sum_of: vec![],
        kind: DraftKind::Single,
        placement: LinePlacement::Outside,
        side: LineSide::Bottom,
        beside: false,
        a: end(0.1, 0.9),
        b: end(0.9, 0.9),
        part: None,
    }
}
fn spec() -> GuideLineSpec {
    serde_json::from_value(json!({"rule":"extent","side":"bottom","ends":{"a":{"x":0.1,"y":0.9},"b":{"x":0.9,"y":0.9}}})).unwrap()
}
fn set(a: &TestApp) -> i64 {
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    rules.rule_add(t.id).unwrap()[0].id
}

#[test]
fn va3a_c17a_drawn_line_is_unplaced_draft_not_guide_line() {
    let (a, view, _) = fixture();
    let before = svc(&a).get(TYPE).unwrap().lines;
    let draft = svc(&a).draft_add(new(view, None)).unwrap();
    assert_eq!(draft.state, DraftState::Unplaced);
    assert_eq!(draft.dimension_id, None);
    assert_eq!(svc(&a).drafts(view, None).unwrap(), vec![draft]);
    assert_eq!(svc(&a).get(TYPE).unwrap().lines, before);
}

#[test]
fn va3a_c17b_wrong_dimension_and_off_canvas_end_refuse() {
    let (a, view, _) = fixture();
    let mut wrong = new(view, Some(99999));
    assert!(matches!(
        svc(&a).draft_add(wrong.clone()),
        Err(Error::NotFound(_))
    ));
    wrong.dimension_id = None;
    wrong.a.x = 1.1;
    assert_eq!(
        svc(&a).draft_add(wrong).unwrap_err().to_string(),
        "invalid_value: an end must lie on the drawing"
    );
    assert!(svc(&a).drafts(view, None).unwrap().is_empty());
}

#[test]
fn va3a_c17c_moving_end_clears_its_words_and_keeps_proposal() {
    let (a, view, dims) = fixture();
    let mut draft = new(view, Some(dims[0]));
    draft.a.words = Some("front edge".into());
    let draft = svc(&a).draft_add(draft).unwrap();
    let moved = svc(&a)
        .draft_update(
            draft.id,
            DraftPatch {
                a: Some(end(0.2, 0.9)),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(moved.a.words, None);
    let mut proposed = moved;
    proposed.state = DraftState::Proposed;
    let proposed = a.store().guide_draft_put(&proposed).unwrap();
    let changed = svc(&a)
        .draft_update(
            proposed.id,
            DraftPatch {
                placement: Some(LinePlacement::Across),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(changed.state, DraftState::Proposed);
    assert_eq!(changed.placement, LinePlacement::Across);
}

#[test]
fn va3a_c18a_confirm_writes_exact_spec_and_removes_draft() {
    let (a, view, dims) = fixture();
    let draft = svc(&a).draft_add(new(view, Some(dims[0]))).unwrap();
    let confirmed = svc(&a).draft_confirm(draft.id, spec()).unwrap();
    let line = confirmed
        .guide
        .lines
        .iter()
        .find(|l| l.id == confirmed.line_id)
        .unwrap();
    assert_eq!(line.dimension_id, dims[0]);
    assert_eq!(line.spec, spec());
    assert!(svc(&a).drafts(view, None).unwrap().is_empty());

    // The bottom already holds Width at row 0: a drawn sum and a drawn single on the bottom take
    // the next free rows (DR.4, VA-D12: the owner never picks a row).
    let mut sum = new(view, None);
    sum.sum_of = vec![dims[0], dims[2]];
    sum.kind = DraftKind::Sum;
    let draft = svc(&a).draft_add(sum).unwrap();
    let confirmed = svc(&a).draft_confirm(draft.id, spec()).unwrap();
    let sum_line = confirmed
        .guide
        .lines
        .iter()
        .find(|l| l.id == confirmed.line_id)
        .unwrap()
        .clone();
    let mut at_row_1 = spec();
    at_row_1.row = 1;
    at_row_1.sum_of = vec![dims[0], dims[2]];
    assert_eq!(sum_line.spec, at_row_1);

    let draft = svc(&a).draft_add(new(view, Some(dims[1]))).unwrap();
    let confirmed = svc(&a).draft_confirm(draft.id, spec()).unwrap();
    let depth = confirmed
        .guide
        .lines
        .iter()
        .find(|l| l.id == confirmed.line_id)
        .unwrap();
    assert_eq!(depth.dimension_id, dims[1]);
    let mut at_row_2 = spec();
    at_row_2.row = 2;
    assert_eq!(depth.spec, at_row_2);

    // A revision on the same side keeps its line's row.
    let depth_id = depth.id;
    let mut revised = new(view, Some(dims[1]));
    revised.line_id = Some(depth_id);
    let draft = svc(&a).draft_add(revised).unwrap();
    let mut moved = spec();
    moved.ends.as_mut().unwrap().a.x = 0.2;
    let confirmed = svc(&a).draft_confirm(draft.id, moved.clone()).unwrap();
    assert_eq!(confirmed.line_id, depth_id);
    let kept = confirmed
        .guide
        .lines
        .iter()
        .find(|l| l.id == depth_id)
        .unwrap();
    moved.row = 2;
    assert_eq!(kept.spec, moved);
}

#[test]
fn va3a_c18b_refused_duplicate_keeps_draft() {
    let (a, view, dims) = fixture();
    svc(&a).line_set(view, dims[0], spec()).unwrap();
    let draft = svc(&a).draft_add(new(view, Some(dims[0]))).unwrap();
    assert!(matches!(
        svc(&a).draft_confirm(draft.id, spec()),
        Err(Error::DimensionAlreadyInView)
    ));
    assert_eq!(svc(&a).drafts(view, None).unwrap(), vec![draft]);
}

#[test]
fn va3a_c18c_without_measurement_refuses_without_write() {
    let (a, view, _) = fixture();
    let draft = svc(&a).draft_add(new(view, None)).unwrap();
    assert_eq!(
        svc(&a)
            .draft_confirm(draft.id, spec())
            .unwrap_err()
            .to_string(),
        "invalid_value: pick a measurement first"
    );
    assert_eq!(svc(&a).drafts(view, None).unwrap(), vec![draft]);
    assert!(svc(&a).get(TYPE).unwrap().lines.is_empty());
}

#[test]
fn va3a_c18d_set_sum_and_revision_write_the_right_line_atomically() {
    let (a, view, dims) = fixture();
    let set_id = set(&a);
    let mut in_set = new(view, Some(dims[0]));
    in_set.set_id = Some(set_id);
    let draft = svc(&a).draft_add(in_set).unwrap();
    let confirmed = svc(&a).draft_confirm(draft.id, spec()).unwrap();
    assert!(
        confirmed
            .set_view
            .as_ref()
            .unwrap()
            .guide
            .lines
            .iter()
            .any(|l| l.id == confirmed.line_id)
    );
    assert!(svc(&a).get(TYPE).unwrap().lines.is_empty());

    let (a, view, dims) = fixture();
    let mut sum = new(view, None);
    sum.sum_of = vec![dims[0], dims[2]];
    sum.kind = DraftKind::Sum;
    let draft = svc(&a).draft_add(sum).unwrap();
    let confirmed = svc(&a).draft_confirm(draft.id, spec()).unwrap();
    let line = confirmed
        .guide
        .lines
        .iter()
        .find(|l| l.id == confirmed.line_id)
        .unwrap();
    assert!(line.dimension_id >= psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE);
    assert_eq!(line.spec.sum_of, vec![dims[0], dims[2]]);

    let (a, view, dims) = fixture();
    let original = svc(&a).line_set(view, dims[0], spec()).unwrap().lines[0].clone();
    let mut revised = new(view, Some(dims[0]));
    revised.line_id = Some(original.id);
    let draft = svc(&a).draft_add(revised).unwrap();
    let mut moved = spec();
    moved.ends.as_mut().unwrap().a.x = 0.2;
    let confirmed = svc(&a).draft_confirm(draft.id, moved.clone()).unwrap();
    assert_eq!(confirmed.line_id, original.id);
    assert_eq!(confirmed.guide.lines[0].spec, moved);

    let old = confirmed.guide.lines[0].clone();
    svc(&a)
        .line_set(view, dims[1], GuideLineSpec::extent(LineSide::Right))
        .unwrap();
    let mut changed = new(view, Some(dims[1]));
    changed.line_id = Some(old.id);
    let draft = svc(&a).draft_add(changed).unwrap();
    assert!(matches!(
        svc(&a).draft_confirm(draft.id, GuideLineSpec::extent(LineSide::Top)),
        Err(Error::DimensionAlreadyInView)
    ));
    assert!(
        svc(&a)
            .get(TYPE)
            .unwrap()
            .lines
            .iter()
            .any(|l| l.id == old.id)
    );
    assert!(
        svc(&a)
            .drafts(view, None)
            .unwrap()
            .iter()
            .any(|d| d.id == draft.id)
    );
    let depth = svc(&a)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.dimension_id == dims[1])
        .unwrap();
    svc(&a).line_remove(depth.id).unwrap();
    let confirmed = svc(&a)
        .draft_confirm(draft.id, GuideLineSpec::extent(LineSide::Top))
        .unwrap();
    assert_ne!(confirmed.line_id, old.id);
    assert!(
        confirmed
            .guide
            .lines
            .iter()
            .any(|l| l.dimension_id == dims[1])
    );
    assert!(
        !confirmed
            .guide
            .lines
            .iter()
            .any(|l| l.dimension_id == dims[0])
    );
}

#[test]
fn va3a_c19a_line_move_keeps_id_and_replaces_spec() {
    let (a, view, dims) = fixture();
    let before = svc(&a).line_set(view, dims[0], spec()).unwrap().lines[0].clone();
    let mut moved = spec();
    moved.ends.as_mut().unwrap().a.x = 0.25;
    let confirmed = svc(&a)
        .line_move(view, None, dims[0], moved.clone())
        .unwrap();
    assert_eq!(confirmed.line_id, before.id);
    assert_eq!(confirmed.guide.lines[0].spec, moved);
}

#[test]
fn va3a_c20a_dimension_view_and_set_delete_their_drafts_and_example() {
    let (a, view, dims) = fixture();
    let depth = svc(&a).draft_add(new(view, Some(dims[1]))).unwrap();
    let mut sum = new(view, None);
    sum.sum_of = vec![dims[0], dims[2]];
    sum.kind = DraftKind::Sum;
    let sum = svc(&a).draft_add(sum).unwrap();
    a.store()
        .view_example_set(&ViewExample {
            view_id: view,
            container_id: 1,
            state: ExampleState::Ready,
            drawing_sha: Some("abc".into()),
            source: None,
            reason: None,
            run_id: None,
            updated_at: 1,
        })
        .unwrap();
    svc(&a).dimension_remove(dims[1]).unwrap();
    assert!(
        !svc(&a)
            .drafts(view, None)
            .unwrap()
            .iter()
            .any(|d| d.id == depth.id)
    );
    svc(&a).dimension_remove(dims[2]).unwrap();
    assert!(
        !svc(&a)
            .drafts(view, None)
            .unwrap()
            .iter()
            .any(|d| d.id == sum.id)
    );
    svc(&a).draft_add(new(view, Some(dims[0]))).unwrap();
    svc(&a).view_remove(view).unwrap();
    assert!(a.store().guide_drafts(view, None).unwrap().is_empty());
    assert_eq!(a.store().view_example_get(view, 1).unwrap(), None);

    let (a, view, dims) = fixture();
    let set_id = set(&a);
    let mut in_set = new(view, Some(dims[0]));
    in_set.set_id = Some(set_id);
    svc(&a).draft_add(in_set).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    rules.rule_delete(set_id).unwrap();
    assert!(
        a.store()
            .guide_drafts(view, Some(set_id))
            .unwrap()
            .is_empty()
    );
}
