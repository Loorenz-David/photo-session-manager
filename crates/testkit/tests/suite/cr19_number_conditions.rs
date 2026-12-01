//! CR19·U4 — number conditions (book 10G §14; `master_plan_corrections.md` §5 NC3, NC5, NC8): rows
//! CR19·C10(c), C11(a)–(d), C12(a). Fixtures copy `cr11_all_fields.rs`: the shop definitions of a
//! Table (the owner's Quantity 1–10 and Extension Quantity 1–8 choice fields, a mixed choice, two
//! text fields, an integer and a boolean) and a template "Table".
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        property_rule::TestKind,
        template::Template,
    },
    services::{
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::json;

const SHOP: &str = "shopify";
const QUANTITY: &str = "custom.quantity";
const EXTENSION_QUANTITY: &str = "custom.extension_quantity";
const SHAPE: &str = "custom.shape";
const MIXED: &str = "custom.mixed";
const WIDTH_TEXT: &str = "custom.width_text";
const NOTES: &str = "custom.notes";
const EXTENSIONS: &str = "custom.extensions";
const FOLDING: &str = "custom.folding";
/// CR17's `TestKind` names: what an older build reads.
const OLD_TESTS: [&str; 7] = [
    "any_of", "yes", "no", "is", "at_least", "at_most", "between",
];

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
fn def(key: &str, label: &str, kind: CoreType, choices: &[&str]) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: kind,
        choices: choices.iter().map(|c| (*c).to_owned()).collect(),
        validations: json!({}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}
fn numbers(n: u32) -> Vec<String> {
    (1..=n).map(|i| i.to_string()).collect()
}
/// The Table's shop fields (C12(a)'s list), with "120" and "80,5" saved for the width text.
fn shop(a: &TestApp) {
    let ten = numbers(10);
    let eight = numbers(8);
    let refs = |v: &[String]| {
        v.iter()
            .map(String::as_str)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let mut quantity = def(QUANTITY, "Quantity", CoreType::Choice, &[]);
    quantity.choices = refs(&ten);
    let mut extension = def(
        EXTENSION_QUANTITY,
        "Extension Quantity",
        CoreType::Choice,
        &[],
    );
    extension.choices = refs(&eight);
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![
                quantity,
                extension,
                def(SHAPE, "Shape", CoreType::Choice, &["Round", "Oval"]),
                def(MIXED, "Mixed", CoreType::Choice, &["1", "many"]),
                def(WIDTH_TEXT, "Width text", CoreType::Text, &[]),
                def(NOTES, "Notes text", CoreType::Text, &[]),
                def(EXTENSIONS, "Extensions", CoreType::Integer, &[]),
                def(FOLDING, "Folding", CoreType::Boolean, &[]),
            ],
        )
        .unwrap();
    for saved in ["120", "80,5"] {
        a.attributes(Some(SHOP))
            .saved_value_add("Table", WIDTH_TEXT, json!(saved))
            .unwrap();
    }
}
fn table(a: &TestApp) -> Template {
    templates(a).create("Table").unwrap()
}
fn on(key: &str, test: TestKind, values: &[&str]) -> ConditionInput {
    ConditionInput {
        key: key.into(),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: None,
    }
}
fn new_rule(a: &TestApp, t: &Template) -> i64 {
    rules(a).rule_add(t.id).unwrap().last().unwrap().id
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn fixture() -> (TestApp, Template) {
    let a = TestApp::with_camera().unwrap();
    shop(&a);
    let t = table(&a);
    (a, t)
}
/// The set's conditions as read back: (test, values).
fn read_back(a: &TestApp, t: &Template, r: i64) -> Vec<(TestKind, Vec<String>)> {
    rules(a)
        .rules(t.id)
        .unwrap()
        .into_iter()
        .find(|v| v.id == r)
        .unwrap()
        .conditions
        .into_iter()
        .map(|c| (c.condition.test, c.condition.values))
        .collect()
}
fn refused(result: psm_core::Result<impl std::fmt::Debug>) -> String {
    match result {
        Err(Error::InvalidValue(message)) => message,
        other => panic!("not refused: {other:?}"),
    }
}

// ---------------------------------------------------------------- CR19·C10(c): the service validates

#[test]
fn cr19_c10c_the_service_validates_number_conditions() {
    let (a, t) = fixture();
    let r = new_rule(&a, &t);
    rules(&a)
        .rule_conditions_set(
            r,
            vec![on(EXTENSION_QUANTITY, TestKind::GreaterThan, &["2,5"])],
        )
        .unwrap();
    assert_eq!(
        read_back(&a, &t, r),
        vec![(TestKind::GreaterThan, vec!["2.5".to_owned()])]
    );
    assert_eq!(
        refused(rules(&a).rule_conditions_set(
            r,
            vec![on(EXTENSION_QUANTITY, TestKind::GreaterThan, &["many"])]
        )),
        "not a number"
    );
    assert_eq!(
        refused(rules(&a).rule_conditions_set(r, vec![on(FOLDING, TestKind::GreaterThan, &["1"])])),
        "the condition does not fit the property"
    );
}

// ---------------------------------------------------------------- CR19·C11: storage and older builds

fn stored(a: &TestApp, r: i64) -> Vec<(String, Option<String>)> {
    db(a)
        .prepare(
            "SELECT test, test_exact FROM template_rule_conditions WHERE rule_id=?1 ORDER BY position",
        )
        .unwrap()
        .query_map([r], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}
fn three(a: &TestApp, t: &Template) -> i64 {
    let r = new_rule(a, t);
    rules(a)
        .rule_conditions_set(
            r,
            vec![
                on(EXTENSION_QUANTITY, TestKind::GreaterThan, &["2"]),
                on(EXTENSION_QUANTITY, TestKind::LessThan, &["5"]),
                on(QUANTITY, TestKind::Is, &["2"]),
            ],
        )
        .unwrap();
    r
}

#[test]
fn cr19_c11a_stored_and_read_back() {
    let (a, t) = fixture();
    let r = three(&a, &t);
    assert_eq!(
        stored(&a, r),
        vec![
            ("at_least".to_owned(), Some("greater_than".to_owned())),
            ("at_most".to_owned(), Some("less_than".to_owned())),
            ("is".to_owned(), None),
        ]
    );
    let tests: Vec<TestKind> = read_back(&a, &t, r).into_iter().map(|(t, _)| t).collect();
    assert_eq!(
        tests,
        vec![TestKind::GreaterThan, TestKind::LessThan, TestKind::Is]
    );
}

#[test]
fn cr19_c11b_a_row_as_an_older_build_writes_it() {
    let (a, t) = fixture();
    let r = new_rule(&a, &t);
    db(&a)
        .execute(
            "INSERT INTO template_rule_conditions(rule_id, position, integration, key, kind, test, rule_values, unit) \
             VALUES (?1, 1, ?2, ?3, 'integer', 'at_least', '[\"2\"]', NULL)",
            rusqlite::params![r, SHOP, EXTENSIONS],
        )
        .unwrap();
    assert_eq!(
        read_back(&a, &t, r),
        vec![(TestKind::AtLeast, vec!["2".to_owned()])]
    );
}

#[test]
fn cr19_c11c_an_older_build_can_read_every_row() {
    let (a, t) = fixture();
    three(&a, &t);
    let tests: Vec<String> = db(&a)
        .prepare("SELECT test FROM template_rule_conditions")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(tests.len(), 3);
    for test in &tests {
        assert!(OLD_TESTS.contains(&test.as_str()), "{test}");
    }
}

#[test]
fn cr19_c11d_the_column_is_added_once() {
    let (a, t) = fixture();
    let r = new_rule(&a, &t);
    rules(&a)
        .rule_conditions_set(r, vec![on(QUANTITY, TestKind::Is, &["2"])])
        .unwrap();
    let conn = db(&a);
    conn.execute(
        "ALTER TABLE template_rule_conditions DROP COLUMN test_exact",
        [],
    )
    .unwrap();
    let row = |conn: &Connection| -> (i64, String, String, String, String) {
        conn.query_row(
            "SELECT rule_id, key, kind, test, rule_values FROM template_rule_conditions",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap()
    };
    let before = row(&conn);
    psm_infra::sqlite::ensure::ensure_template_rule_tables(&conn).unwrap();
    psm_infra::sqlite::ensure::ensure_template_rule_tables(&conn).unwrap();
    let columns: Vec<String> = conn
        .prepare("PRAGMA table_info(template_rule_conditions)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        columns.iter().filter(|c| *c == "test_exact").count(),
        1,
        "{columns:?}"
    );
    assert_eq!(row(&conn), before);
}

// ---------------------------------------------------------------- CR19·C12(a): which fields are numeric

#[test]
fn cr19_c12a_which_fields_are_numeric() {
    let (a, _t) = fixture();
    assert_eq!(
        rules(&a).numeric_keys("Table").unwrap(),
        vec![QUANTITY, EXTENSION_QUANTITY, WIDTH_TEXT, EXTENSIONS]
    );
}
