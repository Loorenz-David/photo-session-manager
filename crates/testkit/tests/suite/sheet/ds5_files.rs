//! DS5 (book `08D` MC-DI13; `07A` staged uploads and crash recovery): each delivered drawing
//! knows its file format. Old WebP drawings go on as WebP, a PNG is named, sent, found after a
//! crash and removed as PNG. Since DS7 every drawing composed is a PNG sheet; a drawing from before
//! it (`old_webp`) is a WebP file in the illustrator's folder, its row with `file_format = 'webp'`,
//! layout 3 and no sheet key. One test per criterion row of `plans/DS5_delivered_files.md`; the
//! drawings are made by the illustrator with ID2's seams (fake cut-out, image edit and check),
//! the shop is the fake shop; nothing leaves the machine.

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        illustration::DeliveredFormat,
        publish::{DefinitionLink, PublishItem, RemoteMediaStatus},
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
use psm_integrations::{
    commerce::shopify::{PollConfig, ShopifyAdapter, ShopifyConfig, transport::HttpReply},
    session_delete,
};
use psm_research::{
    domain::Stage,
    fakes::{FakeImageEdit, FakeModel},
    illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
    illustrator::{api::IllustratorApi, files::IllustrationFiles},
};
use psm_testkit::{
    ConfirmAsShown, TestApp, clock::ManualClock, fake_transport::FakeTransport,
    fixtures::shopify::fixture,
};
use rusqlite::{Connection, params};
use serde_json::{Value as Json, json};
use std::{path::PathBuf, sync::Arc};

pub(super) const TYPE: &str = "Sideboards";
pub(super) const W: &str = "custom.width";
pub(super) const H: &str = "custom.height";
const DAMAGE: &str = "custom.damage_report";
pub(super) const DRAWINGS: &str = "custom.test_illustration_drawings";
const SKU: &str = "VF-2410";
const OTHER_SKU: &str = "VF-2411";

// ---- fixture ---------------------------------------------------------------------------------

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

pub(super) fn definition(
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

/// A small RGBA PNG of one colour (`tag` picks it), standing in for a sheet.
fn png_bytes(tag: u8) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(24, 24, image::Rgba([tag, 200 - tag, 40, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

pub(super) struct Files {
    pub(super) a: TestApp,
    /// The sessions made, in order (the first is the one the tests publish).
    pub(super) sessions: Vec<(i64, i64)>,
    /// Front (width and height lines) and Side (height line only), in guide order.
    pub(super) views: Vec<i64>,
}

/// A Sideboards item `SKU` (width 180, height 75 cm) with a two-shot template and a guide of
/// Front (shot 1; width and height) and Side (shot 2; height): a width change recomposes Front
/// alone. The shop maps the drawings key as a file list; approval is off; research is off.
pub(super) fn setup() -> Files {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(1_765_000_000_000);
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-ds5-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.research = None;
    settings.illustrator = Some(
        json!({"quiet_seconds": 1, "needs_approval": false, "prices": [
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
        definition(W, CoreType::Dimension, AttributeGroup::Details),
        definition(H, CoreType::Dimension, AttributeGroup::Details),
        definition(DAMAGE, CoreType::MediaList, AttributeGroup::Condition),
        definition(DRAWINGS, CoreType::MediaList, AttributeGroup::Dimensions),
    ];
    AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
        .refresh_schema(a.fake_shop())
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let containers: Vec<i64> = templates
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect();
    let guides = DimensionGuideService::new(a.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    let front = guides
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let guide = guides
        .view_add(TYPE, "Side", Some(containers[1]), None)
        .unwrap();
    let side = guide.views[1].id;
    let width = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == W)
        .unwrap()
        .id;
    let side_width = guide
        .lines
        .iter()
        .find(|l| l.view_id == side && l.dimension_id == width)
        .unwrap()
        .id;
    guides.line_remove(side_width).unwrap();
    for view in [front, side] {
        super::fixtures::confirm(&a, view, &[W], &[H]);
    }
    let mut f = Files {
        a,
        sessions: Vec::new(),
        views: vec![front, side],
    };
    f.add_item(SKU);
    f
}

impl Files {
    /// A new local item `sku` of the type (180 × 75 cm) and its session.
    fn add_item(&mut self, sku: &str) -> usize {
        let (item, session) = self
            .a
            .items()
            .create_local(sku, "Sideboard", TYPE, None)
            .unwrap();
        for (key, value) in [(W, "180"), (H, "75")] {
            self.a
                .attributes(Some("shopify"))
                .set_value(
                    item.id,
                    key,
                    json!({"value": value, "unit": "CENTIMETERS"}),
                    Provenance::Human,
                )
                .unwrap();
        }
        self.sessions.push((session.session.id, item.id));
        self.sessions.len() - 1
    }
    pub(super) fn session(&self) -> i64 {
        self.sessions[0].0
    }
    fn api(&self) -> Arc<dyn IllustratorApi> {
        self.a.app.illustrator.clone().expect("the illustrator")
    }
    pub(super) fn files(&self) -> IllustrationFiles {
        IllustrationFiles::new(&self.a.app.paths.root)
    }
    pub(super) fn db(&self) -> Connection {
        Connection::open(self.a.app.paths.db()).unwrap()
    }
    /// Shot `n` (1-based) of session number `s` taken and drawn by the illustrator; a real RAW
    /// (hash, editor image) so that the photo publishes too. Each (session, shot) has its own
    /// fixture, so no two drawings share a file by chance (the files are content addressed).
    pub(super) fn draw(&self, s: usize, n: usize) {
        let name = [
            [
                "sideboard_front",
                "sideboard_side",
                "table_main",
                "cabinet_side",
            ],
            ["chest_front", "chest_side", "dchairA_main", "dchairA_side"],
        ][s][n - 1];
        let fakes = self.a.research_fakes();
        fakes.cutout.set(FakeCutout::new(silhouette(name)));
        fakes
            .image
            .reply(psm_research::fakes::drawing_of_crop(&drawing(name)), None);
        fakes
            .model
            .reply(Stage::Check, "check:1", check_answer(name));
        let folder = self.a.dir.path().join("Capture/raws");
        std::fs::create_dir_all(&folder).unwrap();
        let raw = folder.join(format!("IMG_{s}_{n}.ARW"));
        std::fs::write(&raw, format!("raw {s} {n}")).unwrap();
        let p = self
            .a
            .store()
            .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
                session_id: self.sessions[s].0,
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
        std::fs::write(&path, fx(&format!("photos/{name}.jpg"))).unwrap();
        store
            .complete_preview(&p.raw_path, generation, path.to_str().unwrap(), None, None)
            .unwrap();
        self.research_tick(1_100);
    }
    pub(super) fn research_tick(&self, ms: i64) {
        self.a.clock.advance(ms);
        self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
    }
    /// The illustration row of view `v` in session number `s`: (id, delivered sha, format, sheet
    /// key, drawing layer sha).
    pub(super) fn row(&self, s: usize, v: usize) -> (i64, String, String, Option<String>, String) {
        self.db()
            .query_row(
                "SELECT i.id,i.webp_sha,i.file_format,i.sheet_key,d.drawing_sha FROM illustrations i \
                 JOIN illustration_drawings d ON d.id=i.drawing_id \
                 WHERE i.session_id=?1 AND i.view_id=?2",
                [self.sessions[s].0, self.views[v]],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap()
    }
    /// View `v` of session number `s` delivers a WebP, as a build before the sheet left it.
    /// Returns its sha.
    pub(super) fn old_webp(&self, s: usize, v: usize) -> String {
        let sha = self
            .files()
            .put_webp(format!("a WebP of layout 3, session {s}, view {v}").as_bytes())
            .unwrap();
        let changed = self
            .db()
            .execute(
                "UPDATE illustrations SET webp_sha=?1,file_format='webp',sheet_key=NULL,\
                 layout_version=3 WHERE session_id=?2 AND view_id=?3",
                params![sha, self.sessions[s].0, self.views[v]],
            )
            .unwrap();
        assert_eq!(changed, 1);
        sha
    }
    /// The first session's publish confirmed by a build before the sheet, with a WebP for each of
    /// `views`. Returns their shas.
    pub(super) fn confirm_with_webp<const N: usize>(&self, views: [usize; N]) -> [String; N] {
        self.confirm();
        let shas = views.map(|v| self.old_webp(0, v));
        super::fixtures::frozen_as_they_are(&self.a, self.session());
        shas
    }
    /// View `v` of the first session delivers `bytes` as a PNG.
    /// Returns the PNG's sha.
    fn deliver_png(&self, v: usize, bytes: &[u8]) -> String {
        let sha = self
            .files()
            .put_delivered(bytes, DeliveredFormat::Png)
            .unwrap();
        self.point_at_png(0, v, &sha);
        sha
    }
    /// View `v` of session number `s` names `sha` as its delivered file, format PNG.
    fn point_at_png(&self, s: usize, v: usize, sha: &str) {
        let changed = self
            .db()
            .execute(
                "UPDATE illustrations SET webp_sha=?1,file_format='png' \
                 WHERE session_id=?2 AND view_id=?3",
                params![sha, self.sessions[s].0, self.views[v]],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }
    /// The card list's file path of view `v` in the first session.
    fn card_path(&self, v: usize) -> PathBuf {
        self.card_path_of(0, v)
    }
    /// The card list's file path of view `v` in session number `s`.
    fn card_path_of(&self, s: usize, v: usize) -> PathBuf {
        self.api()
            .list(self.sessions[s].0)
            .unwrap()
            .cards
            .into_iter()
            .find(|c| c.view_id == self.views[v])
            .unwrap()
            .webp_path
            .expect("a delivered file")
    }
    pub(super) fn confirm(&self) {
        self.a
            .app
            .publish
            .as_ref()
            .unwrap()
            .confirm_as_shown(&[self.session()], "Publish images")
            .unwrap();
    }
    pub(super) fn drain(&self) {
        for _ in 0..12 {
            self.a.tick(1100).unwrap();
            self.a.complete_all_renders().unwrap();
        }
    }
    pub(super) fn latest(&self) -> PublishItem {
        let id: i64 = self
            .db()
            .query_row(
                "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
                [self.session()],
                |r| r.get(0),
            )
            .unwrap();
        self.a.store().publish_item(id).unwrap()
    }
    /// The drawings staged with the shop: (filename, media type, sha of the bytes uploaded).
    pub(super) fn drawings_staged(&self) -> Vec<(String, String, Option<String>)> {
        let shop = self.a.fake_shop();
        shop.staged_filenames()
            .into_iter()
            .zip(shop.staged_mime_types())
            .filter(|(name, _)| name.contains("-dim-"))
            .map(|(name, mime)| {
                let sha = shop.uploaded_sha(&name);
                (name, mime, sha)
            })
            .collect()
    }
    fn file_creates(&self) -> usize {
        self.a
            .fake_shop()
            .mutation_ops()
            .iter()
            .filter(|op| op.as_str() == "file_create")
            .count()
    }
    /// The first session's frozen drawings as stored (the JSON text of `frozen_illustrations`).
    fn frozen_text(&self) -> Json {
        let text: String = self
            .db()
            .query_row(
                "SELECT frozen_illustrations FROM publish_items WHERE session_id=?1 \
                 ORDER BY id DESC LIMIT 1",
                [self.session()],
                |r| r.get(0),
            )
            .unwrap();
        serde_json::from_str(&text).unwrap()
    }
    /// The width of the first session's item set to `cm`; Front is recomposed with no call.
    pub(super) fn set_width(&self, s: usize, cm: &str) {
        self.a
            .attributes(Some("shopify"))
            .set_value(
                self.sessions[s].1,
                W,
                json!({"value": cm, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
        self.research_tick(0);
    }
    /// Every column of every illustration row, as text, in id order.
    fn illustrations_dump(&self) -> Vec<Vec<Option<String>>> {
        let conn = self.db();
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('illustrations') ORDER BY cid")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let sql = format!(
            "SELECT {} FROM illustrations ORDER BY id",
            columns
                .iter()
                .map(|c| format!("CAST({c} AS TEXT)"))
                .collect::<Vec<_>>()
                .join(",")
        );
        let mut stmt = conn.prepare(&sql).unwrap();
        let mut out = vec![columns.iter().map(|c| Some(c.clone())).collect()];
        out.extend(
            stmt.query_map([], |r| {
                (0..columns.len())
                    .map(|i| r.get::<_, Option<String>>(i))
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .unwrap()
            .map(Result::unwrap),
        );
        out
    }
}

/// Front (WebP, from before the sheet) and Side (a PNG delivered file); Side's PNG bytes are returned.
fn webp_and_png() -> (Files, Vec<u8>) {
    let f = setup();
    f.draw(0, 1);
    f.draw(0, 2);
    f.old_webp(0, 0);
    let bytes = png_bytes(11);
    f.deliver_png(1, &bytes);
    (f, bytes)
}

fn stem(view: usize, sha: &str) -> String {
    format!("{SKU}-dim-{:02}-{}", view + 1, &sha[..12])
}

// ---- C1: the two columns on an existing database ---------------------------------------------

/// Two drawings: Front of the first session, published, and Front of a second session, not.
#[test]
fn ds5_c1a_open_without_the_columns_reads_webp_and_changes_nothing_twice() {
    let mut f = setup();
    f.draw(0, 1);
    f.confirm_with_webp([0]);
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    let other = f.add_item(OTHER_SKU);
    f.draw(other, 1);
    f.old_webp(other, 0);
    let paths = |f: &Files| (f.card_path_of(0, 0), f.card_path_of(other, 0));
    let paths_before = paths(&f);
    // A database from before DS5: the illustrations table without the two columns.
    {
        let conn = f.db();
        conn.execute("ALTER TABLE illustrations DROP COLUMN sheet_key", [])
            .unwrap();
        conn.execute("ALTER TABLE illustrations DROP COLUMN file_format", [])
            .unwrap();
    }
    f.a.kill_and_restart().unwrap();
    let rows: Vec<(String, Option<String>)> = f
        .db()
        .prepare("SELECT file_format,sheet_key FROM illustrations ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows, [("webp".into(), None), ("webp".into(), None)]);
    let paths_after = paths(&f);
    assert_eq!(paths_after, paths_before, "paths unchanged");
    for path in [&paths_after.0, &paths_after.1] {
        assert!(path.to_string_lossy().ends_with(".webp") && path.is_file());
    }
    let dump = f.illustrations_dump();
    f.a.kill_and_restart().unwrap();
    assert_eq!(
        f.illustrations_dump(),
        dump,
        "a second open changes nothing"
    );
    assert_eq!(paths(&f), paths_before);
}

// ---- C2: the card list -----------------------------------------------------------------------

#[test]
fn ds5_c2a_each_card_path_has_its_rows_ending_and_the_file_exists() {
    let (f, bytes) = webp_and_png();
    let (_, front_sha, front_format, _, _) = f.row(0, 0);
    let (_, side_sha, side_format, _, _) = f.row(0, 1);
    assert_eq!(
        (front_format.as_str(), side_format.as_str()),
        ("webp", "png")
    );
    let front = f.card_path(0);
    let side = f.card_path(1);
    assert_eq!(
        front.file_name().unwrap().to_string_lossy(),
        format!("{front_sha}.webp")
    );
    assert_eq!(
        side.file_name().unwrap().to_string_lossy(),
        format!("{side_sha}.png")
    );
    assert!(front.is_file());
    assert_eq!(std::fs::read(&side).unwrap(), bytes, "the PNG itself");
}

// ---- C3: publish sends each file in its own format -------------------------------------------

#[test]
fn ds5_c3a_publish_stages_webp_as_webp_and_png_as_png_with_their_bytes() {
    let (f, _) = webp_and_png();
    let (_, side_sha, ..) = f.row(0, 1);
    let [front_sha] = f.confirm_with_webp([0]);
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert_eq!(
        f.drawings_staged(),
        [
            (
                format!("{}.webp", stem(0, &front_sha)),
                "image/webp".to_string(),
                Some(front_sha.clone())
            ),
            (
                format!("{}.png", stem(1, &side_sha)),
                "image/png".to_string(),
                Some(side_sha.clone())
            ),
        ]
    );
}

// ---- C4: a resumed publish uses the frozen format --------------------------------------------

#[test]
fn ds5_c4a_item_frozen_without_a_format_is_sent_as_webp() {
    let mut f = setup();
    f.draw(0, 1);
    let [sha] = f.confirm_with_webp([0]);
    // An item frozen before the update: its entries carry no format.
    let mut frozen = f.frozen_text();
    for entry in frozen.as_array_mut().unwrap() {
        assert!(entry.as_object_mut().unwrap().remove("format").is_some());
    }
    assert_eq!(
        frozen,
        json!([{"illustration_id": f.row(0, 0).0, "webp_sha": sha}])
    );
    f.db()
        .execute(
            "UPDATE publish_items SET frozen_illustrations=?1 WHERE session_id=?2",
            params![frozen.to_string(), f.session()],
        )
        .unwrap();
    f.a.kill_and_restart().unwrap();
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert_eq!(
        f.drawings_staged(),
        [(
            format!("{}.webp", stem(0, &sha)),
            "image/webp".to_string(),
            Some(sha.clone())
        )]
    );
}

#[test]
fn ds5_c4b_item_frozen_with_png_is_sent_as_png() {
    let mut f = setup();
    f.draw(0, 1);
    let sha = f.deliver_png(0, &png_bytes(21));
    f.confirm();
    assert_eq!(
        f.frozen_text(),
        json!([{"illustration_id": f.row(0, 0).0, "webp_sha": sha, "format": "png"}])
    );
    f.a.kill_and_restart().unwrap();
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert_eq!(
        f.drawings_staged(),
        [(
            format!("{}.png", stem(0, &sha)),
            "image/png".to_string(),
            Some(sha.clone())
        )]
    );
}

// ---- C5: after a crash the PNG already in the shop is found ----------------------------------

#[test]
fn ds5_c5a_png_created_before_a_crash_is_found_and_not_uploaded_again() {
    let mut f = setup();
    f.draw(0, 1);
    let sha = f.deliver_png(0, &png_bytes(31));
    let before = f.file_creates();
    // The process dies right after the shop created the file, before the app recorded its id.
    f.a.fake_shop().fail_after_effect("file_create");
    f.confirm();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f.drain()));
    assert!(outcome.is_err(), "the run was killed");
    let name = format!("{}.png", stem(0, &sha));
    assert!(
        f.a.fake_shop()
            .state
            .lock()
            .unwrap()
            .files
            .iter()
            .any(|m| m.filename.as_deref() == Some(name.as_str())),
        "the shop already has {name}"
    );
    f.a.kill_and_restart().unwrap();
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    assert_eq!(f.drawings_staged().len(), 1, "no second staging");
    assert_eq!(f.file_creates() - before, 1, "no second file");
    let created: String =
        f.a.fake_shop()
            .state
            .lock()
            .unwrap()
            .files
            .iter()
            .find(|m| m.filename.as_deref() == Some(name.as_str()))
            .unwrap()
            .id
            .clone();
    let (link_id, state): (Option<String>, String) = f
        .db()
        .query_row(
            "SELECT external_id,upload_state FROM illustration_links WHERE webp_sha=?1",
            [&sha],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        (link_id.as_deref(), state.as_str()),
        (Some(created.as_str()), "ready")
    );
}

/// The Shopify adapter recognises a file still processing (no CDN name yet) by its alt text
/// `<stem>.png`.
#[test]
fn ds5_c5b_adapter_finds_a_processing_file_by_its_png_alt() {
    let fake = Arc::new(FakeTransport::new());
    let mut token = fixture("sv0_token").reply();
    token.body["access_token"] = json!("T1-psm-access-token");
    fake.on_form_always(
        "https://example.myshopify.com/admin/oauth/access_token",
        token,
    );
    let adapter = ShopifyAdapter::new(
        ShopifyConfig {
            shop_domain: "example.myshopify.com".into(),
            api_version: "2026-10".into(),
            client_id: "psm-test-client-id".into(),
            client_secret: "SECRET-XYZ".into(),
            condition_photos_key: DAMAGE.into(),
        },
        fake.clone(),
        Arc::new(ManualClock::new(1_000_000)),
        PollConfig {
            interval_ms: 0,
            attempts: 5,
            retries: 3,
            retry_wait_ms: 0,
        },
    );
    let stem = "VF-2410-dim-02-abcdef012345";
    fake.on_graphql(
        "FilesByName",
        Some(&json!({ "query": format!("filename:{stem}") })),
        vec![HttpReply::new(
            200,
            json!({ "data": { "files": {
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "nodes": [
                    { "id": "gid://shopify/MediaImage/7", "fileStatus": "PROCESSING",
                      "alt": format!("{stem}.png"), "image": null },
                    { "id": "gid://shopify/MediaImage/8", "fileStatus": "PROCESSING",
                      "alt": "VF-2410-dim-03-abcdef012345.png", "image": null },
                ],
            } } }),
        )],
    );
    let found = adapter.list_files_by_name(stem).unwrap();
    assert_eq!(
        found
            .iter()
            .map(|m| (m.id.as_str(), m.filename.as_deref(), m.status))
            .collect::<Vec<_>>(),
        [(
            "gid://shopify/MediaImage/7",
            None,
            RemoteMediaStatus::Processing
        )]
    );
}

// ---- C6: forget_files through a redraw -------------------------------------------------------

/// Front of the first session delivers, as a PNG, the sha that is the drawing layer of another
/// session's drawing. Returns that sha and its `.png` path.
fn shared_png() -> (Files, String, PathBuf) {
    let mut f = setup();
    f.draw(0, 1);
    let other = f.add_item(OTHER_SKU);
    f.draw(other, 1);
    let (_, _, _, _, layer) = f.row(other, 0);
    let path = f.files().png_path(&layer);
    assert!(path.is_file(), "the other drawing's layer");
    f.point_at_png(0, 0, &layer);
    assert_eq!(f.card_path(0), path, "Front delivers it");
    (f, layer, path)
}

#[test]
fn ds5_c6a_redraw_keeps_a_png_still_used_as_a_drawing_layer_then_it_goes_with_the_last_use() {
    let (f, sha, path) = shared_png();
    f.set_width(0, "200");
    let (_, after, format, _, _) = f.row(0, 0);
    assert_ne!(after, sha, "Front was recomposed");
    assert_eq!(format, "png", "onto its sheet");
    assert!(path.is_file(), "still the other session's drawing layer");
    session_delete::delete(&f.a.app.handles(), f.sessions[1].0).unwrap();
    assert!(!path.exists(), "gone with its last use");
}

#[test]
fn ds5_c6b_redraw_removes_the_png_when_its_delivered_use_was_the_last() {
    let (f, sha, path) = shared_png();
    session_delete::delete(&f.a.app.handles(), f.sessions[1].0).unwrap();
    assert!(path.is_file(), "still Front's delivered file");
    f.set_width(0, "200");
    let (_, after, format, _, _) = f.row(0, 0);
    assert_ne!(after, sha, "Front was recomposed");
    assert_eq!(format, "png", "onto its sheet");
    assert!(!path.exists(), "no use left: removed by the redraw");
}

// ---- C7: Delete session ----------------------------------------------------------------------

#[test]
fn ds5_c7a_delete_session_removes_its_png_and_webp_and_keeps_another_sessions_files() {
    let (mut f, _) = webp_and_png();
    let other = f.add_item(OTHER_SKU);
    f.draw(other, 1);
    f.draw(other, 2);
    // The scans of those draws put the first session's Front on the sheet: old again.
    f.old_webp(0, 0);
    f.old_webp(other, 0);
    let other_png = png_bytes(71);
    let other_sha = f
        .files()
        .put_delivered(&other_png, DeliveredFormat::Png)
        .unwrap();
    f.point_at_png(other, 1, &other_sha);
    let files = |s: usize| -> Vec<PathBuf> {
        let (_, front, ..) = f.row(s, 0);
        let (_, side, ..) = f.row(s, 1);
        vec![
            f.files().delivered_path(&front, DeliveredFormat::Webp),
            f.files().delivered_path(&side, DeliveredFormat::Png),
        ]
    };
    let gone = files(0);
    let kept = files(other);
    assert!(gone.iter().chain(&kept).all(|p| p.is_file()));

    session_delete::delete(&f.a.app.handles(), f.session()).unwrap();

    assert!(
        gone.iter().all(|p| !p.exists()),
        "the session's WebP and PNG are gone"
    );
    let rows: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM illustrations WHERE session_id=?1",
            [f.session()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0, "its rows are gone");
    assert!(
        kept.iter().all(|p| p.is_file()),
        "the other session's files stay"
    );
    assert_eq!(f.row(other, 1).2, "png");
}
