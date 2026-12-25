//! ID4·U2: publishing the dimension drawings (master plan illustrator §5 PB.1, PB.3–PB.6) through
//! the wired App with the fake shop. The drawings are made by the illustrator with ID2's seams
//! (fake cut-out, image edit and check model); nothing leaves the machine. One test per criterion
//! row of `plans/ID4_publish.md` (U2); C6(a) is the unit test in `mechanisms/illustrations.rs`,
//! C7(c) the Vitest `id4_publish_line.test.tsx`.

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        publish::{DefinitionLink, FrozenIllustration, PublishItem, PublishPreviewItem},
        session::PublishStep,
    },
    mechanisms::hash::sha256_file,
    ports::{clock::Clock, commerce::CommerceAdapter, secrets::SecretStore},
    services::{
        attributes::AttributesService,
        dimension_guide::DimensionGuideService,
        template_placement::{HandAction, drop_on_container},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    domain::Stage,
    fakes::{FakeImageEdit, FakeModel},
    illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
    illustrator::api::IllustratorApi,
};
use psm_testkit::{ConfirmAsShown, TestApp};
use serde_json::{Value as Json, json};
use std::sync::Arc;

use super::cr42_publish_approves::by;

const TYPE: &str = "Sideboards";
const W: &str = "custom.width";
const H: &str = "custom.height";
const DAMAGE: &str = "custom.damage_report";
pub(super) const DRAWINGS: &str = "custom.test_illustration_drawings";
const SKU: &str = "VF-2310";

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
        CoreType::MediaList => (json!({}), "list.file_reference"),
        _ => (json!({}), "single_line_text_field"),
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

/// What the shop defines: width and height, the damage report and (unless `None`) the drawings
/// key as `drawings`.
fn shop_schema(a: &TestApp, drawings: Option<CoreType>) {
    let mut definitions = vec![
        definition(W, CoreType::Dimension, AttributeGroup::Details),
        definition(H, CoreType::Dimension, AttributeGroup::Details),
        definition(DAMAGE, CoreType::MediaList, AttributeGroup::Condition),
    ];
    if let Some(core_type) = drawings {
        let group = if core_type == CoreType::MediaList {
            AttributeGroup::Dimensions
        } else {
            AttributeGroup::Details
        };
        definitions.push(definition(DRAWINGS, core_type, group));
    }
    a.fake_shop().state.lock().unwrap().definitions = definitions;
    AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
        .refresh_schema(a.fake_shop())
        .unwrap();
}

pub(super) struct Pub {
    pub(super) a: TestApp,
    pub(super) session: i64,
    pub(super) item: i64,
    pub(super) views: Vec<i64>,
}

/// A Sideboards item (width 180, height 75 cm) with a template of `views.len()` shots and a guide
/// whose views (named `views`, in that order) each sit on their own shot: the first with the
/// width and height lines, the others with the height line only (so a width change redraws the
/// first view alone); the shop maps the drawings key as a file list; research is off.
pub(super) fn setup(views: &[&str], needs_approval: bool) -> Pub {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(1_765_000_000_000);
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-id4-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.research = None;
    settings.illustrator = Some(
        json!({"quiet_seconds": 1, "needs_approval": needs_approval, "prices": [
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
    shop_schema(&a, Some(CoreType::MediaList));
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    let mut containers = Vec::new();
    for _ in views {
        containers = templates
            .container_add(t.id, None)
            .unwrap()
            .containers
            .iter()
            .map(|c| c.id)
            .collect();
    }
    let guides = DimensionGuideService::new(a.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    let mut ids = Vec::new();
    for (i, name) in views.iter().enumerate() {
        let guide = guides
            .view_add(TYPE, name, Some(containers[i]), None)
            .unwrap();
        let view = guide.views[i].id;
        if i > 0 {
            let width = guide
                .dimensions
                .iter()
                .find(|d| d.attribute_key == W)
                .unwrap()
                .id;
            let line = guide
                .lines
                .iter()
                .find(|l| l.view_id == view && l.dimension_id == width)
                .unwrap()
                .id;
            guides.line_remove(line).unwrap();
        }
        crate::sheet::fixtures::confirm(&a, view, &[W], &[H]);
        ids.push(view);
    }
    let (item, session) = a
        .items()
        .create_local(SKU, "Sideboard", TYPE, None)
        .unwrap();
    for (key, value) in [(W, "180"), (H, "75")] {
        a.attributes(Some("shopify"))
            .set_value(
                item.id,
                key,
                json!({"value": value, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    Pub {
        a,
        session: session.session.id,
        item: item.id,
        views: ids,
    }
}

impl Pub {
    pub(super) fn api(&self) -> Arc<dyn IllustratorApi> {
        self.a.app.illustrator.clone().expect("the illustrator")
    }
    /// Shot `n` (1-based) taken with the fixture photo `photo`, drawn as `drawing` with the check
    /// answer `check`; a real RAW (hash, editor image) so that the photo publishes too.
    pub(super) fn draw(&self, n: usize, photo: &str, drawing_name: &str, check: &str) {
        let fakes = self.a.research_fakes();
        fakes.cutout.set(FakeCutout::new(silhouette(drawing_name)));
        fakes.image.reply(
            psm_research::fakes::drawing_of_crop(&drawing(drawing_name)),
            None,
        );
        fakes
            .model
            .reply(Stage::Check, "check:1", check_answer(check));
        let folder = self.a.dir.path().join("Capture/raws");
        std::fs::create_dir_all(&folder).unwrap();
        let raw = folder.join(format!("IMG_{n}_{photo}.ARW"));
        std::fs::write(&raw, format!("raw {n} {photo}")).unwrap();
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
        drop_on_container(&hand, p.id, n as i64).unwrap();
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
        self.research_tick(1_100);
    }
    pub(super) fn research_tick(&self, ms: i64) {
        self.a.clock.advance(ms);
        self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
    }
    /// The card of view `i`: (illustration id, state).
    pub(super) fn card(&self, i: usize) -> (i64, String) {
        let view = self.api().list(self.session).unwrap();
        let card = view
            .cards
            .iter()
            .find(|c| c.view_id == self.views[i])
            .unwrap();
        (card.illustration_id.unwrap_or(0), card.state.clone())
    }
    pub(super) fn id(&self, i: usize) -> i64 {
        self.card(i).0
    }
    pub(super) fn webp_sha(&self, i: usize) -> String {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT webp_sha FROM illustrations WHERE session_id=?1 AND view_id=?2",
                [self.session, self.views[i]],
                |r| r.get(0),
            )
            .unwrap()
    }
    /// View `i` as a build before the sheet left it: a WebP, layout 3, no sheet key.
    pub(super) fn old_layout(&self, i: usize) {
        let sha = psm_research::illustrator::files::IllustrationFiles::new(&self.a.app.paths.root)
            .put_webp(b"a WebP of layout 3")
            .unwrap();
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .execute(
                "UPDATE illustrations SET webp_sha=?1,file_format='webp',sheet_key=NULL,\
                 layout_version=3 WHERE session_id=?2 AND view_id=?3",
                rusqlite::params![sha, self.session, self.views[i]],
            )
            .unwrap();
    }
    pub(super) fn preview(&self) -> PublishPreviewItem {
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
    pub(super) fn confirm(&self) {
        self.a
            .app
            .publish
            .as_ref()
            .unwrap()
            .confirm_as_shown(&[self.session], "Publish images")
            .unwrap();
    }
    pub(super) fn drain(&self) {
        for _ in 0..12 {
            self.a.tick(1100).unwrap();
            self.a.complete_all_renders().unwrap();
        }
    }
    pub(super) fn publish(&self) -> PublishItem {
        self.confirm();
        self.drain();
        self.latest()
    }
    pub(super) fn latest(&self) -> PublishItem {
        let conn = rusqlite::Connection::open(self.a.app.paths.db()).unwrap();
        let id: i64 = conn
            .query_row(
                "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
                [self.session],
                |r| r.get(0),
            )
            .unwrap();
        self.a.store().publish_item(id).unwrap()
    }
    fn external(&self) -> String {
        self.a
            .store()
            .item_link(self.item, "shopify")
            .unwrap()
            .unwrap()
            .external_id
    }
    pub(super) fn shop_list(&self) -> Option<Json> {
        self.a.fake_shop().file_list(&self.external(), DRAWINGS)
    }
    /// The drawings staged: PNG sheets since DS7 (08D MC-DI13); photos go as JPEG.
    pub(super) fn webp_staged(&self) -> Vec<String> {
        self.a
            .fake_shop()
            .staged_filenames()
            .into_iter()
            .filter(|f| f.ends_with(".png"))
            .collect()
    }
    pub(super) fn links(&self) -> Vec<(i64, String, String, Option<String>, String)> {
        let conn = rusqlite::Connection::open(self.a.app.paths.db()).unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT illustration_id,role,webp_sha,external_id,upload_state \
                 FROM illustration_links ORDER BY rowid",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
    /// A condition photo with a real RAW (as p14's `photo`).
    pub(super) fn condition_photo(&self, name: &str) -> i64 {
        let folder = self.a.dir.path().join("Capture/raws");
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{name}.ARW"));
        std::fs::write(&path, name.as_bytes()).unwrap();
        let p = self
            .a
            .store()
            .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
                session_id: self.session,
                raw_path: path.to_string_lossy().into_owned(),
                raw_hash: Some(sha256_file(&path).unwrap()),
                captured_at: Some(self.a.clock.now_ms()),
                source: psm_core::domain::photo::PhotoSource::Capture,
                created_at: self.a.clock.now_ms(),
            })
            .unwrap();
        self.a
            .fake
            .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
        self.a
            .review()
            .classify(p.id, psm_core::domain::photo::Classification::Condition)
            .unwrap();
        self.a
            .store()
            .set_missing_preview_paths(&p.raw_path, "preview.jpg")
            .unwrap();
        p.id
    }
    pub(super) fn remote_value(&self, key: &str) -> Option<Json> {
        self.a.fake_shop().file_list(&self.external(), key)
    }
    /// The attribute writes that named `key`, in order: their values.
    pub(super) fn writes_of(&self, key: &str) -> Vec<Json> {
        self.a
            .fake_shop()
            .state
            .lock()
            .unwrap()
            .attribute_writes
            .iter()
            .flatten()
            .filter(|w| w.key == key)
            .map(|w| w.value.clone())
            .collect()
    }
    pub(super) fn jpeg_staged(&self) -> Vec<String> {
        self.a
            .fake_shop()
            .staged_filenames()
            .into_iter()
            .filter(|f| f.ends_with(".jpg"))
            .collect()
    }
    pub(super) fn notification(&self) -> String {
        self.a
            .app
            .publish
            .as_ref()
            .unwrap()
            .notifications(Some(self.session))
            .unwrap()
            .into_iter()
            .max_by_key(|n| n.id)
            .expect("a notification")
            .text
    }
    /// CR33 (PD2): the session's changes of kind `drawing_redrawn` (a no-call redraw).
    fn redrawn_changes(&self) -> i64 {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM session_changes WHERE session_id=?1 AND kind='drawing_redrawn'",
                [self.session],
                |r| r.get(0),
            )
            .unwrap()
    }
    pub(super) fn set_width(&self, cm: &str) {
        self.a
            .attributes(Some("shopify"))
            .set_value(
                self.item,
                W,
                json!({"value": cm, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
        self.research_tick(0);
    }
    pub(super) fn link_id(&self, i: usize) -> String {
        let id = self.id(i);
        let sha = self.webp_sha(i);
        self.links()
            .into_iter()
            .find(|l| l.0 == id && l.2 == sha)
            .and_then(|l| l.3)
            .expect("a link for the drawing")
    }
}

pub(super) fn front_side_preview(needs_approval: bool) -> Pub {
    let p = setup(&["Front", "Side"], needs_approval);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    p.draw(
        2,
        "sideboard_front",
        "sideboard_front",
        "sideboard_front_TAMPERED",
    );
    p
}

// ---- C7: the confirmation counts -----------------------------------------------------------------

#[test]
fn id4_c7a_preview_counts_with_approval_on() {
    let p = front_side_preview(true);
    assert_eq!(p.card(0).1, "to_check");
    assert_eq!(p.card(1).1, "needs_check");
    p.api().approve(p.id(0)).unwrap();
    let item = p.preview();
    assert_eq!(
        (
            item.drawings_sent,
            item.drawings_approved_now,
            item.drawings_flagged_now,
            item.drawings_not_ready
        ),
        (2, 1, 1, 0)
    );
}

#[test]
fn id4_c7b_preview_counts_with_approval_off() {
    let p = front_side_preview(false);
    assert_eq!(p.card(0).1, "to_check");
    assert_eq!(p.card(1).1, "needs_check");
    let item = p.preview();
    assert_eq!(
        (
            item.drawings_sent,
            item.drawings_approved_now,
            item.drawings_flagged_now,
            item.drawings_not_ready
        ),
        (2, 2, 1, 0)
    );
}

/// Front, Side, Back in guide order; Front and Back `to_check` and approved, Side `needs_check`.
pub(super) fn three_views() -> Pub {
    let p = setup(&["Front", "Side", "Back"], true);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    p.draw(
        2,
        "sideboard_front",
        "sideboard_front",
        "sideboard_front_TAMPERED",
    );
    p.draw(3, "sideboard_front", "sideboard_front", "sideboard_front");
    assert_eq!(
        (p.card(0).1, p.card(1).1, p.card(2).1),
        ("to_check".into(), "needs_check".into(), "to_check".into())
    );
    p.api().approve(p.id(0)).unwrap();
    p.api().approve(p.id(2)).unwrap();
    p
}

// ---- C8: the frozen list -------------------------------------------------------------------------

#[test]
fn id4_c8a_confirm_freezes_the_sendable_drawings_in_view_order() {
    let p = three_views();
    p.confirm();
    assert_eq!(
        p.latest().frozen_illustrations,
        [
            FrozenIllustration {
                illustration_id: p.id(0),
                webp_sha: p.webp_sha(0),
                format: psm_core::domain::illustration::DeliveredFormat::Png,
            },
            FrozenIllustration {
                illustration_id: p.id(1),
                webp_sha: p.webp_sha(1),
                format: psm_core::domain::illustration::DeliveredFormat::Png,
            },
            FrozenIllustration {
                illustration_id: p.id(2),
                webp_sha: p.webp_sha(2),
                format: psm_core::domain::illustration::DeliveredFormat::Png,
            },
        ]
    );
}

// ---- C9: upload ----------------------------------------------------------------------------------

#[test]
fn id4_c9a_two_webp_uploads_two_files_two_ready_links() {
    let p = three_views();
    let files_before =
        p.a.fake_shop()
            .mutation_ops()
            .iter()
            .filter(|op| op.as_str() == "file_create")
            .count();
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    let (front, side, back) = (p.webp_sha(0), p.webp_sha(1), p.webp_sha(2));
    assert_eq!(
        p.webp_staged(),
        [
            format!("{SKU}-dim-01-{}.png", &front[..12]),
            format!("{SKU}-dim-02-{}.png", &side[..12]),
            format!("{SKU}-dim-03-{}.png", &back[..12]),
        ]
    );
    let mimes = p.a.fake_shop().staged_mime_types();
    assert_eq!(mimes.iter().filter(|m| *m == "image/png").count(), 3);
    assert_eq!(
        p.a.fake_shop()
            .mutation_ops()
            .iter()
            .filter(|op| op.as_str() == "file_create")
            .count()
            - files_before,
        3
    );
    let role = format!("attribute:{DRAWINGS}");
    let links = p.links();
    assert_eq!(links.len(), 3);
    for (link, (i, sha)) in links.iter().zip([(0, &front), (1, &side), (2, &back)]) {
        assert_eq!(
            (link.0, &link.1, &link.2, link.4.as_str()),
            (p.id(i), &role, sha, "ready")
        );
        assert!(link.3.is_some());
    }
}

#[test]
fn id4_c9b_resume_after_a_kill_between_the_two_drawings() {
    let mut p = three_views();
    let db = p.a.app.paths.db();
    let killed = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = killed.clone();
    p.a.fake_shop().set_hook(Some(Box::new(move |op: &str| {
        if op != "staged_uploads_create" || flag.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let ready: i64 = rusqlite::Connection::open(&db)
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM illustration_links WHERE upload_state='ready'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        if ready == 1 {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            panic!("simulated process kill before Side is staged");
        }
    })));
    p.confirm();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.drain()));
    assert!(outcome.is_err(), "the run was killed");
    assert!(killed.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(p.webp_staged().len(), 1, "Front only before the kill");
    p.a.fake_shop().set_hook(None);
    p.a.kill_and_restart().unwrap();
    p.drain();
    let item = p.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    let (front, side, back) = (p.webp_sha(0), p.webp_sha(1), p.webp_sha(2));
    assert_eq!(
        p.webp_staged(),
        [
            format!("{SKU}-dim-01-{}.png", &front[..12]),
            format!("{SKU}-dim-02-{}.png", &side[..12]),
            format!("{SKU}-dim-03-{}.png", &back[..12]),
        ],
        "no second staging of Front; Back once"
    );
    assert_eq!(p.writes_of(DRAWINGS).len(), 1, "one value written");
    assert_eq!(
        p.shop_list(),
        Some(json!([p.link_id(0), p.link_id(1), p.link_id(2)]))
    );
    let rows: i64 = rusqlite::Connection::open(p.a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM publish_items WHERE session_id=?1",
            [p.session],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 1, "the resume confirmed nothing again");
    // CR42·C5(a): Side was sent through the confirmation's approval.
    let side = by(&p, 1);
    assert_eq!((side.0, side.1.as_deref()), (true, Some("publish")));
}

#[test]
fn id4_c9c_details_only_item_publishes_its_drawing() {
    let p = setup(&["Front"], true);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    // A first publish creates the product and approves the drawing.
    assert_eq!(p.publish().step, PublishStep::Done);
    p.api().unapprove(p.id(0)).unwrap();
    // The item is archived (10H): its retention cleared, so it publishes its details only.
    rusqlite::Connection::open(p.a.app.paths.db())
        .unwrap()
        .execute(
            "INSERT INTO item_retention(item_id,cleared_at) VALUES (?1,?2)",
            [p.item, p.a.clock.now_ms()],
        )
        .unwrap();
    let preview = p.preview();
    assert!(preview.details_only);
    assert_eq!(
        (
            preview.drawings_sent,
            preview.drawings_approved_now,
            preview.drawings_flagged_now,
            preview.drawings_not_ready
        ),
        (1, 1, 0, 0)
    );
    let jpeg_before = p.jpeg_staged();
    let item = p.publish();
    assert!(item.details_only);
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert_eq!(p.jpeg_staged(), jpeg_before, "no photo staged");
    assert_eq!(p.webp_staged().len(), 1);
    assert_eq!(p.shop_list(), Some(json!([p.link_id(0)])));
    // CR42·C3(e): approved again by this (details-only) confirmation.
    let front = by(&p, 0);
    assert_eq!((front.0, front.1.as_deref()), (true, Some("publish")));
}

// ---- C10: update ---------------------------------------------------------------------------------

/// C9(a) with a condition photo: published once.
pub(super) fn published_three_views() -> Pub {
    let p = three_views();
    p.condition_photo("scratch");
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    p
}

#[test]
fn id4_c10a_field_holds_front_then_back_and_the_damage_report_is_unchanged() {
    let p = published_three_views();
    let list = json!([p.link_id(0), p.link_id(1), p.link_id(2)]);
    assert_eq!(p.shop_list(), Some(list.clone()));
    assert_eq!(
        p.a.fake_shop()
            .file_list_readback(&p.external(), DRAWINGS)
            .unwrap(),
        Some(list)
    );
    // The damage report holds the condition photo's file alone.
    let damage = p.remote_value(DAMAGE).expect("damage report");
    assert_eq!(damage.as_array().unwrap().len(), 1);
    assert_eq!(p.writes_of(DAMAGE), [damage]);
}

#[test]
fn id4_c10b_nothing_changed_nothing_uploaded_or_written() {
    let p = published_three_views();
    let staged = p.webp_staged();
    let writes = p.writes_of(DRAWINGS);
    assert_eq!(p.publish().step, PublishStep::Done);
    assert_eq!(p.webp_staged(), staged, "no new upload");
    assert_eq!(p.writes_of(DRAWINGS), writes, "no metafield write");
}

#[test]
fn id4_c10c_no_sendable_drawing_leaves_the_shop_list() {
    let p = setup(&["Front"], true);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    // The product exists and holds an earlier list; Front was removed.
    p.api().remove(p.id(0)).unwrap();
    let product = p.a.fake_shop().add_product(SKU, "Sideboard", None);
    p.a.items().link(p.item, "shopify", &product, None).unwrap();
    p.a.fake_shop()
        .state
        .lock()
        .unwrap()
        .values
        .entry(product.clone())
        .or_default()
        .push((DRAWINGS.into(), json!(["gid://shopify/MediaImage/earlier"])));
    let preview = p.preview();
    assert_eq!(
        (
            preview.drawings_sent,
            preview.drawings_approved_now,
            preview.drawings_flagged_now,
            preview.drawings_not_ready
        ),
        (0, 0, 0, 0)
    );
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert!(item.frozen_illustrations.is_empty());
    assert!(p.writes_of(DRAWINGS).is_empty(), "nothing written");
    assert_eq!(
        p.shop_list(),
        Some(json!(["gid://shopify/MediaImage/earlier"]))
    );
}

#[test]
fn id4_c10d_readback_mismatch_fails_naming_the_key() {
    let p = three_views();
    p.a.fake_shop().state.lock().unwrap().readback_override =
        Some((DRAWINGS.into(), json!(["gid://shopify/MediaImage/other"])));
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Failed);
    assert_eq!(
        item.error.as_deref(),
        Some(format!("attribute_verification: {DRAWINGS}").as_str())
    );
}

// ---- C11: missing field, no key ------------------------------------------------------------------

#[test]
fn id4_c11a_missing_field_publishes_everything_else_and_says_so() {
    let p = three_views();
    p.condition_photo("scratch");
    shop_schema(&p.a, None);
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert!(!p.jpeg_staged().is_empty(), "photos published");
    assert!(p.remote_value(DAMAGE).is_some(), "damage report published");
    assert!(
        p.a.fake_shop()
            .state
            .lock()
            .unwrap()
            .attribute_writes
            .iter()
            .flatten()
            .any(|w| w.key == W),
        "details published"
    );
    assert!(p.webp_staged().is_empty(), "drawings not uploaded");
    assert!(p.links().is_empty());
    assert_eq!(
        p.notification(),
        format!(
            "Published. Dimension drawings were not published: Dimension drawings field \
             {DRAWINGS} not found in the shop"
        )
    );
}

#[test]
fn id4_c11b_no_key_no_drawing_no_message() {
    let p = three_views();
    p.a.fake_shop().set_drawings_key("");
    let preview = p.preview();
    assert_eq!(
        (
            preview.drawings_sent,
            preview.drawings_approved_now,
            preview.drawings_flagged_now,
            preview.drawings_not_ready
        ),
        (0, 0, 0, 0)
    );
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert!(item.frozen_illustrations.is_empty());
    assert!(p.webp_staged().is_empty());
    assert_eq!(p.notification(), "Published");
}

// ---- C12: changed after publish ------------------------------------------------------------------

#[test]
fn id4_c12a_redraw_after_publish_marks_the_session_changed() {
    let p = published_three_views();
    assert!(!p.a.store().session(p.session).unwrap().dirty);
    let before = p.redrawn_changes();
    let front = p.webp_sha(0);
    p.set_width("200");
    assert_ne!(p.webp_sha(0), front, "Front redrawn");
    // DS7 re-derivation (MC-DI11): the width sizes all three views and gives their one scale, so
    // all three are recomposed; it was one while only the width's own line asked for it.
    assert_eq!(
        p.redrawn_changes() - before,
        3,
        "an A10 change per drawing, kind drawing_redrawn (CR33 PD2)"
    );
    let session = p.a.store().session(p.session).unwrap();
    assert!(session.dirty, "Changed after publishing");
}

#[test]
fn id4_c12b_republish_replaces_front() {
    let p = published_three_views();
    let earlier: Vec<String> = (0..3).map(|i| p.link_id(i)).collect();
    p.set_width("200");
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    // DS7 re-derivation (MC-DI11): the width sizes every view, so the three sheets are new (it was
    // Front alone).
    assert_eq!(
        p.webp_staged()[3..],
        [
            format!("{SKU}-dim-01-{}.png", &p.webp_sha(0)[..12]),
            format!("{SKU}-dim-02-{}.png", &p.webp_sha(1)[..12]),
            format!("{SKU}-dim-03-{}.png", &p.webp_sha(2)[..12]),
        ],
        "each uploaded under a new stem"
    );
    let links: Vec<String> = (0..3).map(|i| p.link_id(i)).collect();
    assert!(links.iter().all(|id| !earlier.contains(id)));
    assert_eq!(p.shop_list(), Some(json!(links)));
}

#[test]
fn id4_c12c_unapproved_later_is_approved_by_publish_again() {
    let p = published_three_views();
    let writes = p.writes_of(DRAWINGS).len();
    let staged = p.webp_staged();
    p.api().unapprove(p.id(1)).unwrap();
    assert!(!by(&p, 1).0, "Unapprove works on a publishing approval");
    let item = p.publish();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    let side = by(&p, 1);
    assert_eq!((side.0, side.1.as_deref()), (true, Some("publish")));
    assert_eq!(
        item.frozen_illustrations
            .iter()
            .map(|f| f.illustration_id)
            .collect::<Vec<_>>(),
        [p.id(0), p.id(1), p.id(2)]
    );
    assert_eq!(p.webp_staged(), staged, "no new WebP staged");
    assert_eq!(p.writes_of(DRAWINGS).len(), writes, "no new value written");
}

#[test]
fn id4_c12d_condition_photos_and_damage_report_as_without_drawings() {
    let run = |key: &str| {
        let p = three_views();
        p.a.fake_shop().set_drawings_key(key);
        p.condition_photo("scratch");
        let item = p.publish();
        assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
        // Photo stems hold each photo's random uid: compared by count and order of groups.
        let ops: Vec<String> =
            p.a.fake_shop()
                .mutation_ops()
                .into_iter()
                .filter(|op| op != "metafields_set" && op != "attributes_write")
                .collect();
        let mimes = p.a.fake_shop().staged_mime_types();
        let photo_ops = ops.len() - 3 * mimes.iter().filter(|m| *m == "image/png").count();
        (
            p.jpeg_staged().len(),
            mimes.iter().filter(|m| *m == "image/jpeg").count(),
            photo_ops,
            p.writes_of(DAMAGE),
            p.remote_value(DAMAGE),
        )
    };
    let without = run("");
    let with = run(DRAWINGS);
    assert_eq!(with, without);
}
