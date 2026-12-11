//! CR34·U2 — lengths in centimetres in the Dimensions guide, and changing a dimension's field (book
//! `08D` §19 rules 1–2; `master_plan_corrections.md` §5 LC3, LC4): rows CR34·C7, C9, C10; CR34·U3
//! adds C13. The shop's definitions plus the `measurements` lengths the owner moved to (decimals in
//! cm, the extensions a list) and the old Width Dimension field, renamed "Width (deprecated)".
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Form},
        dimension_guide::{DimensionGuide, GuideEntity, GuideLineSpec, LineSide},
    },
    services::{
        dimension_guide::DimensionGuideService, template_rules::TemplateRulesService,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fixtures::definitions::shop_definitions};
use serde_json::{Value as Json, json};

const SHOP: &str = "shopify";
const CHAIRS: &str = "Chairs";
const TABLES: &str = "Tables";
const OLD_WIDTH: &str = "custom.width_dimension";
const WIDTH: &str = "measurements.width";
const DEPTH: &str = "measurements.depth";
const EXTENSIONS: &str = "measurements.extensions";
const QUANTITY: &str = "custom.extensions_quantity";

fn def(key: &str, label: &str, core_type: CoreType, validations: Json) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations,
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

/// The definitions of the plan's boundary (U2 "Boundary for C7, C9, C10").
pub fn definitions() -> Vec<Definition> {
    let mut defs: Vec<Definition> = shop_definitions()
        .into_iter()
        .filter(|d| d.key != OLD_WIDTH)
        .collect();
    defs.push(def(
        OLD_WIDTH,
        "Width (deprecated)",
        CoreType::Dimension,
        json!({"units": ["cm"], "unit_names": {"cm": "cm"}, "unit_lengths_dmm": {"cm": 100}}),
    ));
    defs.push(def(WIDTH, "Width", CoreType::Decimal, json!({})));
    defs.push(def(DEPTH, "Depth", CoreType::Decimal, json!({})));
    defs.push(def(
        EXTENSIONS,
        "Extensions",
        CoreType::DecimalList,
        json!({"min": "0"}),
    ));
    defs
}

fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let defs = definitions();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions(SHOP, &defs))
        .unwrap();
    a
}

fn guide(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}

fn rules(a: &TestApp) -> TemplateRulesService<'_> {
    TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some(SHOP),
    )
}

/// A template of `item_type` with one shot and one set; (the shot, the set).
fn template_with_set(a: &TestApp, item_type: &str) -> (i64, i64) {
    let t = templates(a).create(item_type).unwrap();
    let t = templates(a).container_add(t.id, None).unwrap();
    let set = rules(a).rule_add(t.id).unwrap()[0].id;
    (t.containers[0].id, set)
}

fn spec(value: Json) -> GuideLineSpec {
    serde_json::from_value(value).unwrap()
}

// ---------------------------------------------------------------------------------------------
// C7: the fields a guide offers

#[test]
fn cr34_c7a_the_guide_offers_dimension_decimal_and_decimal_list_fields() {
    let a = app();
    let fields = guide(&a).fields().unwrap();
    let ours: Vec<(&str, CoreType)> = fields
        .iter()
        .filter(|f| [OLD_WIDTH, WIDTH, DEPTH, EXTENSIONS].contains(&f.key.as_str()))
        .map(|f| (f.key.as_str(), f.core_type))
        .collect();
    assert_eq!(
        ours,
        vec![
            (OLD_WIDTH, CoreType::Dimension),
            (DEPTH, CoreType::Decimal),
            (EXTENSIONS, CoreType::DecimalList),
            (WIDTH, CoreType::Decimal),
        ]
    );
    let keys: Vec<&str> = fields.iter().map(|f| f.key.as_str()).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted, "ordered by key");
    assert!(!keys.contains(&QUANTITY));
    assert!(!keys.contains(&"custom.designer"), "a text field");
}

#[test]
fn cr34_c7b_a_decimal_is_added_an_integer_is_refused() {
    let a = app();
    let added = guide(&a).dimension_add(CHAIRS, WIDTH).unwrap();
    assert_eq!(
        added
            .dimensions
            .iter()
            .map(|d| d.attribute_key.as_str())
            .collect::<Vec<_>>(),
        vec![WIDTH]
    );
    assert!(matches!(
        guide(&a).dimension_add(CHAIRS, QUANTITY),
        Err(Error::NotADimensionField(key)) if key == QUANTITY
    ));
}

// ---------------------------------------------------------------------------------------------
// C9: the form marks a guide length

fn form_definition(a: &TestApp, item_type: &str, key: &str) -> Definition {
    let (item, _) = a
        .items()
        .create_local(&format!("C9-{key}"), "Piece", item_type, None)
        .unwrap();
    let form: Form = a.attributes(Some(SHOP)).form_get(item.id).unwrap();
    form.groups
        .iter()
        .flat_map(|g| g.fields.iter())
        .find(|f| f.definition.key == key)
        .unwrap_or_else(|| panic!("no form field {key}"))
        .definition
        .clone()
}

#[test]
fn cr34_c9a_a_decimal_in_any_guide_is_marked_a_length() {
    let a = app();
    guide(&a).dimension_add(CHAIRS, WIDTH).unwrap();
    let width = form_definition(&a, TABLES, WIDTH);
    assert_eq!(width.validations["length_cm"], json!(true));
}

#[test]
fn cr34_c9b_a_decimal_no_guide_uses_and_a_dimension_are_not_marked() {
    let a = app();
    guide(&a).dimension_add(CHAIRS, OLD_WIDTH).unwrap();
    let depth = form_definition(&a, TABLES, DEPTH);
    assert_eq!(depth.validations.get("length_cm"), None);
    let old = form_definition(&a, TABLES, OLD_WIDTH);
    assert_eq!(old.validations.get("length_cm"), None);
}

#[test]
fn cr34_c9c_a_sets_own_dimension_counts() {
    let a = app();
    let (_, set) = template_with_set(&a, TABLES);
    guide(&a).set_dimension_add(set, EXTENSIONS).unwrap();
    let extensions = form_definition(&a, CHAIRS, EXTENSIONS);
    assert_eq!(extensions.validations["length_cm"], json!(true));
}

// ---------------------------------------------------------------------------------------------
// C10: changing a dimension's field

struct Chairs {
    a: TestApp,
    width: i64,
    depth: i64,
    front: i64,
    side: i64,
    set: i64,
}

/// Chairs: Width (the old Dimension field, hint "across the seat", optional) with an `extent` line on
/// Front and a `spots` line on Side; Depth (`measurements.depth`) second.
fn chairs() -> Chairs {
    let a = app();
    let (shot, set) = template_with_set(&a, CHAIRS);
    let s = guide(&a);
    s.view_add(CHAIRS, "Front", Some(shot), None).unwrap();
    let g = s.view_add(CHAIRS, "Side", Some(shot), None).unwrap();
    let (front, side) = (g.views[0].id, g.views[1].id);
    s.dimension_add(CHAIRS, OLD_WIDTH).unwrap();
    let g = s.dimension_add(CHAIRS, DEPTH).unwrap();
    let (width, depth) = (g.dimensions[0].id, g.dimensions[1].id);
    s.dimension_update(width, None, Some("across the seat".into()), false)
        .unwrap();
    s.line_set(front, width, GuideLineSpec::extent(LineSide::Bottom))
        .unwrap();
    s.line_set(
        side,
        width,
        spec(json!({"rule":"spots","a":{"spot":"seat left"},"b":{"spot":"seat right"},"side":"bottom","row":1})),
    )
    .unwrap();
    Chairs {
        a,
        width,
        depth,
        front,
        side,
        set,
    }
}

fn lines_of(g: &DimensionGuide, dimension: i64) -> Vec<(i64, i64, Json)> {
    g.lines
        .iter()
        .filter(|l| l.dimension_id == dimension)
        .map(|l| (l.id, l.view_id, serde_json::to_value(&l.spec).unwrap()))
        .collect()
}

#[test]
fn cr34_c10a_the_field_changes_and_everything_else_stays() {
    let c = chairs();
    let before = guide(&c.a).get(CHAIRS).unwrap();
    let after = guide(&c.a).dimension_field(c.width, WIDTH).unwrap();
    let old = before.dimensions.iter().find(|d| d.id == c.width).unwrap();
    let new = after.dimensions.iter().find(|d| d.id == c.width).unwrap();
    assert_eq!(
        (
            new.id,
            new.position,
            new.hint.as_deref(),
            new.required,
            new.label.as_deref(),
            new.attribute_key.as_str(),
            new.field_missing
        ),
        (
            c.width,
            old.position,
            Some("across the seat"),
            false,
            None,
            WIDTH,
            false
        )
    );
    assert_eq!(after.dimensions[0].id, c.width, "Width stays first");
    assert_eq!(after.dimensions[1].id, c.depth, "Depth stays second");
    assert_eq!(lines_of(&after, c.width), lines_of(&before, c.width));
    assert_eq!(lines_of(&after, c.width).len(), 2);
}

#[test]
fn cr34_c10b_the_lines_of_a_set_stay() {
    let c = chairs();
    let s = guide(&c.a);
    let mut row1 = GuideLineSpec::extent(LineSide::Bottom);
    row1.row = 1;
    s.set_line_set(c.set, c.front, c.width, row1).unwrap();
    s.set_leave_out(c.set, GuideEntity::View, c.side).unwrap();
    let before = s.set_get(CHAIRS, c.set).unwrap();
    s.dimension_field(c.width, WIDTH).unwrap();
    let after = s.set_get(CHAIRS, c.set).unwrap();
    let front_line = |v: &psm_core::domain::dimension_guide::GuideSetView| {
        v.guide
            .lines
            .iter()
            .find(|l| l.view_id == c.front && l.dimension_id == c.width)
            .map(|l| l.spec.row)
    };
    assert_eq!(front_line(&after), Some(1));
    assert_eq!(front_line(&after), front_line(&before));
    assert!(after.guide.views.iter().all(|v| v.id != c.side));
    assert_eq!(
        after
            .left_out
            .views
            .iter()
            .map(|v| v.id)
            .collect::<Vec<_>>(),
        vec![c.side]
    );
}

#[test]
fn cr34_c10c_the_label_follows_only_when_it_was_the_old_fields_own_name() {
    let c = chairs();
    let s = guide(&c.a);
    s.dimension_update(
        c.width,
        Some("Width (deprecated)".into()),
        Some("across the seat".into()),
        false,
    )
    .unwrap();
    let g = s.dimension_field(c.width, WIDTH).unwrap();
    assert_eq!(g.dimensions[0].label, None);

    let c = chairs();
    let s = guide(&c.a);
    s.dimension_update(
        c.width,
        Some("Seat width".into()),
        Some("across the seat".into()),
        false,
    )
    .unwrap();
    let g = s.dimension_field(c.width, WIDTH).unwrap();
    assert_eq!(g.dimensions[0].label.as_deref(), Some("Seat width"));
}

#[test]
fn cr34_c10d_a_sets_own_dimension_changes_its_field() {
    let c = chairs();
    let s = guide(&c.a);
    let view = s
        .set_dimension_add(c.set, "custom.extension_dimension")
        .unwrap();
    let id = view
        .guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "custom.extension_dimension")
        .unwrap()
        .id;
    s.set_line_add(c.set, c.front, id).unwrap();
    let before = s.set_get(CHAIRS, c.set).unwrap();
    let after = s.set_dimension_field(c.set, id, EXTENSIONS).unwrap();
    let dimension = after.guide.dimensions.iter().find(|d| d.id == id).unwrap();
    assert_eq!(dimension.attribute_key, EXTENSIONS);
    assert_eq!(lines_of(&after.guide, id), lines_of(&before.guide, id));
    assert_eq!(lines_of(&after.guide, id).len(), 1);
}

#[test]
fn cr34_c10e_a_taken_or_ineligible_key_is_refused_and_nothing_changes() {
    let c = chairs();
    let s = guide(&c.a);
    let before = s.get(CHAIRS).unwrap();
    assert!(matches!(
        s.dimension_field(c.width, DEPTH),
        Err(Error::InvalidValue(text)) if text.contains(DEPTH)
    ));
    assert!(matches!(
        s.dimension_field(c.width, QUANTITY),
        Err(Error::NotADimensionField(key)) if key == QUANTITY
    ));
    assert_eq!(s.get(CHAIRS).unwrap(), before);
}

// ---------------------------------------------------------------------------------------------
// C13 (CR34·U3): which dimensions take the `parts` rule

/// A Tables guide with Width (decimal) and Extensions (list) and a view Front: (guide, Front,
/// Width's dimension, Extensions' dimension). Front's starting lines hold Width at the bottom.
fn tables_guide(a: &TestApp) -> (DimensionGuide, i64, i64, i64) {
    let g = guide(a);
    g.dimension_add(TABLES, WIDTH).unwrap();
    let got = g.dimension_add(TABLES, EXTENSIONS).unwrap();
    let width = got
        .dimensions
        .iter()
        .find(|d| d.attribute_key == WIDTH)
        .unwrap()
        .id;
    let ext = got
        .dimensions
        .iter()
        .find(|d| d.attribute_key == EXTENSIONS)
        .unwrap()
        .id;
    let got = g.view_add(TABLES, "Front", None, None).unwrap();
    let front = got.views[0].id;
    (got, front, width, ext)
}

#[test]
fn cr34_c13a_a_list_dimension_takes_the_parts_rule() {
    let a = app();
    let (_, front, _, ext) = tables_guide(&a);
    let got = guide(&a)
        .line_set(
            front,
            ext,
            spec(json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0})),
        )
        .unwrap();
    let line = got
        .lines
        .iter()
        .find(|l| l.view_id == front && l.dimension_id == ext)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&line.spec).unwrap(),
        json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0,
               "direction":"straight","flip":false})
    );
}

#[test]
fn cr34_c13b_refused_specs() {
    let a = app();
    let (_, front, width, ext) = tables_guide(&a);
    let g = guide(&a);
    let refused = |dimension: i64, value: Json| match g.line_set(front, dimension, spec(value)) {
        Err(Error::InvalidValue(text)) => text,
        other => panic!("expected a refusal, got {other:?}"),
    };
    assert_eq!(
        refused(
            width,
            json!({"rule":"parts","part":"extension","total":false,"side":"top","row":1})
        ),
        "repeated parts need a list field"
    );
    assert_eq!(
        refused(ext, json!({"rule":"extent","side":"top","row":0})),
        "a list field is drawn as repeated parts"
    );
    assert_eq!(
        refused(
            ext,
            json!({"rule":"parts","part":"  ","total":false,"side":"top","row":0})
        ),
        "a part needs a name"
    );
    assert_eq!(
        refused(
            ext,
            json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0,
                   "direction":"aligned"})
        ),
        "repeated parts are straight"
    );
}

#[test]
fn cr34_c13c_adding_a_list_dimension_makes_a_parts_line() {
    let a = app();
    let (got, front, width, ext) = tables_guide(&a);
    assert!(
        got.lines.iter().any(|l| l.view_id == front
            && l.dimension_id == width
            && l.spec.side == LineSide::Bottom),
        "a width line at the bottom"
    );
    assert!(
        got.dimensions
            .iter()
            .find(|d| d.id == ext)
            .unwrap()
            .label
            .is_none()
    );
    let got = guide(&a).line_add(front, ext).unwrap();
    let line = got
        .lines
        .iter()
        .find(|l| l.view_id == front && l.dimension_id == ext)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&line.spec).unwrap(),
        json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0,
               "direction":"straight","flip":false})
    );
}
