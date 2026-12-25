use psm_core::{
    Error, Result,
    domain::{
        attribute::Definition,
        publish::{
            ConfirmedRun, DefinitionLink, MediaImage, MediaReadback, RemoteIdentity, RemoteItem,
            RemoteMedia, RemoteMediaStatus, RemoteValues, Seo, StagedTarget, StockChoice,
            StockLocation, StockLocations, StockOutcome, UploadFormat, WriteValue,
        },
        remote::CallBudget,
    },
    ports::{
        clock::Clock,
        commerce::{ALL_CAPABILITIES, CommerceAdapter, PublicListing},
    },
};
use serde_json::Value as Json;
use sha2::Digest;
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

/// P64: a callback run at the start of every fake call with the call's op name (reads and
/// mutations), on the caller's thread; tests use it to act at a precise point of a publish.
pub type CallHook = Box<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct Mutation {
    pub op: String,
    pub run_id: i64,
    pub at: i64,
}
#[derive(Default)]
pub struct FakeShop {
    pub public_listing: PublicListing,
    pub products: Vec<RemoteItem>,
    pub files: Vec<RemoteMedia>,
    pub definitions: Vec<(Definition, DefinitionLink)>,
    pub values: HashMap<String, Vec<(String, Json)>>,
    pub attribute_writes: Vec<Vec<WriteValue>>,
    pub mutations: Vec<Mutation>,
    pub reads: Vec<String>,
    pub fail_after: Option<String>,
    pub fail_before: Option<String>,
    /// DS12: this read runs past its time limit once (`timeout`, as the transport answers it).
    pub times_out: Option<String>,
    pub unreachable: bool,
    pub token_app_not_installed: bool,
    pub schema_error: bool,
    pub wrong_order: bool,
    pub delete_not_found: bool,
    pub not_found_delivered: bool,
    pub next_id: i64,
    pub staged: HashMap<String, String>,
    /// Every staged-upload filename, in request order.
    pub staged_filenames: Vec<String>,
    /// ID4: the MIME type each staged upload was declared with, in request order.
    pub staged_mime_types: Vec<String>,
    /// SHA-256 (hex) of the bytes last uploaded under each filename.
    pub uploaded_sha: HashMap<String, String>,
    pub tags: HashMap<String, Vec<String>>,
    pub descriptions: HashMap<String, String>,
    /// WC8: product id → its search texts (Shopify `seo`); a missing entry is unset.
    pub seo: HashMap<String, Seo>,
    /// WC8: every `update_seo` call's search texts, in order.
    pub seo_writes: Vec<Seo>,
    /// W5·C8(a): the shop stores a sent search title cut to this many characters.
    pub seo_title_cut: Option<usize>,
    pub readback_override: Option<(String, Json)>,
    pub identity_override: Option<RemoteIdentity>,
    /// Every `fetch_image` call: (URL, long edge asked for) (P62).
    pub image_fetches: Vec<(String, u32)>,
    /// P65: the shop's active stock locations.
    pub locations: Vec<StockLocation>,
    /// P65: the app lacks `read_locations` / `write_inventory`: locations unreadable and a create
    /// with stock fields refused (then created untracked).
    pub stock_access_denied: bool,
    /// P65: every request that carried stock fields (tracking, quantities): (op, stock).
    pub stock_requests: Vec<(String, StockChoice)>,
    /// P65: product id → its tracked stock (only products created tracked).
    pub stock: HashMap<String, StockChoice>,
    /// P65: how many times the locations were read.
    pub location_reads: usize,
    /// H1: media or file id → the original file's size the shop reports (unset = unknown).
    pub media_bytes: HashMap<String, i64>,
    /// H1: the call budget the fake answers (`None` = unknown, never wait).
    pub budget: Option<CallBudget>,
    /// H2: the ids of every `media_urls` call, in order.
    pub url_reads: Vec<Vec<String>>,
    /// H2: per URL, the answers `fetch_image` gives before it serves the image (one per call).
    pub image_faults: HashMap<String, VecDeque<ImageFault>>,
    /// H2: per media id, how many fresh addresses `media_urls` has handed out.
    pub url_versions: HashMap<String, u32>,
    /// H3: every `fetch_original` call's URL (full-size downloads), in order.
    pub original_fetches: Vec<String>,
    /// H3: per media or file id, the bytes a full-size download serves (`set_image`); unset
    /// media serve `fake_image_bytes`.
    pub images: HashMap<String, Vec<u8>>,
}

/// H3: the media id a fake CDN address names, for the stored address (`fake_image_url`) and every
/// refreshed one (`fake_refreshed_url`): the file name without `.jpg` and the query.
pub fn fake_media_of_url(url: &str) -> Option<String> {
    let bare = url.split('?').next().unwrap_or(url);
    bare.strip_prefix("https://cdn.fake-shop.test/files/")
        .and_then(|name| name.strip_suffix(".jpg"))
        .map(str::to_owned)
}

/// H2: how a `fetch_image` of a URL fails (`fail_image`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFault {
    /// The CDN says the picture is not there (`Error::ImageGone`).
    Gone,
    /// Any other failure (transport, server).
    Fail,
}

/// H2: the address `media_urls` hands out the `n`th time it is asked for `id` (1, 2, …).
pub fn fake_refreshed_url(id: &str, n: u32) -> String {
    format!("{}?v={n}", fake_image_url(id))
}

/// WC8.2: the product's search texts as the platform answers them (blank → `None`).
fn shop_seo(s: &FakeShop, id: &str) -> Seo {
    let seo = s.seo.get(id).cloned().unwrap_or_default();
    let set = |v: Option<String>| v.filter(|t| !t.trim().is_empty());
    Seo {
        title: set(seo.title),
        description: set(seo.description),
    }
}

/// The made-up CDN URL the fake shop gives a media or file id (P62; never a real host).
pub fn fake_image_url(id: &str) -> String {
    format!("https://cdn.fake-shop.test/files/{id}.jpg")
}

/// The bytes the fake shop serves for a fake CDN URL.
pub fn fake_image_bytes(url: &str) -> Vec<u8> {
    format!("JPEG bytes of {url}").into_bytes()
}
pub struct FakeCommerce {
    pub state: Mutex<FakeShop>,
    pub condition_key: String,
    /// ID4 (PB.2): the configured dimension drawings field (`""` = none; `set_drawings_key`).
    drawings_key: Mutex<String>,
    clock: Arc<dyn Clock>,
    media_poll: (Mutex<MediaPollGate>, Condvar),
    hook: Mutex<Option<Arc<CallHook>>>,
    uploads_in_flight: AtomicUsize,
    max_uploads_in_flight: AtomicUsize,
    upload_delay_ms: AtomicU64,
    fetches_in_flight: AtomicUsize,
    max_fetches_in_flight: AtomicUsize,
    fetch_delay_ms: AtomicU64,
}
#[derive(Default)]
struct MediaPollGate {
    held: bool,
    entered: bool,
}
impl FakeCommerce {
    pub fn set_public_listing(
        &self,
        hosts: Vec<String>,
        item_url: Option<String>,
        item_path_tail: String,
    ) {
        self.state.lock().unwrap().public_listing = PublicListing {
            hosts,
            item_url,
            item_path_tail,
        };
    }
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self::with_condition_key(clock, "custom.damage_report")
    }
    pub fn with_condition_key(clock: Arc<dyn Clock>, key: &str) -> Self {
        Self {
            state: Mutex::new(FakeShop::default()),
            condition_key: key.into(),
            drawings_key: Mutex::new(String::new()),
            clock,
            media_poll: (Mutex::new(MediaPollGate::default()), Condvar::new()),
            hook: Mutex::new(None),
            uploads_in_flight: AtomicUsize::new(0),
            max_uploads_in_flight: AtomicUsize::new(0),
            upload_delay_ms: AtomicU64::new(0),
            fetches_in_flight: AtomicUsize::new(0),
            max_fetches_in_flight: AtomicUsize::new(0),
            fetch_delay_ms: AtomicU64::new(0),
        }
    }
    /// ID4: the dimension drawings field the fake shop is configured with (`""` = none), as
    /// `integration.dimension_illustrations_key` configures the real adapter.
    pub fn set_drawings_key(&self, key: &str) {
        *self.drawings_key.lock().unwrap() = key.into();
    }
    /// ID4: the file list the shop holds for `key` on the product, if any.
    pub fn file_list(&self, id: &str, key: &str) -> Option<Json> {
        self.state
            .lock()
            .unwrap()
            .values
            .get(id)
            .and_then(|rows| rows.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
    }
    /// ID4: the MIME type of every staged upload, in request order.
    pub fn staged_mime_types(&self) -> Vec<String> {
        self.state.lock().unwrap().staged_mime_types.clone()
    }
    fn is_drawings_key(&self, key: &str) -> bool {
        let drawings = self.drawings_key.lock().unwrap();
        !drawings.is_empty() && *drawings == key
    }
    /// H2: every `fetch_image` takes `ms` (so parallel downloads overlap measurably).
    pub fn set_fetch_delay(&self, ms: u64) {
        self.fetch_delay_ms.store(ms, Ordering::SeqCst);
    }
    /// H2: the most `fetch_image` calls that were in flight at the same time.
    pub fn max_fetches_in_flight(&self) -> usize {
        self.max_fetches_in_flight.load(Ordering::SeqCst)
    }
    /// H2: the next `fetch_image` calls of `url` answer `faults`, one per call, before the image
    /// is served.
    pub fn fail_image(&self, url: &str, faults: Vec<ImageFault>) {
        self.state
            .lock()
            .unwrap()
            .image_faults
            .insert(url.into(), faults.into());
    }
    /// H3: a full-size download of `media_id` (at its stored or any refreshed address) serves
    /// `bytes`.
    pub fn set_image(&self, media_id: &str, bytes: Vec<u8>) {
        self.state
            .lock()
            .unwrap()
            .images
            .insert(media_id.into(), bytes);
    }
    /// H3: the URL of every `fetch_original` call, in order.
    pub fn original_fetches(&self) -> Vec<String> {
        self.state.lock().unwrap().original_fetches.clone()
    }
    /// H2: the ids of every `media_urls` call, in order.
    pub fn url_reads(&self) -> Vec<Vec<String>> {
        self.state.lock().unwrap().url_reads.clone()
    }
    /// The URL and long edge of every `fetch_image` call, in order.
    pub fn image_fetches(&self) -> Vec<(String, u32)> {
        self.state.lock().unwrap().image_fetches.clone()
    }
    /// P64: runs `hook(op)` at the start of every call (`None` removes it).
    pub fn set_hook(&self, hook: Option<CallHook>) {
        *self.hook.lock().unwrap() = hook.map(Arc::new);
    }
    fn call(&self, op: &str) {
        let hook = self.hook.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook(op);
        }
    }
    /// P64: every upload takes `ms` (so parallel uploads overlap measurably).
    pub fn set_upload_delay(&self, ms: u64) {
        self.upload_delay_ms.store(ms, Ordering::SeqCst);
    }
    /// P64: the most uploads that were in flight at the same time.
    pub fn max_uploads_in_flight(&self) -> usize {
        self.max_uploads_in_flight.load(Ordering::SeqCst)
    }
    /// The mutation op names, in order.
    pub fn mutation_ops(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap()
            .mutations
            .iter()
            .map(|m| m.op.clone())
            .collect()
    }
    pub fn hold_media_poll(&self) {
        let mut gate = self.media_poll.0.lock().unwrap();
        gate.held = true;
        gate.entered = false;
    }
    pub fn wait_for_media_poll(&self) -> bool {
        let (lock, ready) = &self.media_poll;
        let gate = lock.lock().unwrap();
        let (gate, _) = ready
            .wait_timeout_while(gate, Duration::from_secs(5), |gate| !gate.entered)
            .unwrap();
        gate.entered
    }
    /// Whether a held media poll has been entered (non-blocking).
    pub fn media_poll_entered(&self) -> bool {
        self.media_poll.0.lock().unwrap().entered
    }
    pub fn release_media_poll(&self) {
        let mut gate = self.media_poll.0.lock().unwrap();
        gate.held = false;
        self.media_poll.1.notify_all();
    }
    pub fn add_product(&self, sku: &str, title: &str, barcode: Option<&str>) -> String {
        let mut s = self.state.lock().unwrap();
        s.next_id += 1;
        let id = format!("product-{}", s.next_id);
        s.products.push(RemoteItem {
            external_id: id.clone(),
            title: title.into(),
            item_type: None,
            sku: Some(sku.into()),
            barcode: barcode.map(Into::into),
            thumbnail_url: None,
            media: Vec::new(),
        });
        id
    }
    /// L1: a shop product with the given external id (e.g. `gid://shopify/Product/<digits>`, the
    /// form whose labels-provider product id is known).
    pub fn add_product_with_id(
        &self,
        external_id: &str,
        sku: &str,
        title: &str,
        barcode: Option<&str>,
    ) -> String {
        let mut s = self.state.lock().unwrap();
        s.products.push(RemoteItem {
            external_id: external_id.into(),
            title: title.into(),
            item_type: None,
            sku: Some(sku.into()),
            barcode: barcode.map(Into::into),
            thumbnail_url: None,
            media: Vec::new(),
        });
        external_id.into()
    }
    /// L2: a shop product with the given external id and no SKU.
    pub fn add_product_without_sku(&self, external_id: &str, title: &str) -> String {
        let id = self.add_product_with_id(external_id, "", title, None);
        let mut s = self.state.lock().unwrap();
        if let Some(product) = s.products.iter_mut().find(|p| p.external_id == id) {
            product.sku = None;
        }
        id
    }
    /// WC8: sets the product's search texts as the shop holds them (`None` = unset).
    pub fn set_seo(&self, id: &str, title: Option<&str>, description: Option<&str>) {
        self.state.lock().unwrap().seo.insert(
            id.into(),
            Seo {
                title: title.map(Into::into),
                description: description.map(Into::into),
            },
        );
    }
    /// WC8: the product's search texts as the shop holds them now.
    pub fn seo_of(&self, id: &str) -> Seo {
        shop_seo(&self.state.lock().unwrap(), id)
    }
    /// H1: the size the shop reports for a gallery media or a condition file.
    pub fn set_media_bytes(&self, id: &str, bytes: i64) {
        self.state
            .lock()
            .unwrap()
            .media_bytes
            .insert(id.into(), bytes);
    }
    /// H1: the call budget `budget()` answers.
    pub fn set_budget(&self, budget: Option<CallBudget>) {
        self.state.lock().unwrap().budget = budget;
    }
    pub fn fail_after_effect(&self, op: &str) {
        self.state.lock().unwrap().fail_after = Some(op.into());
    }
    pub fn fail_before_effect(&self, op: &str) {
        self.state.lock().unwrap().fail_before = Some(op.into());
    }
    fn read(&self, op: &str) -> Result<()> {
        self.call(op);
        let mut s = self.state.lock().unwrap();
        s.reads.push(op.into());
        let interrupted = s.fail_after.as_deref() == Some(op);
        if interrupted {
            s.fail_after = None;
        }
        let unreachable = s.unreachable;
        // CR17: a `fail_before_effect` on a read fails that read once (nothing is read).
        let refused = s.fail_before.as_deref() == Some(op);
        if refused {
            s.fail_before = None;
        }
        let late = s.times_out.as_deref() == Some(op);
        if late {
            s.times_out = None;
        }
        drop(s);
        if interrupted {
            panic!("simulated process kill after {op}")
        }
        if refused {
            return Err(Error::Provider(format!("{op} unavailable")));
        }
        if late {
            return Err(Error::Timeout);
        }
        if unreachable {
            Err(Error::Provider("shop unavailable".into()))
        } else {
            Ok(())
        }
    }
    /// SHA-256 (hex) of the bytes last uploaded as `filename`.
    pub fn uploaded_sha(&self, filename: &str) -> Option<String> {
        self.state
            .lock()
            .unwrap()
            .uploaded_sha
            .get(filename)
            .cloned()
    }
    /// The staged-upload filenames, in request order.
    pub fn staged_filenames(&self) -> Vec<String> {
        self.state.lock().unwrap().staged_filenames.clone()
    }
    /// A `fail_before_effect` on a creating call fails before anything is created.
    fn before(&self, op: &str) -> Result<()> {
        self.call(op);
        let mut s = self.state.lock().unwrap();
        if s.fail_before.as_deref() == Some(op) {
            s.fail_before = None;
            return Err(Error::Provider(format!("{op} unavailable")));
        }
        Ok(())
    }
    fn effect(&self, run: &ConfirmedRun, op: &str) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        if s.fail_before.as_deref() == Some(op) {
            s.fail_before = None;
            return Err(Error::Provider(format!("{op} unavailable")));
        }
        s.mutations.push(Mutation {
            op: op.into(),
            run_id: run.run_id(),
            at: self.clock.now_ms(),
        });
        if s.fail_after.as_deref() == Some(op) {
            s.fail_after = None;
            drop(s);
            panic!("simulated process kill after {op}")
        }
        Ok(())
    }
}
impl CommerceAdapter for FakeCommerce {
    fn public_listing(&self, _external_id: &str) -> Result<PublicListing> {
        psm_infra::sqlite::timing::slow_step("shop");
        Ok(self.state.lock().unwrap().public_listing.clone())
    }
    fn render_description(&self, paragraphs: &str) -> String {
        psm_integrations::commerce::shopify::adapter::description_html(paragraphs)
    }
    fn check_token(&self) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("check_token")?;
        if self.state.lock().unwrap().token_app_not_installed {
            Err(Error::AppNotInstalled)
        } else {
            Ok(())
        }
    }
    fn condition_photos_key(&self) -> &str {
        &self.condition_key
    }
    fn dimension_illustrations_key(&self) -> String {
        self.drawings_key.lock().unwrap().clone()
    }
    fn capabilities(&self) -> Vec<&'static str> {
        ALL_CAPABILITIES.to_vec()
    }
    fn item_search(&self, sku: &str) -> Result<Vec<RemoteItem>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("item_search")?;
        Ok(self
            .state
            .lock()
            .unwrap()
            .products
            .iter()
            .filter(|p| p.sku.as_deref() == Some(sku))
            .cloned()
            .collect())
    }
    fn item_find(&self, query: &str) -> Result<Vec<RemoteItem>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("item_find")?;
        let q = query.to_lowercase();
        Ok(self
            .state
            .lock()
            .unwrap()
            .products
            .iter()
            .filter(|p| {
                p.sku
                    .as_ref()
                    .is_some_and(|s| s.to_lowercase().contains(&q))
                    || p.title.to_lowercase().contains(&q)
                    // SH5 (CR17), as the Shopify adapter: exact barcode hits too.
                    || p.barcode.as_deref() == Some(query)
            })
            .cloned()
            .collect())
    }
    fn item_get(&self, id: &str) -> Result<RemoteItem> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("item_get")?;
        self.state
            .lock()
            .unwrap()
            .products
            .iter()
            .find(|p| p.external_id == id)
            .cloned()
            .ok_or_else(|| Error::NotFound(id.into()))
    }
    fn item_types(&self) -> Result<Vec<String>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("item_types")?;
        let mut types: Vec<_> = self
            .state
            .lock()
            .unwrap()
            .products
            .iter()
            .filter_map(|p| p.item_type.clone())
            .filter(|t| !t.is_empty())
            .collect();
        types.sort();
        types.dedup();
        Ok(types)
    }
    /// One read op `product_values` (P67): the product's title, type, tags, description (stored
    /// as HTML, returned as paragraphs) and metafield values.
    fn product_values(&self, id: &str) -> Result<RemoteValues> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("product_values")?;
        let s = self.state.lock().unwrap();
        let product = s
            .products
            .iter()
            .find(|p| p.external_id == id)
            .ok_or_else(|| Error::NotFound(id.into()))?;
        let mut attributes = s.values.get(id).cloned().unwrap_or_default();
        attributes.retain(|(key, _)| key != &self.condition_key && !self.is_drawings_key(key));
        let seo = shop_seo(&s, id);
        Ok(RemoteValues {
            title: product.title.clone(),
            item_type: product.item_type.clone(),
            tags: s.tags.get(id).cloned().unwrap_or_default(),
            description: s
                .descriptions
                .get(id)
                .map(|html| {
                    psm_integrations::commerce::shopify::adapter::description_paragraphs(html)
                })
                .filter(|text| !text.is_empty()),
            seo_title: seo.title,
            seo_description: seo.description,
            attributes,
        })
    }
    fn product_fields(&self, id: &str) -> Result<(Vec<String>, Option<String>)> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("product_fields")?;
        let s = self.state.lock().unwrap();
        Ok((
            s.tags.get(id).cloned().unwrap_or_default(),
            s.descriptions.get(id).cloned(),
        ))
    }
    fn item_create(
        &self,
        run: &ConfirmedRun,
        sku: &str,
        barcode: Option<&str>,
        title: &str,
        item_type: &str,
    ) -> Result<String> {
        psm_infra::sqlite::timing::slow_step("shop");
        let id = self.add_product(sku, title, barcode);
        if !item_type.is_empty() {
            self.state
                .lock()
                .unwrap()
                .products
                .iter_mut()
                .find(|p| p.external_id == id)
                .unwrap()
                .item_type = Some(item_type.into());
        }
        self.effect(run, "item_create")?;
        Ok(id)
    }
    fn stock_locations(&self) -> Result<StockLocations> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("stock_locations")?;
        let mut s = self.state.lock().unwrap();
        s.location_reads += 1;
        if s.stock_access_denied {
            return Ok(StockLocations {
                locations: Vec::new(),
                missing_access: Some(
                    "Your Shopify app needs the read_locations and write_inventory permissions"
                        .into(),
                ),
            });
        }
        Ok(StockLocations {
            locations: s.locations.clone(),
            missing_access: None,
        })
    }
    fn item_create_stocked(
        &self,
        run: &ConfirmedRun,
        sku: &str,
        barcode: Option<&str>,
        title: &str,
        item_type: &str,
        stock: &StockChoice,
    ) -> Result<(String, StockOutcome)> {
        psm_infra::sqlite::timing::slow_step("shop");
        let denied = {
            let mut s = self.state.lock().unwrap();
            s.stock_requests
                .push(("item_create_stocked".into(), stock.clone()));
            s.stock_access_denied
        };
        let id = self.item_create(run, sku, barcode, title, item_type)?;
        if denied {
            return Ok((
                id,
                StockOutcome::Untracked {
                    reason:
                        "Your Shopify app needs the read_locations and write_inventory permissions"
                            .into(),
                },
            ));
        }
        self.state
            .lock()
            .unwrap()
            .stock
            .insert(id.clone(), stock.clone());
        Ok((id, StockOutcome::Tracked { verified: true }))
    }
    fn item_set_identity(
        &self,
        run: &ConfirmedRun,
        id: &str,
        sku: &str,
        barcode: Option<&str>,
    ) -> Result<RemoteIdentity> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        let p = s
            .products
            .iter_mut()
            .find(|p| p.external_id == id)
            .ok_or_else(|| Error::NotFound(id.into()))?;
        p.sku = Some(sku.into());
        if let Some(barcode) = barcode {
            p.barcode = Some(barcode.into())
        };
        let out = RemoteIdentity {
            sku: sku.into(),
            barcode: p.barcode.clone(),
        };
        let out = s.identity_override.clone().unwrap_or(out);
        drop(s);
        self.effect(run, "item_set_identity")?;
        Ok(out)
    }
    fn attributes_schema(&self) -> Result<Vec<(Definition, DefinitionLink)>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("attributes_schema")?;
        let s = self.state.lock().unwrap();
        if s.schema_error {
            return Err(Error::Provider("schema".into()));
        }
        Ok(s.definitions.clone())
    }
    fn attributes_read(&self, id: &str) -> Result<Vec<(String, Json)>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("attributes_read")?;
        let mut values = self
            .state
            .lock()
            .unwrap()
            .values
            .get(id)
            .cloned()
            .unwrap_or_default();
        values.retain(|(key, _)| key != &self.condition_key && !self.is_drawings_key(key));
        if let Some((key, value)) = &self.state.lock().unwrap().readback_override
            && let Some(row) = values.iter_mut().find(|(k, _)| k == key)
        {
            row.1 = value.clone();
        }
        Ok(values)
    }
    fn condition_photos_readback(&self, id: &str) -> Result<Option<Json>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("condition_photos_readback")?;
        let state = self.state.lock().unwrap();
        if let Some((key, value)) = &state.readback_override
            && key == &self.condition_key
        {
            return Ok(Some(value.clone()));
        }
        Ok(state
            .values
            .get(id)
            .and_then(|values| values.iter().find(|(key, _)| key == &self.condition_key))
            .map(|(_, value)| value.clone()))
    }
    /// ID4: one read op `file_list_readback`; `readback_override` for `key` answers instead.
    fn file_list_readback(&self, id: &str, key: &str) -> Result<Option<Json>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("file_list_readback")?;
        let state = self.state.lock().unwrap();
        if let Some((k, value)) = &state.readback_override
            && k == key
        {
            return Ok(Some(value.clone()));
        }
        Ok(state
            .values
            .get(id)
            .and_then(|values| values.iter().find(|(k, _)| k == key))
            .map(|(_, value)| value.clone()))
    }
    fn attributes_write(&self, run: &ConfirmedRun, id: &str, values: &[WriteValue]) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        s.attribute_writes.push(values.to_vec());
        let rows = s.values.entry(id.into()).or_default();
        for v in values {
            if let Some(row) = rows.iter_mut().find(|(key, _)| key == &v.key) {
                row.1 = v.value.clone()
            } else {
                rows.push((v.key.clone(), v.value.clone()))
            }
        }
        drop(s);
        self.effect(run, "attributes_write")
    }
    fn staged_uploads_create(
        &self,
        run: &ConfirmedRun,
        stem: &str,
        size: u64,
    ) -> Result<StagedTarget> {
        psm_infra::sqlite::timing::slow_step("shop");
        Ok(self
            .staged_uploads_create_many(run, &[(stem.to_owned(), size)])?
            .remove(0))
    }
    /// One `staged_uploads_create` mutation for all the files (P64).
    fn staged_uploads_create_many(
        &self,
        run: &ConfirmedRun,
        files: &[(String, u64)],
    ) -> Result<Vec<StagedTarget>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.staged_uploads_create_as(run, files, UploadFormat::Jpeg)
    }
    /// ID4: one `staged_uploads_create` mutation, each file `<stem>.<extension>`.
    fn staged_uploads_create_as(
        &self,
        run: &ConfirmedRun,
        files: &[(String, u64)],
        format: UploadFormat,
    ) -> Result<Vec<StagedTarget>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.before("staged_uploads_create")?;
        let mut s = self.state.lock().unwrap();
        let mut targets = Vec::new();
        for (stem, _) in files {
            let filename = format!("{stem}.{}", format.extension());
            s.next_id += 1;
            let resource_url = format!("staged-{}", s.next_id);
            s.staged.insert(resource_url.clone(), filename.clone());
            s.staged_filenames.push(filename.clone());
            s.staged_mime_types.push(format.mime_type().to_owned());
            targets.push(StagedTarget {
                filename,
                url: resource_url.clone(),
                resource_url,
                parameters: Vec::new(),
            });
        }
        drop(s);
        self.effect(run, "staged_uploads_create")?;
        Ok(targets)
    }
    fn upload(&self, run: &ConfirmedRun, target: &StagedTarget, bytes: &[u8]) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.call("upload");
        let now = self.uploads_in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_uploads_in_flight.fetch_max(now, Ordering::SeqCst);
        let delay = self.upload_delay_ms.load(Ordering::SeqCst);
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        self.uploads_in_flight.fetch_sub(1, Ordering::SeqCst);
        self.effect(run, "upload")?;
        let hash: String = sha2::Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        self.state
            .lock()
            .unwrap()
            .uploaded_sha
            .insert(target.filename.clone(), hash);
        Ok(())
    }
    fn product_create_media(
        &self,
        run: &ConfirmedRun,
        id: &str,
        resource_url: &str,
        alt: &str,
    ) -> Result<String> {
        psm_infra::sqlite::timing::slow_step("shop");
        Ok(self
            .product_create_media_many(run, id, &[resource_url.to_owned()], alt)?
            .remove(0))
    }
    /// One `product_create_media` mutation for all the media (P64).
    fn product_create_media_many(
        &self,
        run: &ConfirmedRun,
        id: &str,
        resource_urls: &[String],
        _alt: &str,
    ) -> Result<Vec<String>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.before("product_create_media")?;
        let mut s = self.state.lock().unwrap();
        let mut ids = Vec::new();
        for resource_url in resource_urls {
            let filename = s
                .staged
                .get(resource_url)
                .cloned()
                .ok_or_else(|| Error::NotFound(resource_url.into()))?;
            s.next_id += 1;
            let media_id = format!("media-{}", s.next_id);
            let p = s
                .products
                .iter_mut()
                .find(|p| p.external_id == id)
                .ok_or_else(|| Error::NotFound(id.into()))?;
            p.media.push(RemoteMedia {
                id: media_id.clone(),
                filename: Some(filename),
                status: RemoteMediaStatus::Ready,
                position: p.media.len() as i64 + 1,
            });
            ids.push(media_id);
        }
        drop(s);
        self.effect(run, "product_create_media")?;
        Ok(ids)
    }
    fn poll_media_ready(&self, _id: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("poll_media_ready")?;
        let (lock, ready) = &self.media_poll;
        let mut gate = lock.lock().unwrap();
        if gate.held {
            gate.entered = true;
            ready.notify_all();
            while gate.held {
                gate = ready.wait(gate).unwrap();
            }
        }
        Ok(())
    }
    fn product_reorder_media(
        &self,
        run: &ConfirmedRun,
        id: &str,
        media_ids: &[String],
    ) -> Result<String> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        let wrong = s.wrong_order;
        let p = s
            .products
            .iter_mut()
            .find(|p| p.external_id == id)
            .ok_or_else(|| Error::NotFound(id.into()))?;
        if !wrong {
            let mut sorted = Vec::new();
            for media_id in media_ids {
                if let Some(m) = p.media.iter().find(|m| &m.id == media_id) {
                    sorted.push(m.clone())
                }
            }
            for (i, m) in sorted.iter_mut().enumerate() {
                m.position = i as i64 + 1
            }
            p.media = sorted;
        } else {
            p.media.reverse();
        }
        drop(s);
        self.effect(run, "product_reorder_media")?;
        Ok("job-1".into())
    }
    fn poll_job(&self, _job_id: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("poll_job")
    }
    fn list_media(&self, id: &str) -> Result<Vec<RemoteMedia>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("list_media")?;
        Ok(self.item_get(id)?.media)
    }
    fn media_readback(&self, id: &str) -> Result<MediaReadback> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("media_readback")?;
        let media = self.item_get(id)?.media;
        let state = self.state.lock().unwrap();
        // H1: a gallery media the shop is still processing exposes no URL yet.
        let gallery = media
            .into_iter()
            .map(|m| MediaImage {
                url: (m.status != RemoteMediaStatus::Processing).then(|| fake_image_url(&m.id)),
                bytes: state.media_bytes.get(&m.id).copied(),
                id: m.id,
            })
            .collect();
        let ids: Vec<String> = state
            .values
            .get(id)
            .and_then(|values| values.iter().find(|(key, _)| key == &self.condition_key))
            .and_then(|(_, value)| value.as_array().cloned())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        let condition = ids
            .into_iter()
            .map(|id| MediaImage {
                url: state
                    .files
                    .iter()
                    .any(|f| f.id == id)
                    .then(|| fake_image_url(&id)),
                bytes: state.media_bytes.get(&id).copied(),
                id,
            })
            .collect();
        Ok(MediaReadback { gallery, condition })
    }
    fn budget(&self) -> Option<CallBudget> {
        self.state.lock().unwrap().budget
    }
    fn fetch_image(&self, url: &str, max_edge: u32) -> Result<Vec<u8>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("fetch_image")?;
        let now = self.fetches_in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_fetches_in_flight.fetch_max(now, Ordering::SeqCst);
        let delay = self.fetch_delay_ms.load(Ordering::SeqCst);
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        self.fetches_in_flight.fetch_sub(1, Ordering::SeqCst);
        let mut s = self.state.lock().unwrap();
        s.image_fetches.push((url.to_owned(), max_edge));
        match s.image_faults.get_mut(url).and_then(VecDeque::pop_front) {
            Some(ImageFault::Gone) => Err(Error::ImageGone),
            Some(ImageFault::Fail) => Err(Error::Provider("image download failed".into())),
            None => Ok(fake_image_bytes(url)),
        }
    }
    /// H3: one read op `fetch_original`; consumes the URL's `image_faults` and honours the fetch
    /// delay as `fetch_image` does; serves the media's `set_image` bytes, else `fake_image_bytes`.
    fn fetch_original(&self, url: &str) -> Result<Vec<u8>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("fetch_original")?;
        self.state
            .lock()
            .unwrap()
            .original_fetches
            .push(url.to_owned());
        let now = self.fetches_in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_fetches_in_flight.fetch_max(now, Ordering::SeqCst);
        let delay = self.fetch_delay_ms.load(Ordering::SeqCst);
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        self.fetches_in_flight.fetch_sub(1, Ordering::SeqCst);
        let mut s = self.state.lock().unwrap();
        match s.image_faults.get_mut(url).and_then(VecDeque::pop_front) {
            Some(ImageFault::Gone) => Err(Error::ImageGone),
            Some(ImageFault::Fail) => Err(Error::Provider("image download failed".into())),
            None => Ok(fake_media_of_url(url)
                .and_then(|id| s.images.get(&id).cloned())
                .unwrap_or_else(|| fake_image_bytes(url))),
        }
    }
    /// H2: one read op `media_urls`; a fresh address for each id the shop holds (gallery media
    /// or file), `None` for one it does not.
    fn media_urls(&self, media_ids: &[String]) -> Result<Vec<Option<MediaImage>>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("media_urls")?;
        let mut s = self.state.lock().unwrap();
        s.url_reads.push(media_ids.to_vec());
        let mut answers = Vec::new();
        for id in media_ids {
            let held = s.files.iter().any(|f| &f.id == id)
                || s.products
                    .iter()
                    .any(|p| p.media.iter().any(|m| &m.id == id));
            if !held {
                answers.push(None);
                continue;
            }
            let n = {
                let n = s.url_versions.entry(id.clone()).or_insert(0);
                *n += 1;
                *n
            };
            answers.push(Some(MediaImage {
                id: id.clone(),
                url: Some(fake_refreshed_url(id, n)),
                bytes: s.media_bytes.get(id).copied(),
            }));
        }
        Ok(answers)
    }
    fn list_files_by_name(&self, stem: &str) -> Result<Vec<RemoteMedia>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("list_files_by_name")?;
        Ok(self
            .state
            .lock()
            .unwrap()
            .files
            .iter()
            .filter(|f| f.filename.as_deref().is_some_and(|n| n.starts_with(stem)))
            .cloned()
            .collect())
    }
    fn product_delete_media(&self, run: &ConfirmedRun, id: &str, ids: &[String]) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        if s.delete_not_found {
            s.not_found_delivered = true;
            s.delete_not_found = false;
        }
        let p = s
            .products
            .iter_mut()
            .find(|p| p.external_id == id)
            .ok_or_else(|| Error::NotFound(id.into()))?;
        p.media.retain(|m| !ids.contains(&m.id));
        drop(s);
        self.effect(run, "product_delete_media")
    }
    fn file_create(
        &self,
        run: &ConfirmedRun,
        resource_url: &str,
        filename: &str,
    ) -> Result<String> {
        psm_infra::sqlite::timing::slow_step("shop");
        Ok(self
            .file_create_many(run, &[(resource_url.to_owned(), filename.to_owned())])?
            .remove(0))
    }
    /// One `file_create` mutation for all the files (P64).
    fn file_create_many(
        &self,
        run: &ConfirmedRun,
        files: &[(String, String)],
    ) -> Result<Vec<String>> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.before("file_create")?;
        let mut s = self.state.lock().unwrap();
        let mut ids = Vec::new();
        for (resource_url, _) in files {
            let name = s
                .staged
                .get(resource_url)
                .cloned()
                .ok_or_else(|| Error::NotFound(resource_url.into()))?;
            s.next_id += 1;
            let id = format!("file-{}", s.next_id);
            let position = s.files.len() as i64 + 1;
            s.files.push(RemoteMedia {
                id: id.clone(),
                filename: Some(name),
                status: RemoteMediaStatus::Ready,
                position,
            });
            ids.push(id);
        }
        drop(s);
        self.effect(run, "file_create")?;
        Ok(ids)
    }
    fn poll_file(&self, _file_id: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("poll_file")
    }
    fn update_title(&self, run: &ConfirmedRun, id: &str, title: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        if let Some(p) = s.products.iter_mut().find(|p| p.external_id == id) {
            p.title = title.into()
        }
        drop(s);
        self.effect(run, "update_title")
    }
    fn update_item_type(&self, run: &ConfirmedRun, id: &str, item_type: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        if let Some(p) = s.products.iter_mut().find(|p| p.external_id == id) {
            p.item_type = Some(item_type.into());
        }
        drop(s);
        self.effect(run, "update_item_type")
    }
    fn update_description(&self, run: &ConfirmedRun, id: &str, paragraphs: &str) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.state.lock().unwrap().descriptions.insert(
            id.into(),
            psm_integrations::commerce::shopify::adapter::description_html(paragraphs),
        );
        self.effect(run, "update_description")
    }
    /// WC8: one read op `product_seo`.
    fn product_seo(&self, id: &str) -> Result<Seo> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.read("product_seo")?;
        Ok(shop_seo(&self.state.lock().unwrap(), id))
    }
    /// WC8.4: stores the search texts (a title cut when `seo_title_cut` is set), then the effect
    /// (so `fail_after_effect("update_seo")` leaves the write applied).
    fn update_seo(&self, run: &ConfirmedRun, id: &str, seo: &Seo) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        let mut s = self.state.lock().unwrap();
        s.seo_writes.push(seo.clone());
        let cut = s.seo_title_cut;
        let stored = Seo {
            title: seo
                .title
                .as_ref()
                .map(|t| cut.map_or(t.clone(), |n| t.chars().take(n).collect())),
            description: seo.description.clone(),
        };
        s.seo.insert(id.into(), stored);
        drop(s);
        self.effect(run, "update_seo")
    }
    fn update_tags(&self, run: &ConfirmedRun, id: &str, tags: &[String]) -> Result<()> {
        psm_infra::sqlite::timing::slow_step("shop");
        self.state
            .lock()
            .unwrap()
            .tags
            .insert(id.into(), tags.to_vec());
        self.effect(run, "update_tags")
    }
}
