use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{GuideEntity, GuideLineSpec, GuideMark, LineSide},
    },
    services::{
        dimension_guide::DimensionGuideService, template_rules::TemplateRulesService,
        templates::TemplatesService,
    },
};
use psm_infra::{imaging::ImageOpsImpl, sqlite::store::SqliteStore};
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::json;

const TYPE: &str = "Sideboards";
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let defs = [
        ("custom.height_dimension", "Height", CoreType::Dimension),
        ("custom.width_dimension", "Width", CoreType::Dimension),
        ("custom.depth_dimension", "Depth", CoreType::Dimension),
        (
            "custom.extension_dimension",
            "Extension",
            CoreType::Dimension,
        ),
        ("custom.designer", "Designer", CoreType::Text),
    ]
    .into_iter()
    .map(|(key, label, core_type)| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations: if core_type == CoreType::Dimension {
            json!({"unit_lengths_dmm":{"CENTIMETERS":100},"unit_names":{"cm":"CENTIMETERS"}})
        } else {
            json!({})
        },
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
        Some("shopify"),
    )
}
struct Fx {
    a: TestApp,
    set: i64,
    shots: Vec<i64>,
    dims: Vec<i64>,
    views: Vec<i64>,
}
fn fx() -> Fx {
    let a = app();
    let t = templates(&a).create(TYPE).unwrap();
    let t = templates(&a).container_add(t.id, None).unwrap();
    let t = templates(&a).container_add(t.id, None).unwrap();
    let shots = t.containers.iter().map(|c| c.id).collect::<Vec<_>>();
    let set = rules(&a).rule_add(t.id).unwrap()[0].id;
    for key in [
        "custom.height_dimension",
        "custom.width_dimension",
        "custom.depth_dimension",
    ] {
        guide(&a).dimension_add(TYPE, key).unwrap();
    }
    let dims = guide(&a)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .map(|d| d.id)
        .collect::<Vec<_>>();
    guide(&a)
        .view_add(TYPE, "Front", Some(shots[0]), None)
        .unwrap();
    guide(&a)
        .view_add(TYPE, "Side", Some(shots[1]), None)
        .unwrap();
    let views = guide(&a)
        .get(TYPE)
        .unwrap()
        .views
        .iter()
        .map(|v| v.id)
        .collect::<Vec<_>>();
    let side_width = guide(&a)
        .get(TYPE)
        .unwrap()
        .lines
        .iter()
        .find(|l| l.view_id == views[1] && l.dimension_id == dims[1])
        .unwrap()
        .id;
    guide(&a).line_remove(side_width).unwrap();
    guide(&a)
        .line_set(views[1], dims[2], GuideLineSpec::extent(LineSide::Bottom))
        .unwrap();
    Fx {
        a,
        set,
        shots,
        dims,
        views,
    }
}
fn mark(f: &Fx, entity: GuideEntity, id: i64) -> GuideMark {
    guide(&f.a)
        .set_get(TYPE, f.set)
        .unwrap()
        .marks
        .into_iter()
        .find(|(e, n, _)| *e == entity && *n == id)
        .unwrap()
        .2
}
fn line(f: &Fx, view: i64, dim: i64) -> i64 {
    guide(&f.a)
        .get(TYPE)
        .unwrap()
        .lines
        .iter()
        .find(|l| l.view_id == view && l.dimension_id == dim)
        .unwrap()
        .id
}
fn added_shot(f: &Fx) -> i64 {
    rules(&f.a).rule_shot_add(f.set, None).unwrap()[0]
        .shots
        .iter()
        .find(|s| s.mark == psm_core::domain::template::ShotMark::Added)
        .unwrap()
        .container
        .id
}

#[test]
fn ic2_c1a_schema_and_reopen() {
    let a = app();
    let path = a.app.paths.db();
    let names = [
        "dimension_guide_set_changes",
        "dimension_guide_set_dimensions",
        "dimension_guide_set_views",
        "dimension_guide_set_lines",
    ];
    let columns = |conn: &Connection, table: &str| {
        let mut stmt = conn
            .prepare(&format!("PRAGMA table_info({table})"))
            .unwrap();
        stmt.query_map([], |r| r.get::<_, String>(1))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };
    let conn = Connection::open(&path).unwrap();
    assert_eq!(
        names.map(|n| columns(&conn, n)),
        [
            vec![
                "set_id",
                "entity",
                "target_id",
                "left_out",
                "container_id",
                "spec",
                "drawn_at",
                "count_key",
                "count_changed"
            ],
            vec![
                "id",
                "set_id",
                "position",
                "attribute_key",
                "label",
                "hint",
                "required",
                "count_key"
            ],
            vec![
                "id",
                "set_id",
                "position",
                "name",
                "container_id",
                "detail_of",
                "drawn_at"
            ],
            vec![
                "id",
                "set_id",
                "view_id",
                "dimension_id",
                "position",
                "spec"
            ]
        ]
    );
    assert!(columns(&conn, "illustrations").contains(&"lines_snapshot".into()));
    drop(conn);
    let reopened = SqliteStore::open(&a.app.paths).unwrap();
    drop(reopened);
    let conn = Connection::open(path).unwrap();
    assert_eq!(columns(&conn, "dimension_guide_set_changes").len(), 9);
}
#[test]
fn ic2_c1b_added_ids_do_not_overlap_original() {
    let f = fx();
    let shot = added_shot(&f);
    let s = guide(&f.a);
    let d = s
        .set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap();
    let v = s.set_view_add(f.set, "Top", Some(shot), None).unwrap();
    let l = s
        .set_line_add(f.set, f.views[0], d.guide.dimensions.last().unwrap().id)
        .unwrap();
    for id in [
        d.guide.dimensions.last().unwrap().id,
        v.guide.views.last().unwrap().id,
        l.guide.lines.last().unwrap().id,
    ] {
        assert!(id >= 1 << 40);
    }
}
#[test]
fn ic2_c3a_leave_out_restore_and_remove_added() {
    let f = fx();
    let s = guide(&f.a);
    assert_eq!(
        s.set_leave_out(f.set, GuideEntity::Dimension, f.dims[2])
            .unwrap()
            .left_out
            .dimensions[0]
            .id,
        f.dims[2]
    );
    assert_eq!(
        mark(&f, GuideEntity::Dimension, f.dims[2]),
        GuideMark::LeftOut
    );
    s.set_restore(f.set, GuideEntity::Dimension, f.dims[2])
        .unwrap();
    assert_eq!(
        mark(&f, GuideEntity::Dimension, f.dims[2]),
        GuideMark::Original
    );
    let d = s
        .set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap()
        .guide
        .dimensions
        .last()
        .unwrap()
        .id;
    s.set_line_add(f.set, f.views[0], d).unwrap();
    let result = s.set_leave_out(f.set, GuideEntity::Dimension, d).unwrap();
    assert!(!result.guide.dimensions.iter().any(|x| x.id == d));
    assert!(!result.guide.lines.iter().any(|x| x.dimension_id == d));
}
#[test]
fn ic2_c3b_dimension_add_validates_and_restores() {
    let f = fx();
    let s = guide(&f.a);
    s.set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap();
    assert!(matches!(
        s.set_dimension_add(f.set, "custom.extension_dimension"),
        Err(Error::InvalidValue(_))
    ));
    assert!(matches!(
        s.set_dimension_add(f.set, "custom.designer"),
        Err(Error::NotADimensionField(_))
    ));
    s.set_leave_out(f.set, GuideEntity::Dimension, f.dims[2])
        .unwrap();
    let view = s
        .set_dimension_add(f.set, "custom.depth_dimension")
        .unwrap();
    assert_eq!(
        view.guide
            .dimensions
            .iter()
            .filter(|d| d.id == f.dims[2])
            .count(),
        1
    );
}
#[test]
fn ic2_c3c_view_shot_change_then_original_and_name_refused() {
    let f = fx();
    let shot = added_shot(&f);
    let s = guide(&f.a);
    let v = s
        .set_view_update(f.set, f.views[1], "Side", Some(shot))
        .unwrap();
    assert_eq!(v.guide.views[1].container_id, Some(shot));
    s.set_view_update(f.set, f.views[1], "Side", Some(f.shots[1]))
        .unwrap();
    assert_eq!(mark(&f, GuideEntity::View, f.views[1]), GuideMark::Original);
    assert!(matches!(
        s.set_view_update(f.set, f.views[1], "Side 2", Some(shot)),
        Err(Error::InvalidValue(_))
    ));
}
#[test]
fn ic2_c3d_added_view_has_starting_lines() {
    let f = fx();
    let s = guide(&f.a);
    s.set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap();
    let v = s
        .set_view_add(f.set, "Top", Some(f.shots[0]), None)
        .unwrap();
    let id = v.guide.views.last().unwrap().id;
    assert_eq!(
        v.guide
            .lines
            .iter()
            .filter(|l| l.view_id == id)
            .map(|l| (l.dimension_id, l.spec.side, l.spec.row))
            .collect::<Vec<_>>(),
        [
            (f.dims[1], LineSide::Bottom, 0),
            (f.dims[0], LineSide::Right, 0)
        ]
    );
}
#[test]
fn ic2_c3e_set_line_changes_and_place_refusal() {
    let f = fx();
    let s = guide(&f.a);
    let width = line(&f, f.views[0], f.dims[1]);
    let mut spec = GuideLineSpec::extent(LineSide::Bottom);
    spec.row = 1;
    s.set_line_set(f.set, f.views[0], f.dims[1], spec).unwrap();
    assert_eq!(mark(&f, GuideEntity::Line, width), GuideMark::Changed);
    s.set_line_set(
        f.set,
        f.views[0],
        f.dims[1],
        GuideLineSpec::extent(LineSide::Bottom),
    )
    .unwrap();
    assert_eq!(mark(&f, GuideEntity::Line, width), GuideMark::Original);
    let extension = s
        .set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap()
        .guide
        .dimensions
        .last()
        .unwrap()
        .id;
    let v = s.set_line_add(f.set, f.views[0], extension).unwrap();
    let added = v
        .guide
        .lines
        .iter()
        .find(|l| l.dimension_id == extension)
        .unwrap();
    // DS8 re-derivation (08D §32 point 8): a second width goes above the piece.
    assert_eq!((added.spec.side, added.spec.row), (LineSide::Top, 0));
    assert!(matches!(
        s.set_line_set(
            f.set,
            f.views[0],
            extension,
            GuideLineSpec::extent(LineSide::Bottom)
        ),
        Err(Error::LinePlaceTaken { .. })
    ));
}
#[test]
fn ic2_c3f_shot_validity_and_wrong_set_type() {
    let f = fx();
    let shot = added_shot(&f);
    let s = guide(&f.a);
    assert_eq!(
        s.view_update(f.views[0], "Front", Some(shot))
            .unwrap()
            .views[0]
            .container_id,
        Some(shot)
    );
    rules(&f.a).rule_shot_remove(shot).unwrap();
    assert!(matches!(
        s.set_view_update(f.set, f.views[1], "Side", Some(shot)),
        Err(Error::ViewSourceInvalid(_))
    ));
    assert!(matches!(
        s.set_get("Other", f.set),
        Err(Error::InvalidValue(_))
    ));
}
#[test]
fn ic2_c4a_original_removals_cascade_to_set() {
    let f = fx();
    let s = guide(&f.a);
    let width = line(&f, f.views[0], f.dims[1]);
    s.set_leave_out(f.set, GuideEntity::Dimension, f.dims[2])
        .unwrap();
    s.set_leave_out(f.set, GuideEntity::View, f.views[1])
        .unwrap();
    s.set_leave_out(f.set, GuideEntity::Line, width).unwrap();
    // The stored rows of "Wide" that target the removed entries (review r1 B2-1: `set_get` is
    // built from the Original alone, so only the tables can show a dangling row).
    let conn = Connection::open(f.a.app.paths.db()).unwrap();
    let on_removed = || -> (i64, i64) {
        let changes = conn
            .query_row(
                "SELECT count(*) FROM dimension_guide_set_changes WHERE set_id=?1 AND \
                 ((entity='dimension' AND target_id=?2) OR (entity='view' AND target_id=?3) \
                 OR (entity='line' AND target_id=?4))",
                [f.set, f.dims[2], f.views[1], width],
                |r| r.get(0),
            )
            .unwrap();
        let lines = conn
            .query_row(
                "SELECT count(*) FROM dimension_guide_set_lines WHERE set_id=?1 AND \
                 (dimension_id=?2 OR view_id=?3)",
                [f.set, f.dims[2], f.views[1]],
                |r| r.get(0),
            )
            .unwrap();
        (changes, lines)
    };
    assert_eq!(on_removed().0, 3, "Wide holds a change on each");
    s.dimension_remove(f.dims[2]).unwrap();
    s.view_remove(f.views[1]).unwrap();
    s.line_remove(width).unwrap();
    assert_eq!(on_removed(), (0, 0), "the set rows on them are gone");
    let view = s.set_get(TYPE, f.set).unwrap();
    assert!(
        !view
            .marks
            .iter()
            .any(
                |(entity, id, _)| (*entity == GuideEntity::Dimension && *id == f.dims[2])
                    || (*entity == GuideEntity::View && *id == f.views[1])
                    || (*entity == GuideEntity::Line && *id == width)
            )
    );
    assert!(
        view.left_out.dimensions.is_empty()
            && view.left_out.views.is_empty()
            && view.left_out.lines.is_empty()
    );
}
#[test]
fn ic2_c4b_deleting_set_deletes_guide_differences() {
    let f = fx();
    let s = guide(&f.a);
    s.set_dimension_add(f.set, "custom.extension_dimension")
        .unwrap();
    s.set_view_add(f.set, "Top", Some(f.shots[0]), None)
        .unwrap();
    s.set_leave_out(f.set, GuideEntity::View, f.views[1])
        .unwrap();
    rules(&f.a).rule_delete(f.set).unwrap();
    let conn = Connection::open(f.a.app.paths.db()).unwrap();
    for table in [
        "dimension_guide_set_changes",
        "dimension_guide_set_dimensions",
        "dimension_guide_set_views",
        "dimension_guide_set_lines",
    ] {
        let n: i64 = conn
            .query_row(
                &format!("SELECT count(*) FROM {table} WHERE set_id=?1"),
                [f.set],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0, "{table}");
    }
}
#[test]
fn ic2_c4c_no_set_keeps_original_guide() {
    let a = app();
    let s = guide(&a);
    s.dimension_add(TYPE, "custom.width_dimension").unwrap();
    let original = s.view_add(TYPE, "Front", None, None).unwrap();
    assert_eq!(s.get(TYPE).unwrap(), original);
}

// ==== U2: the session's effective guide, the illustrator and publish on it ======================
//
// The App with research on (the illustrator's fakes: cut-out, image edit, check / spots model) and
// the fake shop mapping the drawings key, as ID4. The item's Width decides the set: 190 cm →
// "Wide" (Width Dimension is greater than 180 cm), 120 cm → the Original.

mod u2 {
    use super::{TYPE, guide, rules, templates};
    use psm_core::{
        domain::{
            attribute::{AttributeGroup, CoreType, Definition, Provenance},
            dimension_guide::{
                DimensionGuide, GuideEntity, GuideLineSpec, LineDirection, LineRule, LineSide,
                SpotEnd,
            },
            property_rule::TestKind,
            publish::{DefinitionLink, FrozenIllustration, PublishPreviewItem},
            template::ShotMark,
        },
        mechanisms::hash::sha256_file,
        ports::{clock::Clock, secrets::SecretStore},
        services::{
            attributes::AttributesService,
            template_placement::{HandAction, drop_on_container, session_view},
            template_rules::ConditionInput,
        },
    };
    use psm_research::{
        domain::Stage,
        fakes::{FakeImageEdit, FakeModel},
        illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
        illustrator::{api::IllustratorApi, place},
    };
    use psm_testkit::{ConfirmAsShown, TestApp};
    use serde_json::{Value as Json, json};
    use std::sync::{Arc, Mutex};

    const H: &str = "custom.height_dimension";
    const W: &str = "custom.width_dimension";
    const D: &str = "custom.depth_dimension";
    const E: &str = "custom.extension_dimension";
    const DAMAGE: &str = "custom.damage_report";
    const DRAWINGS: &str = "custom.test_illustration_drawings";
    const SKU: &str = "SB-IC2";
    const TOP_OF_BACK: &str = "top of the back";

    fn fx(path: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../illustrate/fixtures")
                .join(path),
        )
        .unwrap()
    }
    fn drawing(name: &str) -> Vec<u8> {
        fx(&format!("drawings/{name}.png"))
    }
    fn silhouette(name: &str) -> Mask {
        clear_white(&image::load_from_memory(&drawing(name)).unwrap().to_rgb8()).silhouette
    }
    fn check_answer(name: &str) -> Json {
        let all: Json = serde_json::from_slice(&fx("responses/checks.json")).unwrap();
        let mut answer = all[name].clone();
        answer.as_object_mut().unwrap().remove("usage");
        answer
    }
    fn definition(
        key: &str,
        core_type: CoreType,
        group: AttributeGroup,
    ) -> (Definition, DefinitionLink) {
        let (validations, platform_type) = match core_type {
            CoreType::Dimension => (
                json!({"units": ["CENTIMETERS"], "unit_lengths_dmm": {"CENTIMETERS": 100},
                       "unit_names": {"cm": "CENTIMETERS"}}),
                "dimension",
            ),
            _ => (json!({}), "list.file_reference"),
        };
        (
            Definition {
                integration: "shopify".into(),
                key: key.into(),
                label: key.into(),
                core_type,
                choices: vec![],
                validations,
                group,
                description: None,
                writable: true,
            },
            DefinitionLink {
                platform_type: platform_type.into(),
                platform_meta: json!({}),
            },
        )
    }

    #[derive(Clone, Default)]
    struct LogBytes(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for LogBytes {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    /// Runs `f` with the log lines it writes collected.
    fn logged(f: impl FnOnce()) -> String {
        let output = LogBytes::default();
        let buffer = output.0.clone();
        psm_testkit::logs::keep_log_sites_interested();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || output.clone())
            .without_time()
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, f);
        String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
    }

    /// The fixture of the plan: Sideboards, shots 1 (front) and 2 (side); set "Wide" (Width
    /// greater than 180 cm) with its added shot "Side wide"; guide Original Height, Width, Depth,
    /// Front (shot 1: Width bottom, Height right), Side (shot 2: Depth bottom, Height right); the
    /// guide's "Wide": Extension added, Side on "Side wide", Front's Width on bottom row 1 and an
    /// Extension line on Front (bottom row 0).
    pub(super) struct S {
        a: TestApp,
        session: i64,
        item: i64,
        set: i64,
        shots: [i64; 2],
        wide_shot: i64,
        /// Height, Width, Depth (Original), Extension (added by "Wide").
        dims: [i64; 4],
        front: i64,
        side: i64,
    }

    fn sets(width: &str) -> S {
        let a = TestApp::with_research().unwrap();
        a.clock.advance(1_765_000_000_000);
        a.secrets
            .set(psm_research::service::MODEL_ACCOUNT, "sk-ic2-model-key")
            .unwrap();
        let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
        settings.research = None;
        settings.illustrator = Some(
            json!({"quiet_seconds": 1, "needs_approval": true, "prices": [
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
                {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
                {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
            ]}),
        );
        psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
        a.fake_shop().set_drawings_key(DRAWINGS);
        a.fake_shop().state.lock().unwrap().definitions = vec![
            definition(H, CoreType::Dimension, AttributeGroup::Details),
            definition(W, CoreType::Dimension, AttributeGroup::Details),
            definition(D, CoreType::Dimension, AttributeGroup::Details),
            definition(E, CoreType::Dimension, AttributeGroup::Details),
            definition(DAMAGE, CoreType::MediaList, AttributeGroup::Condition),
            definition(DRAWINGS, CoreType::MediaList, AttributeGroup::Dimensions),
        ];
        AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
            .refresh_schema(a.fake_shop())
            .unwrap();
        let t = templates(&a).create(TYPE).unwrap();
        templates(&a).container_add(t.id, None).unwrap();
        let t = templates(&a).container_add(t.id, None).unwrap();
        let shots = [t.containers[0].id, t.containers[1].id];
        let set = rules(&a).rule_add(t.id).unwrap()[0].id;
        rules(&a)
            .rule_conditions_set(
                set,
                vec![ConditionInput {
                    key: W.into(),
                    test: TestKind::GreaterThan,
                    values: vec!["180".into()],
                    unit: Some("CENTIMETERS".into()),
                }],
            )
            .unwrap();
        let wide_shot = rules(&a).rule_shot_add(set, None).unwrap()[0]
            .shots
            .iter()
            .find(|s| s.mark == ShotMark::Added)
            .unwrap()
            .container
            .id;
        let g = guide(&a);
        for key in [H, W, D] {
            g.dimension_add(TYPE, key).unwrap();
        }
        let original = g.get(TYPE).unwrap();
        let id_of = |key: &str| {
            original
                .dimensions
                .iter()
                .find(|d| d.attribute_key == key)
                .unwrap()
                .id
        };
        let (h, w, d) = (id_of(H), id_of(W), id_of(D));
        let front = g
            .view_add(TYPE, "Front", Some(shots[0]), None)
            .unwrap()
            .views[0]
            .id;
        let guide_now = g.view_add(TYPE, "Side", Some(shots[1]), None).unwrap();
        let side = guide_now.views[1].id;
        let side_width = guide_now
            .lines
            .iter()
            .find(|l| l.view_id == side && l.dimension_id == w)
            .unwrap()
            .id;
        g.line_remove(side_width).unwrap();
        g.line_set(side, d, GuideLineSpec::extent(LineSide::Bottom))
            .unwrap();
        crate::sheet::fixtures::confirm(&a, front, &[W], &[H]);
        crate::sheet::fixtures::confirm(&a, side, &[D], &[H]);
        let view = g.set_dimension_add(set, E).unwrap();
        let e = view
            .guide
            .dimensions
            .iter()
            .find(|x| x.attribute_key == E)
            .unwrap()
            .id;
        g.set_view_update(set, side, "Side", Some(wide_shot))
            .unwrap();
        let mut row1 = GuideLineSpec::extent(LineSide::Bottom);
        row1.row = 1;
        g.set_line_set(set, front, w, row1).unwrap();
        g.set_line_add(set, front, e).unwrap();
        let (item, session) = a
            .items()
            .create_local(SKU, "Sideboard", TYPE, None)
            .unwrap();
        let s = S {
            a,
            session: session.session.id,
            item: item.id,
            set,
            shots,
            wide_shot,
            dims: [h, w, d, e],
            front,
            side,
        };
        for (key, value) in [(H, "75"), (D, "42"), (W, width)] {
            s.put(key, value);
        }
        s
    }

    impl S {
        fn api(&self) -> Arc<dyn IllustratorApi> {
            self.a.app.illustrator.clone().expect("the illustrator")
        }
        fn put(&self, key: &str, cm: &str) {
            self.a
                .attributes(Some("shopify"))
                .set_value(
                    self.item,
                    key,
                    json!({"value": cm, "unit": "CENTIMETERS"}),
                    Provenance::Human,
                )
                .unwrap();
        }
        /// A value change heard by the illustrator within one turn.
        fn change(&self, key: &str, cm: &str) {
            self.put(key, cm);
            self.tick(0);
        }
        fn tick(&self, ms: i64) {
            self.a.clock.advance(ms);
            self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
        }
        fn effective(&self) -> DimensionGuide {
            guide(&self.a).for_session(self.session).unwrap()
        }
        /// The styled pass for the fixture drawing `name` with a passing check (the recorded
        /// faithful answer; `sideboard_side`'s own recorded answer has a finding).
        fn styled(&self, name: &str) {
            let fakes = self.a.research_fakes();
            fakes.cutout.set(FakeCutout::new(silhouette(name)));
            fakes
                .image
                .reply(psm_research::fakes::drawing_of_crop(&drawing(name)), None);
            fakes
                .model
                .reply(Stage::Check, "check:1", check_answer("sideboard_front"));
        }
        /// A photo (a real RAW) dropped on the shot `container` of the session's template, with
        /// the fixture photo `photo` as its adjusted preview. No tick.
        fn place_photo(&self, container: i64, photo: &str) -> i64 {
            let n = session_view(self.a.store(), self.session)
                .unwrap()
                .containers
                .iter()
                .find(|c| c.id == container)
                .expect("the shot is in the session's template")
                .final_no;
            let folder = self.a.dir.path().join("Capture/raws");
            std::fs::create_dir_all(&folder).unwrap();
            let raw = folder.join(format!("IMG_{container}_{photo}.ARW"));
            std::fs::write(&raw, format!("raw {container} {photo}")).unwrap();
            let p = self
                .a
                .store()
                .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
                    session_id: self.session,
                    raw_path: raw.to_string_lossy().into_owned(),
                    raw_hash: Some(sha256_file(&raw).unwrap()),
                    captured_at: Some(self.a.clock.now_ms()),
                    source: psm_core::domain::photo::PhotoSource::Capture,
                    created_at: self.a.clock.now_ms(),
                })
                .unwrap();
            self.a
                .fake
                .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
            let hand = HandAction {
                store: self.a.store(),
                clock: self.a.clock.as_ref(),
                events: self.a.app.events.as_ref(),
                history: self.a.app.history.as_ref(),
                shots: self.a.app.camera_runtime.current_shots(),
            };
            drop_on_container(&hand, p.id, n).unwrap();
            let store = self.a.store();
            store.adjusted_event(&p.raw_path, false).unwrap();
            let generation = store.adjusted_gen(&p.raw_path).unwrap();
            let path = self
                .a
                .dir
                .path()
                .join(format!("adjusted-{}-g{generation}.jpg", p.id));
            std::fs::write(&path, fx(&format!("photos/{photo}.jpg"))).unwrap();
            store
                .complete_preview(&p.raw_path, generation, path.to_str().unwrap(), None, None)
                .unwrap();
            p.id
        }
        /// The styled `drawing` delivered for a photo on `container` (quiet time passed).
        fn deliver(&self, container: i64, photo: &str, drawing: &str) -> i64 {
            self.styled(drawing);
            let p = self.place_photo(container, photo);
            self.tick(1_100);
            p
        }
        fn db(&self) -> rusqlite::Connection {
            rusqlite::Connection::open(self.a.app.paths.db()).unwrap()
        }
        /// (state, approved, webp_sha, geometry, values_snapshot, lines_snapshot) of a view.
        fn row(&self, view: i64) -> (String, bool, Option<String>, Json, Json, String) {
            self.db()
                .query_row(
                    "SELECT state, approved, webp_sha, geometry, values_snapshot, lines_snapshot \
                     FROM illustrations WHERE session_id=?1 AND view_id=?2",
                    [self.session, view],
                    |r| {
                        Ok((
                            r.get(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            serde_json::from_str(&r.get::<_, String>(3)?).unwrap(),
                            serde_json::from_str(&r.get::<_, String>(4)?).unwrap(),
                            r.get(5)?,
                        ))
                    },
                )
                .unwrap()
        }
        fn illustration(&self, view: i64) -> i64 {
            self.db()
                .query_row(
                    "SELECT id FROM illustrations WHERE session_id=?1 AND view_id=?2",
                    [self.session, view],
                    |r| r.get(0),
                )
                .unwrap()
        }
        /// (kind, photo) of every `illustrate` run, oldest first.
        fn runs(&self) -> Vec<(String, i64)> {
            let conn = self.db();
            let mut stmt = conn
                .prepare(
                    "SELECT settings_snapshot FROM research_runs WHERE trigger='illustrate' ORDER BY id",
                )
                .unwrap();
            stmt.query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .map(|text| {
                    let value: Json = serde_json::from_str(&text.unwrap()).unwrap();
                    let job = &value["illustrator"];
                    (
                        job["kind"].as_str().unwrap().to_owned(),
                        job["photo_id"].as_i64().unwrap(),
                    )
                })
                .collect()
        }
        /// Calls per stage name made so far.
        fn calls(&self, stage: &str) -> i64 {
            self.db()
                .query_row(
                    "SELECT COUNT(*) FROM research_calls WHERE stage=?1",
                    [stage],
                    |r| r.get(0),
                )
                .unwrap()
        }
        fn line(&self, view: i64, dimension: i64) -> i64 {
            self.effective()
                .lines
                .iter()
                .find(|l| l.view_id == view && l.dimension_id == dimension)
                .unwrap()
                .id
        }
        /// The ids of the lines a geometry placed.
        fn placed(geometry: &Json) -> Vec<i64> {
            let mut ids: Vec<i64> = geometry
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, v)| v.get("a").is_some_and(|a| !a.is_null()))
                .map(|(k, _)| k.parse().unwrap())
                .collect();
            ids.sort_unstable();
            ids
        }
        fn preview(&self) -> PublishPreviewItem {
            self.a
                .app
                .publish
                .as_ref()
                .unwrap()
                .preview(&[self.session])
                .unwrap()
                .items
                .remove(0)
        }
        fn changed_events(&self) -> usize {
            self.a
                .events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, psm_core::events::AppEvent::IllustrationsChanged { session_id } if *session_id == self.session))
                .count()
        }
    }

    fn sorted(mut ids: Vec<i64>) -> Vec<i64> {
        ids.sort_unstable();
        ids
    }

    // ---- C5: the session's guide ---------------------------------------------------------------

    #[test]
    fn ic2_c5a_wide_item_reads_the_sets_guide() {
        let s = sets("190");
        let g = s.effective();
        assert!(
            g.dimensions.iter().any(|d| d.attribute_key == E),
            "Extension"
        );
        let side = g.views.iter().find(|v| v.id == s.side).unwrap();
        assert_eq!(side.container_id, Some(s.wide_shot));
        assert_eq!(
            session_view(s.a.store(), s.session).unwrap().rule_id,
            Some(s.set)
        );
    }

    #[test]
    fn ic2_c5b_original_without_set_template_or_sets() {
        let s = sets("120");
        assert_eq!(s.effective(), guide(&s.a).get(TYPE).unwrap());
        // An item type with no template.
        let (_, lamp) =
            s.a.items()
                .create_local("LAMP-1", "Lamp", "Lamps", None)
                .unwrap();
        guide(&s.a).dimension_add("Lamps", H).unwrap();
        assert_eq!(
            guide(&s.a).for_session(lamp.session.id).unwrap(),
            guide(&s.a).get("Lamps").unwrap()
        );
        // A template without sets.
        let t = templates(&s.a).create("Chairs").unwrap();
        let t = templates(&s.a).container_add(t.id, None).unwrap();
        guide(&s.a).dimension_add("Chairs", W).unwrap();
        guide(&s.a)
            .view_add("Chairs", "Front", Some(t.containers[0].id), None)
            .unwrap();
        let (_, chair) =
            s.a.items()
                .create_local("CH-1", "Chair", "Chairs", None)
                .unwrap();
        let chairs = guide(&s.a).for_session(chair.session.id).unwrap();
        assert_eq!(chairs, guide(&s.a).get("Chairs").unwrap());
        assert_eq!(chairs.views.len(), 1);
    }

    #[test]
    fn ic2_c5c_width_change_chooses_again() {
        let s = sets("120");
        assert!(
            !s.effective()
                .dimensions
                .iter()
                .any(|d| d.attribute_key == E)
        );
        s.put(W, "190");
        let g = s.effective();
        assert!(g.dimensions.iter().any(|d| d.attribute_key == E));
        assert_eq!(
            g.views
                .iter()
                .find(|v| v.id == s.side)
                .unwrap()
                .container_id,
            Some(s.wide_shot)
        );
    }

    // ---- C6: the illustrator on the effective guide --------------------------------------------

    #[test]
    fn ic2_c6a_photo_in_the_sets_shot_draws_side() {
        let s = sets("190");
        let photo = s.deliver(s.wide_shot, "sideboard_side", "sideboard_side");
        assert_eq!(s.runs(), vec![("draw".to_owned(), photo)]);
        let (state, _, webp, geometry, _, _) = s.row(s.side);
        assert_eq!(state, "to_check");
        assert!(webp.is_some());
        let [h, _, d, _] = s.dims;
        assert_eq!(
            S::placed(&geometry),
            sorted(vec![s.line(s.side, d), s.line(s.side, h)])
        );
        assert_eq!(
            s.a.research_fakes().image.requests().len(),
            1,
            "one style call"
        );
    }

    #[test]
    fn ic2_c6b_front_draws_the_sets_three_lines() {
        let s = sets("190");
        s.put(E, "45");
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        let (_, _, webp, geometry, values, _) = s.row(s.front);
        assert!(webp.is_some());
        let [h, w, _, e] = s.dims;
        assert_eq!(
            S::placed(&geometry),
            sorted(vec![
                s.line(s.front, w),
                s.line(s.front, h),
                s.line(s.front, e)
            ])
        );
        let width = s
            .effective()
            .lines
            .into_iter()
            .find(|l| l.view_id == s.front && l.dimension_id == w)
            .unwrap();
        assert_eq!((width.spec.side, width.spec.row), (LineSide::Bottom, 1));
        assert_eq!(values[E]["value"], "45");
        assert_eq!(
            place::label_for(Some(&values[E]), &json!({"CENTIMETERS": 100})),
            place::LineLabel::Label("45 cm".into())
        );
    }

    #[test]
    fn ic2_c6c_cards_are_the_effective_views() {
        let s = sets("190");
        guide(&s.a)
            .set_leave_out(s.set, GuideEntity::View, s.side)
            .unwrap();
        let names = |s: &S| {
            s.api()
                .list(s.session)
                .unwrap()
                .cards
                .into_iter()
                .map(|c| c.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&s), ["Front"]);
        guide(&s.a)
            .set_view_add(s.set, "Top", Some(s.shots[0]), None)
            .unwrap();
        assert_eq!(names(&s), ["Front", "Top"]);
    }

    // ---- C7: the set in use changes ------------------------------------------------------------

    #[test]
    fn ic2_c7a_shot_differs_out_of_date_then_drawn_from_shot_2() {
        let s = sets("190");
        s.deliver(s.wide_shot, "sideboard_side", "sideboard_side");
        s.api().approve(s.illustration(s.side)).unwrap();
        // Shot 2 holds a ready photo; no view uses it while "Wide" is in use.
        let shot2 = s.place_photo(s.shots[1], "sideboard_side");
        s.tick(1_100);
        assert_eq!(s.runs().len(), 1);
        s.styled("sideboard_side");
        let log = logged(|| s.change(W, "120"));
        let (state, approved, ..) = s.row(s.side);
        assert_eq!((state.as_str(), approved), ("out_of_date", false));
        assert!(
            log.lines().any(|l| l.contains(&format!(
                "illustrator.out_of_date session={} view={} photo={shot2}",
                s.session, s.side
            ))),
            "{log}"
        );
        s.tick(1_100);
        assert_eq!(s.runs()[1..], [("draw".to_owned(), shot2)]);
        assert_eq!(s.row(s.side).0, "to_check");
    }

    #[test]
    fn ic2_c7b_lines_differ_only_redrawn_without_a_call() {
        let s = sets("120");
        s.put(E, "45");
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        let id = s.illustration(s.front);
        s.api().approve(id).unwrap();
        let (_, _, before, ..) = s.row(s.front);
        let (style, check) = (s.calls("style"), s.calls("check"));
        let log = logged(|| s.change(W, "190"));
        let (state, approved, after, geometry, _, lines) = s.row(s.front);
        assert_ne!(after, before, "a new WebP");
        assert_eq!(state, "to_check");
        assert!(approved, "approval kept");
        let [h, w, _, e] = s.dims;
        assert_eq!(
            S::placed(&geometry),
            sorted(vec![
                s.line(s.front, w),
                s.line(s.front, h),
                s.line(s.front, e)
            ])
        );
        assert_eq!(
            (s.calls("style"), s.calls("check")),
            (style, check),
            "zero calls"
        );
        let g = s.effective();
        assert_eq!(
            lines,
            place::lines_snapshot(&place::view_lines(&g, s.front))
        );
        assert!(
            log.lines().any(|l| l.contains(&format!(
                "illustrator.redrawn illustration={id} reason=lines calls=0"
            ))),
            "{log}"
        );
        assert_eq!(s.runs().len(), 1, "no new run");
    }

    /// "Wide" keeps Side on shot 2 and adds a spots line on it (top of the back → floor); Side is
    /// delivered under the Original, then Width goes to 190 cm.
    /// With `auto` false, automatic drawing is turned off before the change.
    /// Returns the fixture, Side's photo, Side's WebP and the style and check calls before.
    fn spots_line_on_side(answer: Json, auto: bool) -> (S, i64, Option<String>, i64, i64) {
        spots_line_on_side_with(answer, auto, false)
    }

    /// As [`spots_line_on_side`]; with `published`, the session is published (the two columns a
    /// publish's completion writes) after Side is delivered and before the width change (CR33).
    fn spots_line_on_side_with(
        answer: Json,
        auto: bool,
        published: bool,
    ) -> (S, i64, Option<String>, i64, i64) {
        let mut s = sets("120");
        guide(&s.a)
            .set_restore(s.set, GuideEntity::View, s.side)
            .unwrap();
        let spec = GuideLineSpec {
            rule: LineRule::Spots {
                a: SpotEnd::Named(TOP_OF_BACK.into()),
                b: SpotEnd::Floor,
            },
            side: LineSide::Right,
            beside: false,
            row: 1,
            direction: LineDirection::Straight,
            flip: false,
            placement: None,
            across_height: None,
            sum_of: Vec::new(),
            ends: None,
            distance: None,
            number_side: None,
        };
        guide(&s.a)
            .set_line_set(s.set, s.side, s.dims[3], spec)
            .unwrap();
        s.put(E, "45");
        let photo = s.deliver(s.shots[1], "sideboard_side", "sideboard_side");
        assert_eq!(s.calls("spots"), 0);
        let before = s.row(s.side).2;
        let (style, check) = (s.calls("style"), s.calls("check"));
        s.a.research_fakes()
            .model
            .reply(Stage::Spots, "spots", answer);
        if !auto {
            s.a.settings_set(&json!({"illustrator": {"auto": false}}))
                .unwrap();
        }
        if published {
            s.db()
                .execute(
                    "UPDATE sessions SET published_at=?2, published_seq=change_seq WHERE id=?1",
                    rusqlite::params![s.session, s.a.clock.now_ms()],
                )
                .unwrap();
        }
        s.change(W, "190");
        s.tick(0);
        (s, photo, before, style, check)
    }

    /// A point inside the side drawing's silhouette.
    fn inside() -> (f64, f64) {
        let mask = silhouette("sideboard_side");
        let (cx, cy) = (mask.width / 2, mask.height / 3);
        for r in 0..mask.width.max(mask.height) {
            for (x, y) in [(cx + r, cy), (cx.saturating_sub(r), cy), (cx, cy + r)] {
                if x < mask.width && y < mask.height && mask.get(x, y) {
                    return (
                        f64::from(x) / f64::from(mask.width),
                        f64::from(y) / f64::from(mask.height),
                    );
                }
            }
        }
        panic!("no silhouette pixel");
    }

    #[test]
    fn ic2_c7c_new_named_spot_one_place_run_one_spots_call() {
        let (x, y) = inside();
        let answer = json!({"points": [{"name": TOP_OF_BACK, "found": true, "x": x, "y": y}]});
        let (s, photo, before, style, check) = spots_line_on_side(answer, true);
        assert_eq!(s.runs()[1..], [("place".to_owned(), photo)]);
        assert_eq!(s.calls("spots"), 1, "one spots call");
        assert_eq!(
            (s.calls("style"), s.calls("check")),
            (style, check),
            "no style or check call"
        );
        let (state, _, after, geometry, ..) = s.row(s.side);
        assert_ne!(after, before, "Side recomposed");
        assert_eq!(state, "to_check");
        assert!(S::placed(&geometry).contains(&s.line(s.side, s.dims[3])));
    }

    #[test]
    fn ic2_c7c_failed_spots_answer_needs_points_and_is_not_queued_again() {
        let answer = json!({"points": [{"name": TOP_OF_BACK, "found": false, "x": 0, "y": 0}]});
        let (s, ..) = spots_line_on_side(answer, true);
        assert_eq!(s.calls("spots"), 1);
        assert_eq!(s.row(s.side).0, "needs_points");
        let runs = s.runs().len();
        s.change(D, "43");
        s.tick(1_100);
        assert_eq!(s.runs().len(), runs, "the scan does not queue it again");
        assert_eq!(s.calls("spots"), 1);
    }

    /// Review r1 B1-1 and r2 R2-1 (08D §5.2, §7.1, DI5.7): with automatic drawing off, a new
    /// named spot queues no `place` run and makes no spots call; Side is recomposed with that
    /// line unplaced (`needs_points` "Show where …"), and a later value change is drawn.
    #[test]
    fn ic2_c7c_auto_off_new_named_spot_queues_nothing() {
        let (x, y) = inside();
        let answer = json!({"points": [{"name": TOP_OF_BACK, "found": true, "x": x, "y": y}]});
        let (s, photo, ..) = spots_line_on_side(answer, false);
        assert_eq!(s.runs(), [("draw".to_owned(), photo)], "no place run");
        assert_eq!(s.calls("spots"), 0, "no spots call");
        let (state, _, after, _, _, lines) = s.row(s.side);
        assert_eq!(state, "needs_points");
        let reason = |s: &S| -> Option<String> {
            s.db()
                .query_row(
                    "SELECT reason FROM illustrations WHERE session_id=?1 AND view_id=?2",
                    [s.session, s.side],
                    |r| r.get(0),
                )
                .unwrap()
        };
        assert_eq!(
            reason(&s).as_deref(),
            Some("Show where \"top of the back\" is")
        );
        let g = s.effective();
        assert_eq!(
            lines,
            place::lines_snapshot(&place::view_lines(&g, s.side)),
            "snapshot written"
        );
        // A later value change is shown on the drawing (DI5.7), still with no run or call.
        s.change(D, "60");
        let (state, _, depth_after, _, values, _) = s.row(s.side);
        assert_eq!(values[D]["value"], "60");
        assert_ne!(depth_after, after, "a new WebP");
        assert_eq!(state, "needs_points");
        assert_eq!(s.runs(), [("draw".to_owned(), photo)], "still no run");
        assert_eq!(s.calls("spots"), 0, "still no spots call");
    }

    /// CR33·C2(b) (PD1 (c), 08D §18 rule 1): on a published session a changed spots line with no
    /// answer queues no `place` run, as with automatic drawing off. DS7 re-derivation (MC-DI11
    /// "Published sessions"): the guide change alone does nothing, where Side was recomposed with
    /// the spot unplaced; the next value change (Depth, which sizes Side) recomposes it with no
    /// call, the spot unplaced, and the session says "Dimension drawing redrawn".
    #[test]
    fn cr33_c2b_published_line_change_withholds_the_place_run() {
        let (x, y) = inside();
        let answer = json!({"points": [{"name": TOP_OF_BACK, "found": true, "x": x, "y": y}]});
        let (s, photo, ..) = spots_line_on_side_with(answer, true, true);
        assert_eq!(s.runs(), [("draw".to_owned(), photo)], "no place run");
        assert_eq!(s.calls("spots"), 0, "no spots call");
        let g = s.effective();
        let present = place::lines_snapshot(&place::view_lines(&g, s.side));
        let (state, _, after, _, _, lines) = s.row(s.side);
        assert_eq!(state, "to_check", "left alone");
        assert_ne!(lines, present, "the lines as they were delivered");
        s.change(D, "60");
        let (state, _, redrawn, _, _, lines) = s.row(s.side);
        assert_eq!(state, "needs_points");
        assert_eq!(lines, present, "snapshot written");
        let reason: Option<String> = s
            .db()
            .query_row(
                "SELECT reason FROM illustrations WHERE session_id=?1 AND view_id=?2",
                [s.session, s.side],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(reason.as_deref(), Some("Show where \"top of the back\" is"));
        assert_ne!(redrawn, after, "Side redrawn with no call");
        assert_eq!(s.runs(), [("draw".to_owned(), photo)], "still no run");
        assert_eq!(s.calls("spots"), 0, "still no spots call");
        let changes =
            s.a.store()
                .session(s.session)
                .unwrap()
                .changes
                .expect("changed after publishing");
        assert!(changes.drawings_redrawn, "{changes:?}");
    }

    #[test]
    /// DS7 re-derivation (MC-DI11): a drawing from before the snapshot has no sheet key either, so
    /// the next scan of its unpublished session puts it on the sheet, with no call, and fills the
    /// snapshot; it was left alone until its next compose.
    fn ic2_c7d_old_illustration_without_snapshot_goes_onto_the_sheet() {
        let s = sets("120");
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        s.db()
            .execute(
                "UPDATE illustrations SET lines_snapshot='',sheet_key=NULL WHERE view_id=?1",
                [s.front],
            )
            .unwrap();
        let (runs, style) = (s.runs().len(), s.calls("style"));
        let events = s.changed_events();
        // Depth is not on Front: a value event that changes nothing Front shows.
        s.change(D, "50");
        assert_eq!(s.changed_events(), events + 1);
        assert_eq!((s.runs().len(), s.calls("style")), (runs, style));
        let key = |s: &S| -> Option<String> {
            s.db()
                .query_row(
                    "SELECT sheet_key FROM illustrations WHERE view_id=?1",
                    [s.front],
                    |r| r.get(0),
                )
                .unwrap()
        };
        assert!(key(&s).is_some(), "on the sheet");
        let (_, _, _, _, _, lines) = s.row(s.front);
        let g = s.effective();
        assert_eq!(
            lines,
            place::lines_snapshot(&place::view_lines(&g, s.front))
        );
    }

    // ---- C8: publishing in the effective order -------------------------------------------------

    #[test]
    fn ic2_c8a_sets_added_view_is_sent_in_effective_order() {
        let s = sets("190");
        let top = guide(&s.a)
            .set_view_add(s.set, "Top", Some(s.shots[0]), None)
            .unwrap()
            .guide
            .views
            .iter()
            .find(|v| v.name == "Top")
            .unwrap()
            .id;
        crate::sheet::fixtures::confirm_in_set(&s.a, s.set, top, &[W], &[H]);
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        for view in [s.front, top] {
            assert!(s.row(view).2.is_some(), "a WebP");
            s.api().approve(s.illustration(view)).unwrap();
        }
        let item = s.preview();
        assert_eq!((item.drawings_sent, item.drawings_not_ready), (2, 0));
        let publish = s.a.app.publish.as_ref().unwrap();
        publish
            .confirm_as_shown(&[s.session], "Publish images")
            .unwrap();
        for _ in 0..12 {
            s.a.tick(1100).unwrap();
            s.a.complete_all_renders().unwrap();
        }
        let conn = s.db();
        let id: i64 = conn
            .query_row(
                "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
                [s.session],
                |r| r.get(0),
            )
            .unwrap();
        let frozen = s.a.store().publish_item(id).unwrap().frozen_illustrations;
        let expected: Vec<FrozenIllustration> = [s.front, top]
            .into_iter()
            .map(|view| FrozenIllustration {
                illustration_id: s.illustration(view),
                webp_sha: s.row(view).2.unwrap(),
                format: psm_core::domain::illustration::DeliveredFormat::Png,
            })
            .collect();
        assert_eq!(frozen, expected);
        let webps: Vec<String> =
            s.a.fake_shop()
                .staged_filenames()
                .into_iter()
                .filter(|f| f.ends_with(".png"))
                .collect();
        assert_eq!(webps.len(), 2, "{webps:?}");
        let external =
            s.a.store()
                .item_link(s.item, "shopify")
                .unwrap()
                .unwrap()
                .external_id;
        let list =
            s.a.fake_shop()
                .file_list(&external, DRAWINGS)
                .expect("the drawings field");
        assert_eq!(list.as_array().map(Vec::len), Some(2), "{list}");
    }

    #[test]
    fn ic2_c8b_view_left_out_by_the_set_is_neither_sent_nor_unchecked() {
        let s = sets("120");
        guide(&s.a)
            .set_leave_out(s.set, GuideEntity::View, s.side)
            .unwrap();
        s.deliver(s.shots[0], "sideboard_front", "sideboard_front");
        s.deliver(s.shots[1], "sideboard_side", "sideboard_side");
        for view in [s.front, s.side] {
            s.api().approve(s.illustration(view)).unwrap();
        }
        assert_eq!(s.preview().drawings_sent, 2);
        s.change(W, "190");
        let item = s.preview();
        assert_eq!((item.drawings_sent, item.drawings_not_ready), (1, 0));
        let publish = s.a.app.publish.as_ref().unwrap();
        publish
            .confirm_as_shown(&[s.session], "Publish images")
            .unwrap();
        let id: i64 = s
            .db()
            .query_row(
                "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
                [s.session],
                |r| r.get(0),
            )
            .unwrap();
        let frozen = s.a.store().publish_item(id).unwrap().frozen_illustrations;
        assert_eq!(
            frozen.iter().map(|f| f.illustration_id).collect::<Vec<_>>(),
            [s.illustration(s.front)]
        );
    }
}

// ==== U3: the shot picker's groups (C9(a)); C9(b) is `id2_c29c` in the desktop crate =============

fn photo_fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../illustrate/fixtures/photos")
        .join(name)
}

#[test]
fn ic2_c9a_shot_groups_original_then_sets_with_their_own_photos() {
    use psm_core::{
        domain::dimension_guide::GuideShotGroup, services::dimension_guide::shot_groups,
        services::template_rules::ShotChangeInput,
    };
    let f = fx();
    let t = templates(&f.a);
    t.container_example_set(f.shots[0], &photo_fixture("sideboard_front.jpg"))
        .unwrap();
    t.container_example_set(f.shots[1], &photo_fixture("sideboard_side.jpg"))
        .unwrap();
    let r = rules(&f.a);
    r.rule_type_example_set(f.set, f.shots[0], &photo_fixture("chest_front.jpg"))
        .unwrap();
    let views = r
        .rule_shot_add(f.set, Some(&photo_fixture("cabinet_side.jpg")))
        .unwrap();
    let wide = views[0]
        .shots
        .iter()
        .find(|s| s.mark == psm_core::domain::template::ShotMark::Added)
        .unwrap()
        .container
        .clone();
    r.rule_shot_label_set(wide.id, "Side wide", "").unwrap();
    let template = t.get(TYPE).unwrap().unwrap();
    let path_of = |id: i64| {
        template
            .containers
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .example_path
            .clone()
    };
    let groups: Vec<GuideShotGroup> = shot_groups(&t, &r, TYPE).unwrap();
    let names: Vec<(Option<i64>, &str)> =
        groups.iter().map(|g| (g.set_id, g.name.as_str())).collect();
    assert_eq!(names.len(), 2);
    assert_eq!(names[0], (None, "Original"));
    assert_eq!(names[1].0, Some(f.set));
    let shots = |g: &GuideShotGroup| {
        g.shots
            .iter()
            .map(|s| (s.container_id, s.shoot_no, s.name.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shots(&groups[0]),
        [(f.shots[0], 1, None), (f.shots[1], 2, None)]
    );
    assert_eq!(
        groups[0]
            .shots
            .iter()
            .map(|s| s.example_path.clone())
            .collect::<Vec<_>>(),
        [path_of(f.shots[0]), path_of(f.shots[1])]
    );
    assert_eq!(
        shots(&groups[1]),
        [
            (f.shots[0], 1, None),
            (f.shots[1], 2, None),
            (wide.id, 3, Some("Side wide".to_owned()))
        ]
    );
    // The set's replaced photo on shot 1, the Original's on shot 2, the added shot's own.
    let set_front = groups[1].shots[0].example_path.clone().unwrap();
    assert_ne!(Some(set_front.clone()), path_of(f.shots[0]));
    assert!(std::path::Path::new(&set_front).is_file(), "{set_front}");
    assert_eq!(groups[1].shots[1].example_path, path_of(f.shots[1]));
    let added = groups[1].shots[2].example_path.clone().unwrap();
    assert!(std::path::Path::new(&added).is_file(), "{added}");
    // A shot the set leaves out is not in its group.
    r.rule_shot_set(
        f.set,
        f.shots[1],
        ShotChangeInput {
            left_out: true,
            presets: Default::default(),
        },
    )
    .unwrap();
    let groups = shot_groups(&t, &r, TYPE).unwrap();
    assert!(
        !groups[1].shots.iter().any(|s| s.container_id == f.shots[1]),
        "left-out shot 2 is not offered in the set"
    );
    assert!(groups[0].shots.iter().any(|s| s.container_id == f.shots[1]));
}
