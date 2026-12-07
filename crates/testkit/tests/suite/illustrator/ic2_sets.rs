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
                "spec"
            ],
            vec![
                "id",
                "set_id",
                "position",
                "attribute_key",
                "label",
                "hint",
                "required"
            ],
            vec![
                "id",
                "set_id",
                "position",
                "name",
                "container_id",
                "detail_of"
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
    assert_eq!(columns(&conn, "dimension_guide_set_changes").len(), 6);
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
    assert_eq!((added.spec.side, added.spec.row), (LineSide::Bottom, 1));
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
    s.dimension_remove(f.dims[2]).unwrap();
    s.view_remove(f.views[1]).unwrap();
    s.line_remove(width).unwrap();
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
