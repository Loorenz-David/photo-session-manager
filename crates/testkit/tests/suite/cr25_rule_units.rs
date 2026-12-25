//! CR25·U3 — units in set conditions (`plans/CR25_split_frame_and_rule_units.md` rows CR25·C9–C12;
//! `master_plan_corrections.md` §5 CU2–CU4; book 10G §16 decision 1, changelog D33): at
//! `TemplateRulesService::rule_condition_unit_set` / `default_units`, the set's `RuleView`, and the
//! shared session actions (`session_actions::start`, `fields`).
//!
//! Fixture: a fake shop; three definitions imported as the Shopify adapter builds them (Height,
//! Width, Depth Dimension: core type `Dimension`, `validations = {units: DIMENSION_UNITS,
//! unit_names: unit_names()}`); the "Sideboards" template with one shot and a set R; product SB
//! (`SB-190`, type "Sideboards") whose shop values are Height 76, Width 190, Depth 42 in
//! `CENTIMETERS`, in the shop's own shape (`type_map::from_platform_string`).
use std::collections::BTreeMap;

use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Preset, PresetField, Provenance},
        property_rule::TestKind,
        template::RuleView,
    },
    services::{
        requests::RequestOrigin,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::{
    commerce::shopify::type_map::{self, DIMENSION_UNITS},
    session_actions::{self, StartFrom},
};
use psm_testkit::TestApp;
use serde_json::{Value as Json, json};

const SHOP: &str = "shopify";
const HEIGHT: &str = "custom.height_dimension";
const WIDTH: &str = "custom.width_dimension";
const DEPTH: &str = "custom.depth_dimension";
const TYPE: &str = "Sideboards";

struct Fx {
    a: TestApp,
    /// The Sideboards template's id.
    t: i64,
    /// The set R's id.
    r: i64,
    /// SB's external id.
    sb: String,
}
impl Fx {
    fn rules(&self) -> TemplateRulesService<'_> {
        TemplateRulesService::new(
            self.a.store(),
            self.a.clock.as_ref(),
            &ImageOpsImpl,
            self.a.app.paths.root.join("templates"),
            Some(SHOP),
        )
    }
    fn handles(&self) -> psm_integrations::AppHandles {
        let mut h = self.a.app.handles();
        h.settings.integration = Some(json!({"kind": SHOP}));
        h.settings.sku_prefix = Some("PSM".into());
        h
    }
    /// R's conditions set as given; the rules.
    fn set(&self, conditions: Vec<ConditionInput>) -> Vec<RuleView> {
        self.rules()
            .rule_conditions_set(self.r, conditions)
            .unwrap()
    }
    fn r_view(&self) -> RuleView {
        self.rules()
            .rules(self.t)
            .unwrap()
            .into_iter()
            .find(|v| v.id == self.r)
            .unwrap()
    }
}

fn definition(key: &str, label: &str) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: CoreType::Dimension,
        choices: vec![],
        validations: json!({"units": DIMENSION_UNITS, "unit_names": type_map::unit_names()}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}
/// A Shopify dimension value as our code receives it.
fn shop_dimension(value: f64) -> Json {
    type_map::from_platform_string(
        CoreType::Dimension,
        "dimension",
        &format!(r#"{{"value":{value:.1},"unit":"CENTIMETERS"}}"#),
    )
}
fn cond(key: &str, test: TestKind, values: &[&str], unit: &str) -> ConditionInput {
    ConditionInput {
        key: key.into(),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: Some(unit.into()),
    }
}
fn width_gt(values: &[&str], unit: &str) -> ConditionInput {
    cond(WIDTH, TestKind::GreaterThan, values, unit)
}

fn fixture() -> Fx {
    let a = TestApp::with_fake_shop().unwrap();
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![
                definition(HEIGHT, "Height Dimension"),
                definition(WIDTH, "Width Dimension"),
                definition(DEPTH, "Depth Dimension"),
            ],
        )
        .unwrap();
    let sb = a.fake_shop().add_product("SB-190", "Oak sideboard", None);
    {
        let mut shop = a.fake_shop().state.lock().unwrap();
        shop.products
            .iter_mut()
            .find(|p| p.external_id == sb)
            .unwrap()
            .item_type = Some(TYPE.into());
        shop.values.insert(
            sb.clone(),
            vec![
                (HEIGHT.to_owned(), shop_dimension(76.0)),
                (WIDTH.to_owned(), shop_dimension(190.0)),
                (DEPTH.to_owned(), shop_dimension(42.0)),
            ],
        );
    }
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some(SHOP),
    );
    let r = rules.rule_add(t.id).unwrap().last().unwrap().id;
    drop(rules);
    Fx { a, t: t.id, r, sb }
}

/// R's condition 0 as stored: (values, unit).
fn stored(views: &[RuleView], r: i64) -> (Vec<String>, Option<String>) {
    let c = &views.iter().find(|v| v.id == r).unwrap().conditions[0].condition;
    (c.values.clone(), c.unit.clone())
}

// ---- CR25·C9: the unit change converts the numbers, in core (CU3) ----

#[test]
fn cr25_c9a_millimetres_to_centimetres() {
    let f = fixture();
    f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    let views = f
        .rules()
        .rule_condition_unit_set(f.r, 0, width_gt(&["1800"], "CENTIMETERS"), "MILLIMETERS")
        .unwrap();
    assert_eq!(
        stored(&views, f.r),
        (vec!["180".to_owned()], Some("CENTIMETERS".to_owned()))
    );
}

#[test]
fn cr25_c9b_centimetres_to_millimetres_between() {
    let f = fixture();
    f.set(vec![cond(
        WIDTH,
        TestKind::Between,
        &["120.5", "140"],
        "CENTIMETERS",
    )]);
    let views = f
        .rules()
        .rule_condition_unit_set(
            f.r,
            0,
            cond(WIDTH, TestKind::Between, &["120.5", "140"], "MILLIMETERS"),
            "CENTIMETERS",
        )
        .unwrap();
    assert_eq!(
        stored(&views, f.r),
        (
            vec!["1205".to_owned(), "1400".to_owned()],
            Some("MILLIMETERS".to_owned())
        )
    );
}

#[test]
fn cr25_c9c_millimetres_to_inches_rounded_at_four_places() {
    let f = fixture();
    f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    let views = f
        .rules()
        .rule_condition_unit_set(f.r, 0, width_gt(&["1800"], "INCHES"), "MILLIMETERS")
        .unwrap();
    assert_eq!(
        stored(&views, f.r),
        (vec!["70.8661".to_owned()], Some("INCHES".to_owned()))
    );
}

#[test]
fn cr25_c9d_a_unit_without_a_factor_keeps_the_number() {
    let f = fixture();
    f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    let views = f
        .rules()
        .rule_condition_unit_set(f.r, 0, width_gt(&["1800"], "FEET"), "MILLIMETERS")
        .unwrap();
    assert_eq!(
        stored(&views, f.r),
        (vec!["1800".to_owned()], Some("FEET".to_owned()))
    );
}

#[test]
fn cr25_c9e_a_from_unit_the_field_does_not_have_is_refused() {
    let f = fixture();
    let before = f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    let error = f
        .rules()
        .rule_condition_unit_set(f.r, 0, width_gt(&["1800"], "CENTIMETERS"), "OUNCES")
        .unwrap_err();
    assert!(
        matches!(&error, Error::InvalidValue(m) if m == "not one of the property's units"),
        "{error:?}"
    );
    assert_eq!(
        stored(&f.rules().rules(f.t).unwrap(), f.r),
        stored(&before, f.r)
    );
}

// ---- CR25·C10: the set's texts say the chosen unit (CU4) ----

#[test]
fn cr25_c10a_the_sets_name_and_sentence_say_centimetres() {
    let f = fixture();
    f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    f.rules()
        .rule_condition_unit_set(f.r, 0, width_gt(&["1800"], "CENTIMETERS"), "MILLIMETERS")
        .unwrap();
    let view = f.r_view();
    assert_eq!(view.display_name, "Width Dimension is greater than 180 cm");
    assert_eq!(
        view.sentence,
        "Sideboards where Width Dimension is greater than 180 cm"
    );
}

// ---- CR25·C11: the default unit (CU2) ----

/// Three Sideboards items with Width stored in the given units (values 100 each).
fn widths_in(f: &Fx, units: &[&str]) {
    for (n, unit) in units.iter().enumerate() {
        let item =
            f.a.items()
                .create_local(&format!("SB-{n}"), "Sideboard", TYPE, None)
                .unwrap()
                .0
                .id;
        f.a.attributes(Some(SHOP))
            .set_value(
                item,
                WIDTH,
                json!({"value": "100", "unit": unit}),
                Provenance::Human,
            )
            .unwrap();
    }
}
fn width_default(f: &Fx) -> Option<String> {
    let units: BTreeMap<String, String> = f.rules().default_units(TYPE).unwrap();
    units.get(WIDTH).cloned()
}

#[test]
fn cr25_c11a_the_unit_the_types_values_use_most() {
    let f = fixture();
    widths_in(&f, &["CENTIMETERS", "CENTIMETERS", "MILLIMETERS"]);
    assert_eq!(width_default(&f).as_deref(), Some("CENTIMETERS"));
}

#[test]
fn cr25_c11b_the_presets_default_unit_comes_first() {
    let f = fixture();
    widths_in(&f, &["CENTIMETERS", "CENTIMETERS", "MILLIMETERS"]);
    f.a.attributes(Some(SHOP))
        .presets_set(Preset {
            item_type: TYPE.into(),
            group: AttributeGroup::Details,
            layout: vec![PresetField {
                key: WIDTH.into(),
                default: Some(json!({"value": "100", "unit": "INCHES"})),
            }],
        })
        .unwrap();
    assert_eq!(width_default(&f).as_deref(), Some("INCHES"));
}

#[test]
fn cr25_c11c_else_the_fields_first_unit() {
    let f = fixture();
    assert_eq!(width_default(&f).as_deref(), Some("MILLIMETERS"));
}

// ---- CR25·C12: the owner's Sideboards case, end to end (CU4, D33) ----

/// SB's session started from the shop on the Mac: (session, `set_in_use` just after the start).
fn start_sb(f: &Fx) -> (i64, Option<String>) {
    let started = session_actions::start(
        &f.handles(),
        RequestOrigin::Mac,
        None,
        None,
        StartFrom::Shop {
            external_id: f.sb.clone(),
        },
    )
    .unwrap();
    // DS14 (10I MC-MT15): the start's answer no longer carries the set in use; read after it.
    (started.session_id, fields_set_in_use(f, started.session_id))
}
fn fields_set_in_use(f: &Fx, session: i64) -> Option<String> {
    session_actions::fields(&f.handles(), session)
        .unwrap()
        .set_in_use
}

#[test]
fn cr25_c12a_a_190_cm_sideboard_uses_the_width_set_in_millimetres() {
    let f = fixture();
    f.set(vec![width_gt(&["1800"], "MILLIMETERS")]);
    let (_, set_in_use) = start_sb(&f);
    assert_eq!(
        set_in_use.as_deref(),
        Some("Width Dimension is greater than 1800 mm")
    );
}

#[test]
fn cr25_c12b_a_76_cm_sideboard_is_not_under_700_mm() {
    let f = fixture();
    f.set(vec![
        width_gt(&["1800"], "MILLIMETERS"),
        cond(HEIGHT, TestKind::LessThan, &["700"], "MILLIMETERS"),
    ]);
    let (session, _) = start_sb(&f);
    assert_eq!(fields_set_in_use(&f, session), None);
}

#[test]
fn cr25_c12c_a_set_in_centimetres_applies() {
    let f = fixture();
    f.set(vec![width_gt(&["180"], "CENTIMETERS")]);
    let (session, _) = start_sb(&f);
    assert_eq!(
        fields_set_in_use(&f, session).as_deref(),
        Some("Width Dimension is greater than 180 cm")
    );
}

#[test]
fn cr25_c12d_the_shops_centimetres_are_read_in_millimetres() {
    let f = fixture();
    f.set(vec![
        width_gt(&["1800"], "MILLIMETERS"),
        cond(HEIGHT, TestKind::LessThan, &["800"], "MILLIMETERS"),
    ]);
    let (session, _) = start_sb(&f);
    assert_eq!(
        fields_set_in_use(&f, session).as_deref(),
        Some("Width Dimension is greater than 1800 mm and Height Dimension is less than 800 mm")
    );
}
