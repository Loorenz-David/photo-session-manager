//! CR20·U2 — a set's own photo, name and description for a type shot (`master_plan_corrections.md`
//! §5 OP1–OP5; book 10G §15 (1), (2)): rows CR20·C6–C9 at `TemplateRulesService`, the phone's view
//! and example route (`TestPhone`), the Mac's template view, the files in the template's folder
//! and the store at open.
//!
//! Fixture: template "Armchairs" with type shots Front (`f`, example `front.jpg`, name "Front") and
//! Back (`b`, example `back.jpg`, name "Back", description "Stand behind"); a set "Sets" (`s`, one
//! condition "Extensions is 2") that the active session's item matches (`s1`), and a second session
//! whose item matches no set (`s2`).
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::Shape,
        property_rule::TestKind,
        template::{Container, Presets, RuleShotView, ShotMark, Template},
    },
    ports::clock::Clock,
    services::{
        phone_view::{PhoneShot, phone_view},
        template_placement,
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, phone::TestPhone};
use serde_json::json;
use std::path::PathBuf;

const SHOP: &str = "shopify";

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
/// A JPEG source file `name` outside the templates folder.
fn image(a: &TestApp, name: &str, colour: [u8; 3]) -> PathBuf {
    let path = a.dir.path().join(name);
    std::fs::write(&path, SyntheticJpeg::rgb(64, 48, colour)).unwrap();
    path
}

struct F {
    a: TestApp,
    t: i64,
    f: i64,
    b: i64,
    s: i64,
    s1: i64,
    s2: i64,
}
impl F {
    fn new() -> Self {
        let a = TestApp::with_camera().unwrap();
        a.attributes(Some(SHOP))
            .import_definitions(
                SHOP,
                vec![Definition {
                    integration: SHOP.into(),
                    key: "custom.extensions".into(),
                    label: "Extensions".into(),
                    core_type: CoreType::Integer,
                    choices: Vec::new(),
                    validations: json!({}),
                    group: AttributeGroup::Details,
                    description: None,
                    writable: true,
                }],
            )
            .unwrap();
        let front = image(&a, "front.jpg", [200, 30, 30]);
        let back = image(&a, "back.jpg", [30, 200, 30]);
        let t = templates(&a).create("Armchairs").unwrap();
        templates(&a).container_add(t.id, Some(&front)).unwrap();
        let t = templates(&a).container_add(t.id, Some(&back)).unwrap();
        let (f, b) = (t.containers[0].id, t.containers[1].id);
        templates(&a).container_label_set(f, "Front", "").unwrap();
        templates(&a)
            .container_label_set(b, "Back", "Stand behind")
            .unwrap();
        let s = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
        rules(&a)
            .rule_conditions_set(
                s,
                vec![ConditionInput {
                    key: "custom.extensions".into(),
                    test: TestKind::Is,
                    values: vec!["2".into()],
                    unit: None,
                }],
            )
            .unwrap();
        rules(&a).rule_name_set(s, "Sets").unwrap();
        let (_, s2) = session(&a, "CR20-OTHER", false);
        let (_, s1) = session(&a, "CR20-SETS", true);
        Self {
            a,
            t: t.id,
            f,
            b,
            s,
            s1,
            s2,
        }
    }
    fn folder(&self) -> PathBuf {
        self.a
            .app
            .paths
            .root
            .join("templates")
            .join(self.t.to_string())
    }
    /// The Original as stored.
    fn original(&self) -> Template {
        templates(&self.a).get("Armchairs").unwrap().unwrap()
    }
    fn original_file(&self, id: i64) -> String {
        self.original()
            .containers
            .into_iter()
            .find(|c| c.id == id)
            .unwrap()
            .example_file
            .unwrap()
    }
    /// The set's view of shot `id`.
    fn shot(&self, id: i64) -> RuleShotView {
        rules(&self.a)
            .rules(self.t)
            .unwrap()
            .into_iter()
            .find(|r| r.id == self.s)
            .unwrap()
            .shots
            .into_iter()
            .find(|v| v.container.id == id)
            .unwrap()
    }
    /// The Mac's template view's container `id` in `session`.
    fn mac(&self, session: i64, id: i64) -> Container {
        template_placement::session_view_with_current(
            self.a.store(),
            self.a.app.camera_runtime.current_shots().as_ref(),
            self.a.clock.now_ms(),
            session,
        )
        .unwrap()
        .containers
        .into_iter()
        .find(|c| c.id == id)
        .unwrap()
    }
    /// The phone's shot `id` in `session`.
    fn phone(&self, session: i64, id: i64) -> PhoneShot {
        phone_view(
            self.a.store(),
            self.a.app.camera_runtime.current_shots().as_ref(),
            Shape::Square,
            Some(session),
            self.a.clock.now_ms(),
        )
        .unwrap()
        .session
        .unwrap()
        .shots
        .into_iter()
        .find(|s| s.container_id == id)
        .unwrap()
    }
    /// C6(a): the set gives Back `own.jpg`; the name of its copy.
    fn own_photo(&self) -> String {
        rules(&self.a)
            .rule_type_example_set(self.s, self.b, &image(&self.a, "own.jpg", [30, 30, 200]))
            .unwrap();
        let copy = self.shot(self.b).container.example_file.unwrap();
        assert_ne!(copy, self.original_file(self.b));
        copy
    }
    /// The bytes the phone's example route serves for container `id` of the active session.
    fn served(&self, phone: &TestPhone, token: &str, id: i64) -> (u16, Vec<u8>) {
        let url = phone.url(&format!(
            "/api/phone/v1/containers/{id}/example?pair={token}"
        ));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let response = reqwest::get(url).await.unwrap();
            let status = response.status().as_u16();
            (status, response.bytes().await.unwrap().to_vec())
        })
    }
    fn change_rows(&self) -> i64 {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM template_rule_changes WHERE rule_id=?1 AND container_id=?2",
                [self.s, self.b],
                |r| r.get(0),
            )
            .unwrap()
    }
}
/// A new "Armchairs" item (Extensions 2 when `matching`) and its session, made active.
fn session(a: &TestApp, sku: &str, matching: bool) -> (i64, i64) {
    let (item, opened) = a.items().create_local(sku, sku, "Armchairs", None).unwrap();
    if matching {
        a.attributes(Some(SHOP))
            .set_value(item.id, "custom.extensions", json!(2), Provenance::Human)
            .unwrap();
    }
    a.sessions().activate(opened.session.id).unwrap();
    (item.id, opened.session.id)
}
fn keep(left_out: bool, presets: Presets) -> ShotChangeInput {
    ShotChangeInput { left_out, presets }
}

// ---- CR20·C6: the set's photo, name and description show where the set is read (OP2, OP3) ----

#[test]
fn cr20_c6a_the_phone_shows_and_serves_the_sets_photo_only_for_the_set() {
    let x = F::new();
    let original = x.phone(x.s2, x.b);
    let copy = x.own_photo();
    let shot = x.phone(x.s1, x.b);
    assert!(shot.example);
    assert!(shot.example_version.is_some());
    assert_ne!(shot.example_version, original.example_version);
    let phone = TestPhone::start(&x.a);
    let token = phone.pair(&x.a);
    let (status, bytes) = x.served(&phone, &token, x.b);
    assert_eq!(status, 200);
    assert_eq!(bytes, std::fs::read(x.folder().join(&copy)).unwrap());
    x.a.sessions().activate(x.s2).unwrap();
    let (status, bytes) = x.served(&phone, &token, x.b);
    assert_eq!(status, 200);
    assert_eq!(
        bytes,
        std::fs::read(x.folder().join(x.original_file(x.b))).unwrap()
    );
    assert_eq!(x.phone(x.s2, x.b).example_version, original.example_version);
}

#[test]
fn cr20_c6b_the_macs_template_view_shows_the_sets_photo_only_for_the_set() {
    let x = F::new();
    let copy = x.own_photo();
    let mine = x.mac(x.s1, x.b);
    assert_eq!(mine.example_file.as_deref(), Some(copy.as_str()));
    assert!(x.folder().join(&copy).is_file());
    assert_eq!(x.mac(x.s2, x.b).example_file, Some(x.original_file(x.b)));
}

#[test]
fn cr20_c6c_the_sets_name_and_description_show_only_for_the_set() {
    let x = F::new();
    rules(&x.a)
        .rule_type_label_set(x.s, x.b, "Back, low", "Kneel")
        .unwrap();
    assert_eq!(x.phone(x.s1, x.b).name, "Back, low");
    let mine = x.mac(x.s1, x.b);
    assert_eq!(
        (mine.name.as_deref(), mine.description.as_deref()),
        (Some("Back, low"), Some("Kneel"))
    );
    assert_eq!(x.phone(x.s2, x.b).name, "Back");
    let other = x.mac(x.s2, x.b);
    assert_eq!(
        (other.name.as_deref(), other.description.as_deref()),
        (Some("Back"), Some("Stand behind"))
    );
}

#[test]
fn cr20_c6d_a_blank_name_and_description_follow_the_original() {
    let x = F::new();
    let zoom = Presets {
        zoom: 30,
        ..x.original().containers[1].presets.clone()
    };
    rules(&x.a)
        .rule_shot_set(x.s, x.b, keep(false, zoom))
        .unwrap();
    rules(&x.a)
        .rule_type_label_set(x.s, x.b, "Back, low", "Kneel")
        .unwrap();
    rules(&x.a).rule_type_label_set(x.s, x.b, "  ", "").unwrap();
    let mine = x.mac(x.s1, x.b);
    assert_eq!(
        (mine.name.as_deref(), mine.description.as_deref()),
        (Some("Back"), Some("Stand behind"))
    );
    assert_eq!(x.phone(x.s1, x.b).name, "Back");
    let stored: (Option<String>, Option<String>) = rusqlite::Connection::open(x.a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT name, description FROM template_rule_changes WHERE rule_id=?1 AND container_id=?2",
            [x.s, x.b],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(stored, (None, None));
}

// ---- CR20·C7: the editor's view and the preset writes keep the set's own values (OP3) ----

#[test]
fn cr20_c7a_a_photo_alone_marks_the_shot_changed() {
    let x = F::new();
    x.own_photo();
    let shot = x.shot(x.b);
    assert_eq!(shot.mark, ShotMark::Changed);
    assert!(shot.own_example);
    assert_eq!(shot.own_name, None);
}

#[test]
fn cr20_c7b_a_preset_write_keeps_the_sets_photo_name_and_description() {
    let x = F::new();
    let copy = x.own_photo();
    rules(&x.a)
        .rule_type_label_set(x.s, x.b, "Back, low", "Kneel")
        .unwrap();
    let zoom = Presets {
        zoom: 30,
        ..x.original().containers[1].presets.clone()
    };
    rules(&x.a)
        .rule_shot_set(x.s, x.b, keep(false, zoom))
        .unwrap();
    let back = x.mac(x.s1, x.b);
    assert_eq!(back.example_file.as_deref(), Some(copy.as_str()));
    assert_eq!(
        (back.name.as_deref(), back.description.as_deref()),
        (Some("Back, low"), Some("Kneel"))
    );
    assert_eq!(back.presets.zoom, 30);
}

#[test]
fn cr20_c7c_bringing_a_shot_back_restores_the_sets_photo() {
    let x = F::new();
    let copy = x.own_photo();
    let presets = x.original().containers[1].presets.clone();
    rules(&x.a)
        .rule_shot_set(x.s, x.b, keep(true, presets.clone()))
        .unwrap();
    rules(&x.a)
        .rule_shot_set(x.s, x.b, keep(false, presets))
        .unwrap();
    assert_eq!(
        x.mac(x.s1, x.b).example_file.as_deref(),
        Some(copy.as_str())
    );
}

// ---- CR20·C8: no path that drops the set's photo leaves its copy (OP4) ----

#[test]
fn cr20_c8a_use_the_originals_photo_removes_the_copy_and_the_row() {
    let x = F::new();
    let copy = x.own_photo();
    rules(&x.a).rule_type_example_reset(x.s, x.b).unwrap();
    assert_eq!(x.mac(x.s1, x.b).example_file, Some(x.original_file(x.b)));
    assert!(!x.folder().join(&copy).exists());
    assert_eq!(x.shot(x.b).mark, ShotMark::Template);
    assert_eq!(x.change_rows(), 0);
}

#[test]
fn cr20_c8b_a_second_replace_removes_the_first_copy() {
    let x = F::new();
    let first = x.own_photo();
    rules(&x.a)
        .rule_type_example_set(x.s, x.b, &image(&x.a, "other.jpg", [120, 120, 0]))
        .unwrap();
    assert!(!x.folder().join(&first).exists());
    let second = x.shot(x.b).container.example_file.unwrap();
    let phone = TestPhone::start(&x.a);
    let token = phone.pair(&x.a);
    let (status, bytes) = x.served(&phone, &token, x.b);
    assert_eq!(status, 200);
    assert_eq!(bytes, std::fs::read(x.folder().join(second)).unwrap());
}

#[test]
fn cr20_c8c_deleting_the_set_removes_its_copy_only() {
    let x = F::new();
    let copy = x.own_photo();
    rules(&x.a).rule_delete(x.s).unwrap();
    assert!(!x.folder().join(&copy).exists());
    assert!(x.folder().join(x.original_file(x.f)).is_file());
    assert!(x.folder().join(x.original_file(x.b)).is_file());
}

#[test]
fn cr20_c8d_removing_the_type_shot_removes_the_sets_copy() {
    let x = F::new();
    let copy = x.own_photo();
    templates(&x.a).container_remove(x.b).unwrap();
    assert!(!x.folder().join(&copy).exists());
}

// ---- CR20·C9: an older database (OP1) ----

#[test]
fn cr20_c9a_an_older_database_gains_the_columns_and_reads_none() {
    let mut x = F::new();
    let presets = x.original().containers[1].presets.clone();
    rules(&x.a)
        .rule_shot_set(x.s, x.b, keep(true, presets))
        .unwrap();
    {
        let conn = rusqlite::Connection::open(x.a.app.paths.db()).unwrap();
        for column in ["example_file", "name", "description"] {
            conn.execute(
                &format!("ALTER TABLE template_rule_changes DROP COLUMN {column}"),
                [],
            )
            .unwrap();
        }
    }
    x.a.kill_and_restart().unwrap();
    let conn = rusqlite::Connection::open(x.a.app.paths.db()).unwrap();
    let columns: Vec<String> = conn
        .prepare("PRAGMA table_info(template_rule_changes)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    for column in ["example_file", "name", "description"] {
        assert!(columns.contains(&column.to_owned()), "{columns:?}");
    }
    let mut changes = Vec::new();
    x.a.store()
        .transaction(&mut |tx| {
            changes = tx.template_rules(x.t)?.remove(0).changes;
            Ok(())
        })
        .unwrap();
    let change = changes.iter().find(|c| c.container_id == x.b).unwrap();
    assert!(change.left_out);
    assert_eq!(
        (&change.example_file, &change.name, &change.description),
        (&None, &None, &None)
    );
}
