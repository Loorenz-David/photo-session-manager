//! `ShopifyAdapter`: `CommerceAdapter` over the Admin GraphQL API (ch09, 07A MC-10…MC-14,
//! 09A MC-23/MC-24). Every Shopify-owned shape used here is grounded in
//! `docs/intention/evidence/shopify_admin.md` (SV-0…SV-7) and replayed from `fixtures/`.
//!
//! Primitives plus mapping only: no step machine, reconciliation or write-set logic (P13, P14).
//! Every mutation logs the run id; no log line or error ever carries a token or the secret.

use super::{
    auth::ClientCredentialsAuth,
    errors, graphql,
    transport::{Download, HttpReply, HttpTransport},
    type_map,
    types::{DefinitionNode, DefinitionsPage, MediaNode, MetafieldsPage, ProductNode, VariantNode},
};
use psm_core::{
    Error, Result,
    domain::attribute::{AttributeGroup, CoreType, Definition},
    domain::publish::{
        ConfirmedRun, DefinitionLink, MediaImage, MediaReadback, RemoteIdentity, RemoteItem,
        RemoteMedia, RemoteMediaStatus, RemoteValues, Seo, StagedTarget, StockChoice,
        StockLocation, StockLocations, StockOutcome, UploadFormat, WriteValue,
    },
    domain::remote::CallBudget,
    mechanisms::{remote::URL_REFRESH_CHUNK, upload_name, values::canonical_decimal},
    ports::{
        clock::Clock,
        commerce::{ALL_CAPABILITIES, CommerceAdapter, PublicListing, ShopProduct},
    },
};
use serde_json::{Value as Json, json};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use unicode_normalization::UnicodeNormalization;

/// The integration name used in core tables (`attribute_definitions.integration`, links).
pub const INTEGRATION: &str = "shopify";
/// SV-5: `metafieldsSet` accepts at most 25 entries per call.
pub const METAFIELDS_SET_LIMIT: usize = 25;
/// P64 (delegated choice): staged-upload inputs per `stagedUploadsCreate` request.
pub const STAGED_UPLOADS_LIMIT: usize = 50;

/// Settings of the adapter (09A MC-23/MC-24). `Debug` never shows the client secret.
#[derive(Clone, PartialEq, Eq)]
pub struct ShopifyConfig {
    pub shop_domain: String,
    pub api_version: String,
    pub client_id: String,
    pub client_secret: String,
    pub condition_photos_key: String,
}

impl std::fmt::Debug for ShopifyConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShopifyConfig")
            .field("shop_domain", &self.shop_domain)
            .field("api_version", &self.api_version)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("condition_photos_key", &self.condition_photos_key)
            .finish()
    }
}

impl From<&psm_infra::settings_file::IntegrationSettings> for ShopifyConfig {
    fn from(s: &psm_infra::settings_file::IntegrationSettings) -> Self {
        Self {
            shop_domain: s.shop_domain.clone(),
            api_version: s.api_version.clone(),
            client_id: s.client_id.clone(),
            client_secret: s.client_secret.clone(),
            condition_photos_key: s.condition_photos_key.clone(),
        }
    }
}

/// P68 (owner 2026-11-11): the shop domain as saved. Whitespace and the scheme go, the text is
/// lowercased, anything after the host (`/admin…`, a trailing `/`) is dropped, and the admin
/// address `admin.shopify.com/store/<x>` becomes `<x>.myshopify.com`.
pub fn normalise_shop_domain(raw: &str) -> String {
    let mut text = raw
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    for scheme in ["https://", "http://"] {
        if let Some(rest) = text.strip_prefix(scheme) {
            text = rest.to_owned();
        }
    }
    if let Some(rest) = text.strip_prefix("admin.shopify.com/store/")
        && let Some(store) = rest.split('/').next().filter(|s| !s.is_empty())
    {
        return format!("{store}.myshopify.com");
    }
    text.split('/').next().unwrap_or_default().to_owned()
}

/// A host name the adapter can send requests to: dot-separated labels of letters, digits and `-`.
fn shop_domain_valid(domain: &str) -> bool {
    domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// P65 (changelog 45): shown in the item form and Settings when the shop's app cannot read
/// locations or write inventory.
pub const STOCK_ACCESS_MISSING: &str =
    "Your Shopify app needs the read_locations and write_inventory permissions";

/// Whether a Shopify error says the app lacks an access scope (GraphQL `ACCESS_DENIED`).
fn access_denied(error: &Error) -> bool {
    let text = error.to_string().to_ascii_lowercase();
    text.contains("access denied")
        || text.contains("access_denied")
        || text.contains("read_locations")
        || text.contains("write_inventory")
        || text.contains("read_inventory")
}

/// A `ProductSetInput` for a new draft product with one default variant.
fn product_set_input(
    sku: &str,
    barcode: Option<&str>,
    title: &str,
    item_type: &str,
    stock: Option<&StockChoice>,
) -> Json {
    let mut variant = json!({
        "optionValues": [{ "optionName": "Title", "name": "Default Title" }],
        "sku": sku,
    });
    if let Some(barcode) = barcode {
        variant["barcodes"] = json!([{ "value": barcode }]);
    }
    if let Some(stock) = stock {
        // P65: tracked, with the chosen quantity available at the chosen location, in the same
        // `productSet` (ProductVariantSetInput.inventoryItem / .inventoryQuantities).
        variant["inventoryItem"] = json!({ "tracked": true });
        variant["inventoryQuantities"] = json!([{
            "locationId": stock.location_id,
            "name": "available",
            "quantity": stock.quantity,
        }]);
    }
    let mut input = json!({
        "title": title,
        "status": "DRAFT",
        "productOptions": [{ "name": "Title", "values": [{ "name": "Default Title" }] }],
        "variants": [variant],
    });
    if !item_type.is_empty() {
        input["productType"] = json!(item_type);
    }
    input
}

/// Polling and retry pacing (L19). Tests use 0 ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollConfig {
    pub interval_ms: u64,
    pub attempts: u32,
    /// Bounded retries of throttled (HTTP 429 / `THROTTLED`) calls and of 5xx replies to queries.
    pub retries: u32,
    /// Wait before a retry when the reply carries no `Retry-After`, and the cap on it.
    pub retry_wait_ms: u64,
}

impl Default for PollConfig {
    fn default() -> Self {
        Self {
            interval_ms: 1_000,
            attempts: 120,
            retries: 3,
            retry_wait_ms: 2_000,
        }
    }
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// MC-13 description: each blank-line-separated paragraph becomes `<p>…</p>` with `& < > "`
/// escaped. A single newline inside a paragraph is kept as is.
pub fn description_html(paragraphs: &str) -> String {
    let text = paragraphs.replace("\r\n", "\n");
    let mut out = String::new();
    let mut current: Vec<&str> = Vec::new();
    let flush = |current: &mut Vec<&str>, out: &mut String| {
        if !current.is_empty() {
            out.push_str("<p>");
            out.push_str(&escape_html(&current.join("\n")));
            out.push_str("</p>");
            current.clear();
        }
    };
    for line in text.split('\n') {
        if line.trim().is_empty() {
            flush(&mut current, &mut out);
        } else {
            current.push(line);
        }
    }
    flush(&mut current, &mut out);
    out
}

/// WC8.2, WC8.6: a product's `seo` object as core reads it, the one mapping of the product read
/// and of `product_seo`. A null, blank or missing field (or a missing `seo` object) is `None`; a
/// value is kept as Shopify returned it.
pub fn seo_of(product: &Json) -> Seo {
    let field = |name: &str| {
        product["seo"][name]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned)
    };
    Seo {
        title: field("title"),
        description: field("description"),
    }
}

/// P67: the form's description (blank-line-separated paragraphs) from a product's
/// `descriptionHtml`, the inverse of [`description_html`] for the paragraphs it writes. Block tags
/// (`p`, `div`, `li`, headings, lists, quotes) end a paragraph, `<br>` is a line break, other tags
/// are dropped and entities decoded.
/// A9: a product field's value as research reads it, as text: metaobject references by display
/// name, lists joined, measurements as "value unit", money as "amount currency", rich text as its
/// words; `None` for files and empty values.
pub fn field_text(type_: &str, value: &str, names: &[String]) -> Option<String> {
    if type_.contains("file_reference") {
        return None;
    }
    if type_.contains("reference") {
        return (!names.is_empty()).then(|| names.join(", "));
    }
    fn words(value: &Json, out: &mut Vec<String>) {
        match value {
            Json::Object(map) => {
                if let Some(Json::String(text)) = map.get("value")
                    && map.get("type").and_then(Json::as_str) == Some("text")
                {
                    out.push(text.clone());
                }
                for child in map.values() {
                    words(child, out);
                }
            }
            Json::Array(items) => items.iter().for_each(|i| words(i, out)),
            _ => {}
        }
    }
    fn one(item: &Json) -> Option<String> {
        match item {
            Json::String(text) => Some(text.clone()),
            Json::Number(n) => Some(n.to_string()),
            Json::Bool(b) => Some(if *b { "yes" } else { "no" }.to_owned()),
            Json::Object(map) => {
                let text = |key: &str| map.get(key).and_then(one);
                if let (Some(v), Some(unit)) = (text("value"), text("unit")) {
                    Some(format!("{v} {}", unit.to_lowercase()))
                } else if let (Some(amount), Some(currency)) =
                    (text("amount"), text("currency_code"))
                {
                    Some(format!("{amount} {currency}"))
                } else if let (Some(v), Some(max)) = (text("value"), text("scale_max")) {
                    Some(format!("{v} of {max}"))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let text = match serde_json::from_str::<Json>(value) {
        Ok(json) if type_ == "rich_text_field" => {
            let mut out = Vec::new();
            words(&json, &mut out);
            out.join(" ")
        }
        Ok(Json::Array(items)) => items.iter().filter_map(one).collect::<Vec<_>>().join(", "),
        Ok(json @ Json::Object(_)) => one(&json).unwrap_or_else(|| value.to_owned()),
        Ok(Json::Bool(b)) => if b { "yes" } else { "no" }.to_owned(),
        _ => value.to_owned(),
    };
    let text = text.trim().to_owned();
    (!text.is_empty()).then_some(text)
}

pub fn description_paragraphs(html: &str) -> String {
    const BREAK: char = '\u{1}';
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            text.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let tag = rest[start + 1..start + end]
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match tag.as_str() {
            "br" => text.push('\n'),
            "p" | "div" | "li" | "ul" | "ol" | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5"
            | "h6" => text.push(BREAK),
            _ => {}
        }
        rest = &rest[start + end + 1..];
    }
    text.push_str(rest);
    let decoded = text
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&");
    decoded
        .split(BREAK)
        .flat_map(|block| block.split("\n\n"))
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn nfc(text: &str) -> String {
    text.nfc().collect()
}

fn media_status(status: Option<&str>) -> RemoteMediaStatus {
    match status {
        Some("READY") => RemoteMediaStatus::Ready,
        Some("FAILED") => RemoteMediaStatus::Failed,
        Some("UPLOADED") => RemoteMediaStatus::Uploaded,
        _ => RemoteMediaStatus::Processing,
    }
}

fn remote_media(nodes: &[MediaNode]) -> Vec<RemoteMedia> {
    nodes
        .iter()
        .enumerate()
        .map(|(i, m)| RemoteMedia {
            id: m.id.clone(),
            filename: m.filename(),
            status: media_status(m.status.as_deref()),
            position: i as i64 + 1,
        })
        .collect()
}

fn parse<T: serde::de::DeserializeOwned>(value: &Json, context: &str) -> Result<T> {
    serde_json::from_value(value.clone()).map_err(|e| errors::provider(context, e))
}

/// `"<namespace>.<key>"` → (namespace, key).
fn split_key(key: &str) -> Result<(&str, &str)> {
    key.split_once('.')
        .ok_or_else(|| Error::InvalidData(format!("not a namespace.key: {key}")))
}

pub struct ShopifyAdapter {
    config: ShopifyConfig,
    transport: Arc<dyn HttpTransport>,
    auth: ClientCredentialsAuth,
    poll: PollConfig,
    /// MC-H5.1: the newest `extensions.cost.throttleStatus` reading. Locked only to store or
    /// copy it, never across a request (uploads run in parallel, P64).
    throttle: Mutex<Option<ThrottleReading>>,
    /// ID4 (08D §10, PB.2): `integration.dimension_illustrations_key`; `""` = none.
    drawings_key: String,
}

/// One `throttleStatus` reading and when it was taken (monotonic; MC-H5.1).
#[derive(Debug, Clone, Copy)]
struct ThrottleReading {
    maximum: f64,
    available: f64,
    restore_per_s: f64,
    at: Instant,
}

impl ThrottleReading {
    /// `body.extensions.cost.throttleStatus` when its three numbers are all present.
    fn of(body: &Json) -> Option<Self> {
        let status = &body["extensions"]["cost"]["throttleStatus"];
        Some(Self {
            maximum: status["maximumAvailable"].as_f64()?,
            available: status["currentlyAvailable"].as_f64()?,
            restore_per_s: status["restoreRate"].as_f64()?,
            at: Instant::now(),
        })
    }
}

/// MC-H5.2: the points available `elapsed_s` seconds after a reading of `available` out of
/// `maximum` that refills at `restore_per_s`; never above the maximum.
pub fn projected(available: f64, maximum: f64, restore_per_s: f64, elapsed_s: f64) -> f64 {
    maximum.min(available + restore_per_s * elapsed_s)
}

/// Download answers (MC-H1.4): `200` → the bytes; `403`/`404` → the picture is gone; any other
/// status → a provider error that names the status only (never the URL).
fn download_bytes(download: Download) -> Result<Vec<u8>> {
    match download.status {
        200 => Ok(download.bytes),
        403 | 404 => Err(Error::ImageGone),
        status => Err(errors::provider("download", format!("HTTP {status}"))),
    }
}

/// One `nodes(ids:)` entry (MC-H1.4): `null` → `None`; else the id, the image URL (a
/// `MediaImage`'s `image.url`, a `GenericFile`'s `url`) and the original file's size.
fn media_url_of(node: &Json) -> Option<MediaImage> {
    if node.is_null() {
        return None;
    }
    Some(MediaImage {
        id: node["id"].as_str().unwrap_or_default().to_owned(),
        url: node["image"]["url"]
            .as_str()
            .or_else(|| node["url"].as_str())
            .map(str::to_owned),
        bytes: file_size_of(node),
    })
}

/// A file node's original size: `originalSource.fileSize` (`MediaImage`) or `originalFileSize`
/// (`GenericFile`).
fn file_size_of(node: &Json) -> Option<i64> {
    node["originalSource"]["fileSize"]
        .as_i64()
        .or_else(|| node["originalFileSize"].as_i64())
}

impl ShopifyAdapter {
    pub fn new(
        config: ShopifyConfig,
        transport: Arc<dyn HttpTransport>,
        clock: Arc<dyn Clock>,
        poll: PollConfig,
    ) -> Self {
        let auth = ClientCredentialsAuth::new(
            transport.clone(),
            clock,
            &config.shop_domain,
            &config.client_id,
            &config.client_secret,
        );
        Self {
            config,
            transport,
            auth,
            poll,
            throttle: Mutex::new(None),
            drawings_key: String::new(),
        }
    }

    /// ID4 (PB.2): the dimension drawings field this adapter maps (`""` = none).
    pub fn with_dimension_illustrations_key(mut self, key: &str) -> Self {
        self.drawings_key = key.trim().to_owned();
        self
    }

    /// Whether `key` is the configured dimension drawings field (never when none is set).
    fn is_drawings_key(&self, key: &str) -> bool {
        !self.drawings_key.is_empty() && key == self.drawings_key
    }

    pub fn config(&self) -> &ShopifyConfig {
        &self.config
    }

    /// MC-H5.1: keeps the reply's budget reading, if it carries one; else the stored one stays.
    fn note_budget(&self, body: &Json) {
        if let Some(reading) = ThrottleReading::of(body)
            && let Ok(mut throttle) = self.throttle.lock()
        {
            *throttle = Some(reading);
        }
    }

    /// One CDN download (H1): refuses a non-https URL before any request, logs the provider
    /// call (never the URL) and maps the answer by `download_bytes`.
    fn get(&self, op: &str, url: &str) -> Result<Vec<u8>> {
        let started = std::time::Instant::now();
        let result = self.transport.download(url).and_then(download_bytes);
        tracing::info!(
            provider = "shopify",
            op = %op,
            duration_ms = started.elapsed().as_millis(),
            ok = result.is_ok(),
            "provider call"
        );
        result
    }

    fn graphql_url(&self) -> String {
        format!(
            "https://{}/admin/api/{}/graphql.json",
            self.config.shop_domain, self.config.api_version
        )
    }

    fn sleep(ms: u64) {
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }

    /// One GraphQL document; returns `data`. Throttled replies are retried (bounded, honouring
    /// `Retry-After`); a 5xx is retried only for queries, never for mutations (MC-11: the outcome
    /// of a failed mutation is unknown and the caller reads before it writes again).
    fn call(&self, document: &str, variables: Json) -> Result<Json> {
        let is_mutation = document.trim_start().starts_with("mutation");
        let url = self.graphql_url();
        let started = std::time::Instant::now();
        let op = operation_name(document);
        let result = self.call_inner(&url, is_mutation, document, &variables);
        // ch12 §Logs: every provider call with its duration (never the token or the variables).
        tracing::info!(
            provider = "shopify",
            op = %op,
            duration_ms = started.elapsed().as_millis(),
            ok = result.is_ok(),
            "provider call"
        );
        result
    }

    fn call_inner(
        &self,
        url: &str,
        is_mutation: bool,
        document: &str,
        variables: &Json,
    ) -> Result<Json> {
        // P68: a domain that cannot be a host name is named to the photographer; no request
        // is built from it (it was `http: builder error`).
        if !shop_domain_valid(&self.config.shop_domain) {
            return Err(Error::ShopDomainInvalid {
                domain: self.config.shop_domain.clone(),
            });
        }
        let mut attempt = 0;
        loop {
            let reply: HttpReply = self.auth.with_token(&|token| {
                self.transport.post_graphql(url, token, document, variables)
            })?;
            // MC-H5.1: every answer's budget, before any retry or error return (a throttled
            // answer is the one that matters most).
            self.note_budget(&reply.body);
            let retryable = reply.status == 429
                || errors::is_throttled(&reply.body)
                || (!is_mutation && reply.status >= 500);
            if retryable && attempt < self.poll.retries {
                attempt += 1;
                let wait = reply
                    .retry_after_s
                    .map(|s| s.saturating_mul(1000))
                    .unwrap_or(self.poll.retry_wait_ms)
                    .min(self.poll.retry_wait_ms.max(10_000));
                Self::sleep(wait);
                continue;
            }
            if reply.status != 200 {
                return Err(errors::provider(
                    "request",
                    format!("HTTP {}", reply.status),
                ));
            }
            if let Some(message) = errors::graphql_errors(&reply.body) {
                return Err(errors::provider("graphql", message));
            }
            return Ok(reply.body.get("data").cloned().unwrap_or(Json::Null));
        }
    }

    fn mutate(
        &self,
        run: &ConfirmedRun,
        op: &str,
        document: &str,
        variables: Json,
    ) -> Result<Json> {
        tracing::info!(run_id = run.run_id(), op, "shopify mutation");
        self.call(document, variables)
    }

    fn product(&self, external_id: &str) -> Result<ProductNode> {
        let data = self.call(graphql::PRODUCT_READ, json!({ "id": external_id }))?;
        match data.get("product") {
            Some(Json::Null) | None => Err(Error::NotFound(format!("product {external_id}"))),
            Some(product) => parse(product, "product"),
        }
    }

    fn definitions(&self) -> Result<Vec<DefinitionNode>> {
        let mut out = Vec::new();
        let mut after = Json::Null;
        loop {
            let data = self.call(graphql::DEFINITIONS, json!({ "after": after }))?;
            let page: DefinitionsPage = parse(&data["metafieldDefinitions"], "definitions")?;
            out.extend(page.nodes);
            match (page.page_info.has_next_page, page.page_info.end_cursor) {
                (true, Some(cursor)) => after = Json::from(cursor),
                _ => return Ok(out),
            }
        }
    }

    fn core_definition(&self, node: &DefinitionNode) -> (Definition, DefinitionLink) {
        let key = format!("{}.{}", node.namespace, node.key);
        let platform_type = node.type_.name.as_str();
        let (mut core_type, mut writable) =
            type_map::to_core(platform_type, &node.validations, &node.access);
        if key == self.config.condition_photos_key && platform_type == "list.file_reference" {
            core_type = CoreType::MediaList;
            writable = type_map::access_permits_write(&node.access);
        }
        // ID4 (M30 amended): the drawings key's file list is the second `media_list` role.
        let drawings = self.is_drawings_key(&key) && platform_type == "list.file_reference";
        if drawings {
            core_type = CoreType::MediaList;
            writable = type_map::access_permits_write(&node.access);
        }
        let group = if drawings {
            AttributeGroup::Dimensions
        } else if (node.namespace == "custom" && node.key.starts_with("condition_"))
            || key == self.config.condition_photos_key
            || key == "custom.condition_report"
        {
            AttributeGroup::Condition
        } else {
            AttributeGroup::Details
        };
        let validations = if let Some(units) = type_map::units_for(platform_type) {
            if platform_type == "dimension" {
                json!({
                    "units": units,
                    "unit_names": type_map::unit_names(),
                    "unit_lengths_dmm": {
                        "MILLIMETERS": 10,
                        "CENTIMETERS": 100,
                        "METERS": 10000,
                        "INCHES": 254,
                        "FEET": 3048,
                        "YARDS": 9144
                    }
                })
            } else if platform_type == "weight" {
                // R8·U3: research converts measurements by these names (08B MC-A2).
                json!({ "units": units, "unit_names": type_map::unit_names() })
            } else {
                json!({ "units": units })
            }
        } else if core_type == CoreType::Rating {
            let bound = |name: &str| {
                type_map::validation(&node.validations, name)
                    .and_then(canonical_decimal)
                    .map(Json::from)
                    .unwrap_or(Json::Null)
            };
            json!({ "min": bound("scale_min"), "max": bound("scale_max") })
        } else if core_type == CoreType::DecimalList {
            // LC1 (c): the shop's per-entry `min` / `max`, each only when the shop has it.
            let mut bounds = serde_json::Map::new();
            for name in ["min", "max"] {
                if let Some(bound) =
                    type_map::validation(&node.validations, name).and_then(canonical_decimal)
                {
                    bounds.insert(name.to_owned(), Json::from(bound));
                }
            }
            Json::Object(bounds)
        } else {
            json!({})
        };
        let choices = match core_type {
            CoreType::Choice | CoreType::MultiChoice => type_map::choices(&node.validations),
            _ => Vec::new(),
        };
        let definition = Definition {
            integration: INTEGRATION.into(),
            key,
            label: node.name.clone(),
            core_type,
            choices,
            validations,
            group,
            description: node.description.clone().filter(|d| !d.is_empty()),
            writable,
        };
        let link = DefinitionLink {
            platform_type: platform_type.to_owned(),
            platform_meta: json!({
                "id": node.id,
                "namespace": node.namespace,
                "key": node.key,
                "validations": node.validations,
                "access": node.access,
            }),
        };
        (definition, link)
    }

    fn poll_until(
        &self,
        document: &str,
        id: &str,
        done: &dyn Fn(&Json) -> Result<bool>,
    ) -> Result<()> {
        for attempt in 0..self.poll.attempts {
            if attempt > 0 {
                Self::sleep(self.poll.interval_ms);
            }
            let data = self.call(document, json!({ "id": id }))?;
            if done(&data)? {
                return Ok(());
            }
        }
        Err(Error::Timeout)
    }

    fn update_product(&self, run: &ConfirmedRun, op: &str, product: Json) -> Result<()> {
        let data = self.mutate(
            run,
            op,
            graphql::PRODUCT_UPDATE,
            json!({ "product": product }),
        )?;
        match errors::user_errors(&data["productUpdate"]) {
            Some(message) => Err(errors::provider(op, message)),
            None => Ok(()),
        }
    }
}

/// A29: a product URL handle made from a text the way Shopify makes one: lowercase letters and
/// digits, Nordic letters spelled out (æ → ae, ø → o, å → a, ä → a, ö → o), accents dropped, and
/// one hyphen for every run of anything else.
pub fn handleize(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::new();
    let mut gap = false;
    for ch in text.to_lowercase().chars() {
        let spelled: String = match ch {
            'æ' => "ae".into(),
            'ø' => "o".into(),
            'ß' => "ss".into(),
            other => other
                .to_string()
                .nfd()
                .filter(char::is_ascii_alphanumeric)
                .collect(),
        };
        if spelled.is_empty() {
            gap = !out.is_empty();
            continue;
        }
        if gap {
            out.push('-');
            gap = false;
        }
        out.push_str(&spelled);
    }
    out
}

/// A29: the handle is still the one Shopify made from the SKU: the SKU's handle, or it with the
/// numeric suffix Shopify adds to keep handles unique (`ch1-201126-1`).
pub fn sku_handle(handle: &str, sku: &str) -> bool {
    let base = handleize(sku);
    if base.is_empty() || handle.is_empty() {
        return false;
    }
    handle == base
        || handle
            .strip_prefix(&base)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// A29: a `productUpdate` user error about the handle (the handle is taken).
fn handle_error(payload: &Json) -> bool {
    payload["userErrors"].as_array().is_some_and(|errors| {
        errors.iter().any(|e| {
            e["field"]
                .as_array()
                .is_some_and(|f| f.iter().any(|p| p.as_str() == Some("handle")))
                || e["message"]
                    .as_str()
                    .is_some_and(|m| m.to_lowercase().contains("handle"))
        })
    })
}

/// The GraphQL operation's name for the log (`mutation productCreate(…)` → `productCreate`),
/// or its kind when unnamed.
fn operation_name(document: &str) -> String {
    let mut words = document
        .trim_start()
        .split(|c: char| c.is_whitespace() || c == '(' || c == '{')
        .filter(|w| !w.is_empty());
    let kind = words.next().unwrap_or("query");
    match words.next() {
        Some(name)
            if document.trim_start()[kind.len()..]
                .trim_start()
                .starts_with(name) =>
        {
            name.to_owned()
        }
        _ => kind.to_owned(),
    }
}

/// P64: the files search for an upload stem (SV-2 form `filename:<stem>`); a stem with characters
/// outside the upload-name alphabet is quoted.
fn files_query(stem: &str) -> String {
    if stem
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        format!("filename:{stem}")
    } else {
        let escaped = stem.replace('\\', "\\\\").replace('"', "\\\"");
        format!("filename:\"{escaped}\"")
    }
}

/// The upload stem of a staged resource URL (`…/<stem>.jpg?…`).
fn resource_stem(resource_url: &str) -> Result<&str> {
    resource_url
        .split('?')
        .next()
        .and_then(|url| url.rsplit('/').next())
        .and_then(|name| name.strip_suffix(".jpg"))
        .ok_or_else(|| errors::provider("product_create_media", "resource filename is not a jpg"))
}

fn search_query(sku: &str) -> String {
    let escaped = sku.replace('\\', "\\\\").replace('"', "\\\"");
    format!("sku:\"{escaped}\"")
}

/// SH5 (CR17): the `productVariants` search for a barcode, escaped as `search_query`.
fn barcode_query(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("barcode:\"{escaped}\"")
}

/// One search result per product of the variants `keep` accepts (a variant with no SKU is
/// skipped); `barcode` is the variant's barcode `keep` matched, else its first.
fn variant_items(
    variants: Vec<VariantNode>,
    keep: impl Fn(&VariantNode) -> Option<Option<String>>,
) -> Vec<RemoteItem> {
    let mut items: Vec<RemoteItem> = Vec::new();
    for variant in variants {
        let Some(variant_sku) = variant.sku() else {
            continue;
        };
        let Some(matched_barcode) = keep(&variant) else {
            continue;
        };
        let Some(product) = variant.product.clone() else {
            continue;
        };
        if items.iter().any(|i| i.external_id == product.id) {
            continue;
        }
        items.push(RemoteItem {
            external_id: product.id,
            title: product.title,
            item_type: product.product_type,
            sku: Some(variant_sku),
            barcode: matched_barcode.or_else(|| variant.barcode()),
            thumbnail_url: product
                .featured_media
                .and_then(|m| m.preview)
                .and_then(|p| p.image)
                .and_then(|i| i.url),
            media: Vec::new(),
        });
    }
    items
}

impl CommerceAdapter for ShopifyAdapter {
    fn render_description(&self, paragraphs: &str) -> String {
        description_html(paragraphs)
    }
    /// R8·U3 (08B MC-A3): the shop's public hosts (primary domain and the myshopify host; no
    /// `webPresences`, which needs `read_markets`) and the linked product's storefront URL and
    /// path tail. An unlinked item (`""`) or a product the shop no longer has gives the hosts
    /// only.
    fn public_listing(&self, external_id: &str) -> Result<PublicListing> {
        let data = if external_id.is_empty() {
            self.call(graphql::SHOP_HOSTS, json!({}))?
        } else {
            self.call(graphql::PUBLIC_LISTING, json!({ "id": external_id }))?
        };
        let shop = &data["shop"];
        let mut hosts: Vec<String> = Vec::new();
        for host in [
            shop["primaryDomain"]["host"].as_str(),
            shop["myshopifyDomain"].as_str(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|h| !h.is_empty())
        {
            if !hosts.iter().any(|h| h == host) {
                hosts.push(host.to_owned());
            }
        }
        let product = &data["product"];
        Ok(PublicListing {
            hosts,
            item_url: product["onlineStoreUrl"].as_str().map(str::to_owned),
            item_path_tail: product["handle"]
                .as_str()
                .filter(|h| !h.is_empty())
                .map(|h| format!("products/{h}"))
                .unwrap_or_default(),
        })
    }

    fn shop_product(&self, handle: &str) -> Result<Option<ShopProduct>> {
        let data = self.call(graphql::SHOP_PRODUCT, json!({ "handle": handle }))?;
        let product = match data.get("productByIdentifier") {
            Some(Json::Null) | None => return Ok(None),
            Some(product) => product,
        };
        let text = |key: &str| {
            product[key]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
        };
        let mut fields = Vec::new();
        for m in product["metafields"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let (namespace, key) = (
                m["namespace"].as_str().unwrap_or_default(),
                m["key"].as_str().unwrap_or_default(),
            );
            let full = format!("{namespace}.{key}");
            if full == self.config.condition_photos_key || self.is_drawings_key(&full) {
                continue;
            }
            let mut names: Vec<String> = m["reference"]["displayName"]
                .as_str()
                .map(|n| vec![n.to_owned()])
                .unwrap_or_default();
            names.extend(
                m["references"]["nodes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| n["displayName"].as_str().map(str::to_owned)),
            );
            let Some(value) = field_text(
                m["type"].as_str().unwrap_or_default(),
                m["value"].as_str().unwrap_or_default(),
                &names,
            ) else {
                continue;
            };
            let label = m["definition"]["name"]
                .as_str()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(str::to_owned)
                .unwrap_or(full);
            fields.push((label, value));
        }
        Ok(Some(ShopProduct {
            url: text("onlineStoreUrl"),
            title: text("title").unwrap_or_default(),
            item_type: text("productType"),
            vendor: text("vendor"),
            description: product["descriptionHtml"]
                .as_str()
                .map(description_paragraphs)
                .filter(|d| !d.trim().is_empty()),
            fields,
            image_urls: product["media"]["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| n["image"]["url"].as_str().map(str::to_owned))
                .collect(),
        }))
    }

    fn check_token(&self) -> Result<()> {
        self.call("query { shop { name } }", serde_json::json!({}))?;
        Ok(())
    }
    fn condition_photos_key(&self) -> &str {
        &self.config.condition_photos_key
    }
    fn dimension_illustrations_key(&self) -> String {
        self.drawings_key.clone()
    }
    fn capabilities(&self) -> Vec<&'static str> {
        ALL_CAPABILITIES.to_vec()
    }

    fn item_search(&self, sku: &str) -> Result<Vec<RemoteItem>> {
        let wanted = nfc(sku);
        let data = self.call(
            graphql::VARIANT_SEARCH,
            json!({ "query": search_query(sku) }),
        )?;
        let variants: Vec<VariantNode> = parse(&data["productVariants"]["nodes"], "search")?;
        Ok(variant_items(variants, |variant| {
            variant.sku().filter(|sku| nfc(sku) == wanted).map(|_| None)
        }))
    }

    fn item_find(&self, query: &str) -> Result<Vec<RemoteItem>> {
        let mut found = self.item_search(query)?;
        // SH5 (CR17): exact barcode hits, best effort (an error only loses them).
        let wanted = nfc(query);
        let barcode_hits = self
            .call(
                graphql::VARIANT_SEARCH,
                json!({ "query": barcode_query(query) }),
            )
            .and_then(|data| {
                parse::<Vec<VariantNode>>(&data["productVariants"]["nodes"], "barcode search")
            });
        if let Ok(variants) = barcode_hits {
            for hit in variant_items(variants, |variant| {
                variant
                    .barcodes
                    .as_ref()
                    .and_then(|b| b.nodes.iter().find(|n| nfc(&n.value) == wanted))
                    .map(|n| Some(n.value.clone()))
            }) {
                if !found.iter().any(|item| item.external_id == hit.external_id) {
                    found.push(hit);
                }
            }
        }
        let safe = query.replace(['"', '\\', ':', '*'], " ");
        let terms = safe
            .split_whitespace()
            .map(|term| format!("{term}*"))
            .collect::<Vec<_>>()
            .join(" ");
        let Ok(data) = self.call(graphql::TITLE_SEARCH, json!({"query":terms})) else {
            return Ok(found);
        };
        let products: Vec<Json> = parse(&data["products"]["nodes"], "title search")?;
        for product in products {
            let id = product["id"].as_str().unwrap_or_default();
            if id.is_empty()
                || found.iter().any(|item| item.external_id == id)
                || !product["title"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&query.to_lowercase())
            {
                continue;
            }
            let variant = &product["variants"]["nodes"][0];
            let Some(sku) = variant["inventoryItem"]["sku"]
                .as_str()
                .or_else(|| variant["sku"].as_str())
            else {
                continue;
            };
            found.push(RemoteItem {
                external_id: id.into(),
                title: product["title"].as_str().unwrap_or_default().into(),
                item_type: product["productType"].as_str().map(str::to_owned),
                sku: Some(sku.into()),
                barcode: variant["barcodes"]["nodes"][0]["value"]
                    .as_str()
                    .map(Into::into),
                thumbnail_url: product["featuredMedia"]["preview"]["image"]["url"]
                    .as_str()
                    .map(Into::into),
                media: Vec::new(),
            });
        }
        Ok(found)
    }

    fn item_get(&self, external_id: &str) -> Result<RemoteItem> {
        let product = self.product(external_id)?;
        let variant = product.variants.nodes.first();
        Ok(RemoteItem {
            external_id: product.id.clone(),
            title: product.title.clone(),
            item_type: product.product_type.clone(),
            sku: variant.and_then(VariantNode::sku),
            barcode: variant.and_then(VariantNode::barcode),
            thumbnail_url: product
                .media
                .nodes
                .first()
                .and_then(|m| m.image.as_ref())
                .and_then(|i| i.url.clone()),
            media: remote_media(&product.media.nodes),
        })
    }

    fn product_values(&self, external_id: &str) -> Result<RemoteValues> {
        let data = self.call(graphql::PRODUCT_VALUES, json!({ "id": external_id }))?;
        let product = match data.get("product") {
            Some(Json::Null) | None => {
                return Err(Error::NotFound(format!("product {external_id}")));
            }
            Some(product) => product,
        };
        let mut page: MetafieldsPage = parse(&product["metafields"], "metafields")?;
        let mut attributes = Vec::new();
        loop {
            for m in &page.nodes {
                let key = format!("{}.{}", m.namespace, m.key);
                // The condition-photos value is local (07A MC-14), as in `attributes_read`; ID4:
                // so is the drawings list.
                if key == self.config.condition_photos_key || self.is_drawings_key(&key) {
                    continue;
                }
                let core_type = type_map::value_core_type(&m.type_);
                attributes.push((
                    key,
                    type_map::from_platform_string(core_type, &m.type_, &m.value),
                ));
            }
            match (
                page.page_info.has_next_page,
                page.page_info.end_cursor.clone(),
            ) {
                (true, Some(cursor)) => {
                    let next = self.call(
                        graphql::METAFIELDS_READ,
                        json!({ "id": external_id, "after": cursor }),
                    )?;
                    page = parse(&next["product"]["metafields"], "metafields")?;
                }
                _ => break,
            }
        }
        let seo = seo_of(product);
        Ok(RemoteValues {
            title: product["title"].as_str().unwrap_or_default().to_owned(),
            item_type: product["productType"].as_str().map(str::to_owned),
            tags: parse(&product["tags"], "tags").unwrap_or_default(),
            description: product["descriptionHtml"]
                .as_str()
                .map(description_paragraphs)
                .filter(|text| !text.is_empty()),
            seo_title: seo.title,
            seo_description: seo.description,
            attributes,
        })
    }

    fn product_fields(&self, external_id: &str) -> Result<(Vec<String>, Option<String>)> {
        let product = self.product(external_id)?;
        Ok((product.tags, product.description_html))
    }

    fn item_types(&self) -> Result<Vec<String>> {
        let mut after: Option<String> = None;
        let mut types = std::collections::BTreeSet::new();
        loop {
            let data = self.call(graphql::PRODUCT_TYPES, json!({"after": after}))?;
            let page = &data["productTypes"];
            let nodes: Vec<String> = parse(&page["nodes"], "product types")?;
            types.extend(nodes.into_iter().filter(|name| !name.trim().is_empty()));
            if page["pageInfo"]["hasNextPage"] != true {
                break;
            }
            after = page["pageInfo"]["endCursor"].as_str().map(str::to_owned);
            if after.is_none() {
                return Err(errors::provider("product types", "missing page cursor"));
            }
        }
        Ok(types.into_iter().collect())
    }

    fn item_create(
        &self,
        run: &ConfirmedRun,
        sku: &str,
        barcode: Option<&str>,
        title: &str,
        item_type: &str,
    ) -> Result<String> {
        let input = product_set_input(sku, barcode, title, item_type, None);
        let data = self.mutate(
            run,
            "item_create",
            graphql::PRODUCT_SET,
            json!({ "input": input }),
        )?;
        let payload = &data["productSet"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("item_create", message));
        }
        payload["product"]["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| errors::provider("item_create", "no product id in the reply"))
    }

    fn stock_locations(&self) -> Result<StockLocations> {
        let data = match self.call(graphql::LOCATIONS, json!({})) {
            Ok(data) => data,
            Err(error) if access_denied(&error) => {
                tracing::warn!(%error, "shop locations not readable");
                return Ok(StockLocations {
                    locations: Vec::new(),
                    missing_access: Some(STOCK_ACCESS_MISSING.into()),
                });
            }
            Err(error) => return Err(error),
        };
        let nodes = data["locations"]["nodes"]
            .as_array()
            .ok_or_else(|| errors::provider("locations", "no locations in the reply"))?;
        Ok(StockLocations {
            locations: nodes
                .iter()
                .filter(|node| node["isActive"].as_bool() != Some(false))
                .filter_map(|node| {
                    Some(StockLocation {
                        id: node["id"].as_str()?.to_owned(),
                        name: node["name"].as_str()?.to_owned(),
                    })
                })
                .collect(),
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
        let input = product_set_input(sku, barcode, title, item_type, Some(stock));
        let refused = match self.mutate(
            run,
            "item_create",
            graphql::PRODUCT_SET,
            json!({ "input": input }),
        ) {
            Ok(data) => {
                let payload = &data["productSet"];
                if let Some(id) = payload["product"]["id"].as_str() {
                    let id = id.to_owned();
                    if let Some(message) = errors::user_errors(payload) {
                        return Ok((id, StockOutcome::Untracked { reason: message }));
                    }
                    let verified = match self.call(
                        graphql::INVENTORY_READBACK,
                        json!({ "id": id, "locationId": stock.location_id }),
                    ) {
                        Ok(read) => {
                            let item = &read["product"]["variants"]["nodes"][0]["inventoryItem"];
                            let available = item["inventoryLevel"]["quantities"]
                                .as_array()
                                .and_then(|q| {
                                    q.iter()
                                        .find(|q| q["name"].as_str() == Some("available"))
                                        .and_then(|q| q["quantity"].as_i64())
                                });
                            item["tracked"].as_bool() == Some(true)
                                && available == Some(stock.quantity)
                        }
                        Err(error) => {
                            tracing::warn!(%error, "stock read-back failed");
                            false
                        }
                    };
                    if !verified {
                        tracing::warn!(product = id, "stock read-back does not match the create");
                    }
                    return Ok((id, StockOutcome::Tracked { verified }));
                }
                // Not created (user errors): the stock fields are dropped and it is sent again.
                errors::user_errors(payload).unwrap_or_else(|| "no product in the reply".into())
            }
            // A GraphQL error (an access scope missing): nothing was executed.
            Err(error)
                if access_denied(&error) || error.to_string().contains("shopify graphql:") =>
            {
                error.to_string()
            }
            Err(error) => return Err(error),
        };
        tracing::warn!(
            reason = refused,
            "product create with stock refused; creating it without stock tracking"
        );
        let id = self.item_create(run, sku, barcode, title, item_type)?;
        let reason = if access_denied(&Error::Provider(refused.clone())) {
            STOCK_ACCESS_MISSING.to_string()
        } else {
            refused
        };
        Ok((id, StockOutcome::Untracked { reason }))
    }

    fn item_set_identity(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        sku: &str,
        barcode: Option<&str>,
    ) -> Result<RemoteIdentity> {
        let product = self.product(external_id)?;
        let variant = product
            .variants
            .nodes
            .first()
            .ok_or_else(|| errors::provider("item_set_identity", "product has no variant"))?;
        let current_sku = variant.sku();
        let current_barcode = variant.barcode();
        let mut input = json!({ "id": variant.id });
        let mut changed = false;
        if current_sku.as_deref() != Some(sku) {
            input["inventoryItem"] = json!({ "sku": sku });
            changed = true;
        }
        if let Some(barcode) = barcode
            && current_barcode.as_deref() != Some(barcode)
        {
            input["barcodes"] = json!([{ "value": barcode }]);
            changed = true;
        }
        if !changed {
            return Ok(RemoteIdentity {
                sku: current_sku.unwrap_or_default(),
                barcode: current_barcode,
            });
        }
        let data = self.mutate(
            run,
            "item_set_identity",
            graphql::ITEM_SET_IDENTITY,
            json!({ "productId": external_id, "variants": [input] }),
        )?;
        let payload = &data["productVariantsBulkUpdate"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("item_set_identity", message));
        }
        let after: VariantNode = parse(&payload["productVariants"][0], "item_set_identity")?;
        Ok(RemoteIdentity {
            sku: after.sku().unwrap_or_default(),
            barcode: after.barcode(),
        })
    }

    fn attributes_schema(&self) -> Result<Vec<(Definition, DefinitionLink)>> {
        Ok(self
            .definitions()?
            .iter()
            .map(|node| self.core_definition(node))
            .collect())
    }

    fn attributes_read(&self, external_id: &str) -> Result<Vec<(String, Json)>> {
        let mut out = Vec::new();
        let mut after = Json::Null;
        loop {
            let data = self.call(
                graphql::METAFIELDS_READ,
                json!({ "id": external_id, "after": after }),
            )?;
            if data["product"].is_null() {
                return Err(Error::NotFound(format!("product {external_id}")));
            }
            let page: MetafieldsPage = parse(&data["product"]["metafields"], "metafields")?;
            for m in &page.nodes {
                let key = format!("{}.{}", m.namespace, m.key);
                // The condition-photos value is local (exclusions, 07A MC-14); the remote file list
                // is derived from it and is not read back as a core value. ID4: so is the
                // drawings list (derived from the session's illustrations).
                if key == self.config.condition_photos_key || self.is_drawings_key(&key) {
                    continue;
                }
                let core_type = type_map::value_core_type(&m.type_);
                out.push((
                    key,
                    type_map::from_platform_string(core_type, &m.type_, &m.value),
                ));
            }
            match (page.page_info.has_next_page, page.page_info.end_cursor) {
                (true, Some(cursor)) => after = Json::from(cursor),
                _ => return Ok(out),
            }
        }
    }

    fn condition_photos_readback(&self, external_id: &str) -> Result<Option<Json>> {
        self.file_list_readback(external_id, &self.config.condition_photos_key)
    }

    fn file_list_readback(&self, external_id: &str, key: &str) -> Result<Option<Json>> {
        let (namespace, key) = split_key(key)?;
        let data = self.call(
            graphql::CONDITION_METAFIELD_READ,
            json!({ "id": external_id, "namespace": namespace, "key": key }),
        )?;
        let Some(value) = data["product"]["metafield"]["value"].as_str() else {
            return Ok(None);
        };
        condition_metafield_value(value).map(Some)
    }

    fn attributes_write(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        values: &[WriteValue],
    ) -> Result<()> {
        let mut entries = Vec::with_capacity(values.len());
        for v in values {
            let (namespace, key) = split_key(&v.key)?;
            let core_type = type_map::value_core_type(&v.link.platform_type);
            entries.push((
                v.key.clone(),
                json!({
                    "ownerId": external_id,
                    "namespace": namespace,
                    "key": key,
                    "type": v.link.platform_type,
                    "value": type_map::to_platform_string(core_type, &v.value),
                }),
            ));
        }
        for batch in entries.chunks(METAFIELDS_SET_LIMIT) {
            let metafields: Vec<&Json> = batch.iter().map(|(_, e)| e).collect();
            let data = self.mutate(
                run,
                "attributes_write",
                graphql::METAFIELDS_SET,
                json!({ "metafields": metafields }),
            )?;
            let user_errors = data["metafieldsSet"]["userErrors"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if user_errors.is_empty() {
                continue;
            }
            // SV-5: a call is atomic; `field` is ["metafields", "<index>", …], `elementIndex` null.
            let mut keys: Vec<String> = Vec::new();
            for e in &user_errors {
                let index = e["elementIndex"].as_u64().map(|i| i as usize).or_else(|| {
                    e["field"]
                        .as_array()
                        .and_then(|f| f.get(1))
                        .and_then(Json::as_str)
                        .and_then(|i| i.parse().ok())
                });
                match index.and_then(|i| batch.get(i)) {
                    Some((key, _)) => keys.push(key.clone()),
                    None => keys.extend(batch.iter().map(|(k, _)| k.clone())),
                }
            }
            keys.dedup();
            let mut unique: Vec<String> = Vec::new();
            for k in keys {
                if !unique.contains(&k) {
                    unique.push(k);
                }
            }
            return Err(Error::AttributeVerification { keys: unique });
        }
        Ok(())
    }

    fn staged_uploads_create(
        &self,
        run: &ConfirmedRun,
        stem: &str,
        byte_size: u64,
    ) -> Result<StagedTarget> {
        // Core builds the stem (10D MC-29 §Upload filename); the adapter only adds `.jpg`.
        let filename = format!("{stem}.jpg");
        let data = self.mutate(
            run,
            "staged_uploads_create",
            graphql::STAGED_UPLOADS_CREATE,
            json!({ "input": [{
                "resource": "IMAGE",
                "filename": filename,
                "mimeType": "image/jpeg",
                "httpMethod": "PUT",
                "fileSize": byte_size.to_string(),
            }] }),
        )?;
        let payload = &data["stagedUploadsCreate"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("staged_uploads_create", message));
        }
        let target: super::types::StagedTargetNode =
            parse(&payload["stagedTargets"][0], "staged_uploads_create")?;
        Ok(StagedTarget {
            filename,
            url: target.url,
            resource_url: target.resource_url,
            parameters: target
                .parameters
                .into_iter()
                .map(|p| (p.name, p.value))
                .collect(),
        })
    }

    fn staged_uploads_create_many(
        &self,
        run: &ConfirmedRun,
        files: &[(String, u64)],
    ) -> Result<Vec<StagedTarget>> {
        self.staged_uploads_create_as(run, files, UploadFormat::Jpeg)
    }

    /// ID4 (PB.4, SV-8): `<stem>.<extension>` with the format's MIME type, `resource: IMAGE`;
    /// JPEG requests are byte-identical to before.
    fn staged_uploads_create_as(
        &self,
        run: &ConfirmedRun,
        files: &[(String, u64)],
        format: UploadFormat,
    ) -> Result<Vec<StagedTarget>> {
        let mut out = Vec::with_capacity(files.len());
        for chunk in files.chunks(STAGED_UPLOADS_LIMIT) {
            let filenames: Vec<String> = chunk
                .iter()
                .map(|(stem, _)| format!("{stem}.{}", format.extension()))
                .collect();
            let input: Vec<Json> = chunk
                .iter()
                .zip(&filenames)
                .map(|((_, size), filename)| {
                    json!({
                        "resource": "IMAGE",
                        "filename": filename,
                        "mimeType": format.mime_type(),
                        "httpMethod": "PUT",
                        "fileSize": size.to_string(),
                    })
                })
                .collect();
            let data = self.mutate(
                run,
                "staged_uploads_create",
                graphql::STAGED_UPLOADS_CREATE,
                json!({ "input": input }),
            )?;
            let payload = &data["stagedUploadsCreate"];
            if let Some(message) = errors::user_errors(payload) {
                return Err(errors::provider("staged_uploads_create", message));
            }
            let targets: Vec<super::types::StagedTargetNode> =
                parse(&payload["stagedTargets"], "staged_uploads_create")?;
            if targets.len() != chunk.len() {
                return Err(errors::provider(
                    "staged_uploads_create",
                    format!("{} targets for {} files", targets.len(), chunk.len()),
                ));
            }
            for (target, filename) in targets.into_iter().zip(filenames) {
                out.push(StagedTarget {
                    filename,
                    url: target.url,
                    resource_url: target.resource_url,
                    parameters: target
                        .parameters
                        .into_iter()
                        .map(|p| (p.name, p.value))
                        .collect(),
                });
            }
        }
        Ok(out)
    }

    fn upload(&self, run: &ConfirmedRun, target: &StagedTarget, bytes: &[u8]) -> Result<()> {
        tracing::info!(
            run_id = run.run_id(),
            op = "upload",
            "shopify staged upload"
        );
        let reply = self
            .transport
            .put_bytes(&target.url, &target.parameters, bytes)?;
        if reply.status >= 300 {
            return Err(errors::provider("upload", format!("HTTP {}", reply.status)));
        }
        Ok(())
    }

    fn product_create_media(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        resource_url: &str,
        alt: &str,
    ) -> Result<String> {
        let data = self.mutate(
            run,
            "product_create_media",
            graphql::PRODUCT_CREATE_MEDIA,
            json!({
                "product": { "id": external_id },
                "media": [{ "originalSource": resource_url, "alt": alt, "mediaContentType": "IMAGE" }],
            }),
        )?;
        let payload = &data["productUpdate"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("product_create_media", message));
        }
        let candidate = payload["product"]["newest"]["nodes"][0]["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| errors::provider("product_create_media", "no media id in the reply"))?;
        let stem = resource_stem(resource_url)?;
        for attempt in 0..self.poll.attempts {
            if attempt > 0 {
                Self::sleep(self.poll.interval_ms);
            }
            let data = self.call(graphql::MEDIA_POLL, json!({ "id": candidate }))?;
            let node = &data["node"];
            match node["status"].as_str() {
                Some("READY") => {
                    let media: MediaNode = parse(node, "product_create_media")?;
                    if media
                        .filename()
                        .as_deref()
                        .is_some_and(|name| upload_name::matches(stem, name))
                    {
                        return Ok(candidate);
                    }
                    return self
                        .list_media(external_id)?
                        .into_iter()
                        .find(|media| {
                            media
                                .filename
                                .as_deref()
                                .is_some_and(|name| upload_name::matches(stem, name))
                        })
                        .map(|media| media.id)
                        .ok_or_else(|| {
                            errors::provider(
                                "product_create_media",
                                format!("created media {stem}.jpg not found in the gallery"),
                            )
                        });
                }
                Some("FAILED") => {
                    let message = node["mediaErrors"]
                        .as_array()
                        .and_then(|errors| errors.first())
                        .and_then(|error| error["message"].as_str())
                        .unwrap_or("media processing failed");
                    return Err(Error::Provider(message.to_owned()));
                }
                _ => {}
            }
        }
        Err(Error::Timeout)
    }

    fn product_create_media_many(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        resource_urls: &[String],
        alt: &str,
    ) -> Result<Vec<String>> {
        if resource_urls.len() <= 1 {
            return resource_urls
                .iter()
                .map(|url| self.product_create_media(run, external_id, url, alt))
                .collect();
        }
        let stems = resource_urls
            .iter()
            .map(|url| resource_stem(url))
            .collect::<Result<Vec<_>>>()?;
        let media: Vec<Json> = resource_urls
            .iter()
            .map(|url| json!({ "originalSource": url, "alt": alt, "mediaContentType": "IMAGE" }))
            .collect();
        let data = self.mutate(
            run,
            "product_create_media",
            graphql::PRODUCT_CREATE_MEDIA_MANY,
            json!({
                "product": { "id": external_id },
                "media": media,
                "count": resource_urls.len(),
            }),
        )?;
        let payload = &data["productUpdate"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("product_create_media", message));
        }
        let mut open: Vec<String> = payload["product"]["newest"]["nodes"]
            .as_array()
            .map(|nodes| {
                nodes
                    .iter()
                    .filter_map(|n| n["id"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        // The created media show their file name once READY (SV-2): poll them together, then
        // map each name to its upload stem; a stem not among them is looked up in the gallery.
        let mut ids: Vec<Option<String>> = vec![None; stems.len()];
        let mut attempt = 0;
        while !open.is_empty() {
            if attempt >= self.poll.attempts {
                return Err(Error::Timeout);
            }
            if attempt > 0 {
                Self::sleep(self.poll.interval_ms);
            }
            attempt += 1;
            let mut still = Vec::new();
            for candidate in open {
                let data = self.call(graphql::MEDIA_POLL, json!({ "id": candidate }))?;
                let node = &data["node"];
                match node["status"].as_str() {
                    Some("READY") => {
                        let media: MediaNode = parse(node, "product_create_media")?;
                        let name = media.filename();
                        if let Some(i) = (0..stems.len()).find(|&i| {
                            ids[i].is_none()
                                && name
                                    .as_deref()
                                    .is_some_and(|name| upload_name::matches(stems[i], name))
                        }) {
                            ids[i] = Some(candidate);
                        }
                    }
                    Some("FAILED") => {
                        let message = node["mediaErrors"]
                            .as_array()
                            .and_then(|errors| errors.first())
                            .and_then(|error| error["message"].as_str())
                            .unwrap_or("media processing failed");
                        return Err(Error::Provider(message.to_owned()));
                    }
                    _ => still.push(candidate),
                }
            }
            open = still;
        }
        if ids.iter().any(Option::is_none) {
            let gallery = self.list_media(external_id)?;
            for (i, stem) in stems.iter().enumerate() {
                if ids[i].is_none() {
                    ids[i] = gallery
                        .iter()
                        .find(|m| {
                            m.filename
                                .as_deref()
                                .is_some_and(|name| upload_name::matches(stem, name))
                        })
                        .map(|m| m.id.clone());
                }
            }
        }
        ids.into_iter()
            .zip(&stems)
            .map(|(id, stem)| {
                id.ok_or_else(|| {
                    errors::provider(
                        "product_create_media",
                        format!("created media {stem}.jpg not found in the gallery"),
                    )
                })
            })
            .collect()
    }

    fn poll_media_ready(&self, media_id: &str) -> Result<()> {
        self.poll_until(graphql::MEDIA_POLL, media_id, &|data| {
            let node = &data["node"];
            match node["status"].as_str() {
                Some("READY") => Ok(true),
                Some("FAILED") => {
                    let message = node["mediaErrors"]
                        .as_array()
                        .and_then(|e| e.first())
                        .and_then(|e| e["message"].as_str())
                        .unwrap_or("media processing failed");
                    Err(Error::Provider(message.to_owned()))
                }
                _ => Ok(false),
            }
        })
    }

    fn product_reorder_media(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        media_ids: &[String],
    ) -> Result<String> {
        // SV-4: `newPosition` is 0-based.
        let moves: Vec<Json> = media_ids
            .iter()
            .enumerate()
            .map(|(i, id)| json!({ "id": id, "newPosition": i.to_string() }))
            .collect();
        let data = self.mutate(
            run,
            "product_reorder_media",
            graphql::PRODUCT_REORDER_MEDIA,
            json!({ "id": external_id, "moves": moves }),
        )?;
        let payload = &data["productReorderMedia"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("product_reorder_media", message));
        }
        Ok(payload["job"]["id"].as_str().unwrap_or_default().to_owned())
    }

    fn poll_job(&self, job_id: &str) -> Result<()> {
        if job_id.is_empty() {
            return Ok(());
        }
        self.poll_until(graphql::JOB_POLL, job_id, &|data| {
            Ok(data["job"]["done"].as_bool() == Some(true))
        })
    }

    fn list_media(&self, external_id: &str) -> Result<Vec<RemoteMedia>> {
        Ok(remote_media(&self.product(external_id)?.media.nodes))
    }

    fn media_readback(&self, external_id: &str) -> Result<MediaReadback> {
        let (namespace, key) = split_key(&self.config.condition_photos_key)?;
        let data = self.call(
            graphql::MEDIA_READBACK,
            json!({ "id": external_id, "namespace": namespace, "key": key }),
        )?;
        let product = match data.get("product") {
            Some(Json::Null) | None => {
                return Err(Error::NotFound(format!("product {external_id}")));
            }
            Some(product) => product,
        };
        media_readback_of(product)
    }

    fn fetch_image(&self, url: &str, max_edge: u32) -> Result<Vec<u8>> {
        if !url.starts_with("https://") {
            return Err(Error::InvalidData("image URL is not https".into()));
        }
        let separator = if url.contains('?') { '&' } else { '?' };
        self.get("fetch_image", &format!("{url}{separator}width={max_edge}"))
    }

    /// H1 (10H §7.1): the image at full size: the URL unchanged, no size parameter.
    fn fetch_original(&self, url: &str) -> Result<Vec<u8>> {
        if !url.starts_with("https://") {
            return Err(Error::InvalidData("image URL is not https".into()));
        }
        self.get("fetch_original", url)
    }

    /// H1 (MC-H1.4, MC-H5.5): one `MediaUrls` query per `URL_REFRESH_CHUNK` ids, in order; the
    /// answers joined in the order of `media_ids`. A reply with a different number of nodes than
    /// asked is refused (never a wrong pairing).
    fn media_urls(&self, media_ids: &[String]) -> Result<Vec<Option<MediaImage>>> {
        let mut out = Vec::with_capacity(media_ids.len());
        for chunk in media_ids.chunks(URL_REFRESH_CHUNK) {
            let data = self.call(graphql::MEDIA_URLS, json!({ "ids": chunk }))?;
            let nodes = data["nodes"].as_array().cloned().unwrap_or_default();
            if nodes.len() != chunk.len() {
                return Err(errors::provider(
                    "media urls",
                    format!("{} of {}", nodes.len(), chunk.len()),
                ));
            }
            out.extend(nodes.iter().map(media_url_of));
        }
        Ok(out)
    }

    /// MC-H5.2: `None` before the first reading, else the reading projected to now.
    fn budget(&self) -> Option<CallBudget> {
        let reading = (*self.throttle.lock().ok()?)?;
        Some(CallBudget {
            available: projected(
                reading.available,
                reading.maximum,
                reading.restore_per_s,
                reading.at.elapsed().as_secs_f64(),
            ),
            maximum: reading.maximum,
        })
    }

    fn list_files_by_name(&self, stem: &str) -> Result<Vec<RemoteMedia>> {
        // P64: one search request by name (SV-2 `filename:<stem>` also finds uniquified copies);
        // the match rules are unchanged: the CDN name starts with the stem, or the alt is the stem
        // with an upload format's ending (`.jpg`, `.webp`, `.png`; MC-DI13).
        let data = self.call(
            graphql::FILES_BY_NAME,
            json!({ "query": files_query(stem) }),
        )?;
        let mut found = Vec::new();
        if let Some(nodes) = data["files"]["nodes"].as_array() {
            for (position, node) in nodes.iter().enumerate() {
                let filename = node["image"]["url"]
                    .as_str()
                    .and_then(|url| url.split('?').next())
                    .and_then(|path| path.rsplit('/').next())
                    .map(str::to_owned);
                let alt = node["alt"].as_str();
                let alt_names_stem = UploadFormat::ALL
                    .iter()
                    .any(|format| alt == Some(format!("{stem}.{}", format.extension()).as_str()));
                if !filename
                    .as_deref()
                    .is_some_and(|name| name.starts_with(stem))
                    && !alt_names_stem
                {
                    continue;
                }
                let Some(id) = node["id"].as_str() else {
                    continue;
                };
                let status = if node["fileStatus"] == "READY" {
                    RemoteMediaStatus::Ready
                } else {
                    RemoteMediaStatus::Processing
                };
                found.push(RemoteMedia {
                    id: id.into(),
                    filename,
                    status,
                    position: position as i64 + 1,
                });
            }
        }
        Ok(found)
    }

    fn product_delete_media(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        media_ids: &[String],
    ) -> Result<()> {
        for id in media_ids {
            let data = self.mutate(
                run,
                "product_delete_media",
                graphql::PRODUCT_DELETE_MEDIA,
                json!({ "files": [{ "id": id, "referencesToRemove": [external_id] }] }),
            )?;
            let payload = &data["fileUpdate"];
            if errors::only_not_found(payload) {
                continue;
            }
            if let Some(message) = errors::user_errors(payload) {
                return Err(errors::provider("product_delete_media", message));
            }
        }
        Ok(())
    }

    fn file_create(
        &self,
        run: &ConfirmedRun,
        resource_url: &str,
        filename: &str,
    ) -> Result<String> {
        self.file_create_many(run, &[(resource_url.to_owned(), filename.to_owned())])?
            .pop()
            .ok_or_else(|| errors::provider("file_create", "no file id in the reply"))
    }

    fn file_create_many(
        &self,
        run: &ConfirmedRun,
        files: &[(String, String)],
    ) -> Result<Vec<String>> {
        let input: Vec<Json> = files
            .iter()
            .map(|(resource_url, filename)| {
                json!({
                    "originalSource": resource_url,
                    "filename": filename,
                    "alt": filename,
                    "contentType": "IMAGE",
                    "duplicateResolutionMode": "APPEND_UUID",
                })
            })
            .collect();
        let data = self.mutate(
            run,
            "file_create",
            graphql::FILE_CREATE,
            json!({ "files": input }),
        )?;
        let payload = &data["fileCreate"];
        if let Some(message) = errors::user_errors(payload) {
            return Err(errors::provider("file_create", message));
        }
        let ids: Vec<String> = payload["files"]
            .as_array()
            .map(|nodes| {
                nodes
                    .iter()
                    .filter_map(|n| n["id"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        if ids.len() != files.len() {
            return Err(errors::provider(
                "file_create",
                format!("{} file ids for {} files", ids.len(), files.len()),
            ));
        }
        Ok(ids)
    }

    fn poll_file(&self, file_id: &str) -> Result<()> {
        self.poll_until(graphql::FILE_POLL, file_id, &|data| {
            let node = &data["node"];
            match node["fileStatus"].as_str() {
                Some("READY") => Ok(true),
                Some("FAILED") => {
                    let message = node["fileErrors"]
                        .as_array()
                        .and_then(|e| e.first())
                        .and_then(|e| e["message"].as_str())
                        .unwrap_or("file processing failed");
                    Err(Error::Provider(message.to_owned()))
                }
                _ => Ok(false),
            }
        })
    }

    /// A29 (owner 2026-11-20): the title, and the URL handle with it while the handle is still
    /// the one Shopify made from the SKU ([`sku_handle`]): the new handle is the title's
    /// ([`handleize`]) with `redirectNewHandle` (a 301 from the old address). A handle Shopify
    /// reports as taken is tried once more with `-<sku>` appended. A customised handle is never
    /// changed.
    fn update_title(&self, run: &ConfirmedRun, external_id: &str, title: &str) -> Result<()> {
        let op = "update_title";
        let data = self.call(graphql::PRODUCT_HANDLE_READ, json!({ "id": external_id }))?;
        let product = &data["product"];
        let handle = product["handle"].as_str().unwrap_or_default();
        let sku = product["variants"]["nodes"][0]["sku"]
            .as_str()
            .unwrap_or_default();
        let new_handle = handleize(title);
        let moves = sku_handle(handle, sku) && !new_handle.is_empty() && new_handle != handle;
        let send = |handle: Option<&str>| -> Result<Json> {
            let mut product = json!({ "id": external_id, "title": title });
            if let Some(handle) = handle {
                product["handle"] = json!(handle);
                product["redirectNewHandle"] = json!(true);
            }
            let data = self.mutate(
                run,
                op,
                graphql::PRODUCT_UPDATE_TITLE,
                json!({ "product": product }),
            )?;
            Ok(data["productUpdate"].clone())
        };
        if !moves {
            return match errors::user_errors(&send(None)?) {
                Some(message) => Err(errors::provider(op, message)),
                None => Ok(()),
            };
        }
        let first = send(Some(&new_handle))?;
        let Some(message) = errors::user_errors(&first) else {
            return Ok(());
        };
        if !handle_error(&first) {
            return Err(errors::provider(op, message));
        }
        let unique = format!("{new_handle}-{}", handleize(sku));
        match errors::user_errors(&send(Some(&unique))?) {
            Some(message) => Err(errors::provider(op, message)),
            None => Ok(()),
        }
    }

    fn update_item_type(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        item_type: &str,
    ) -> Result<()> {
        self.update_product(
            run,
            "update_item_type",
            json!({ "id": external_id, "productType": item_type }),
        )
    }

    fn update_description(
        &self,
        run: &ConfirmedRun,
        external_id: &str,
        paragraphs: &str,
    ) -> Result<()> {
        self.update_product(
            run,
            "update_description",
            json!({ "id": external_id, "descriptionHtml": description_html(paragraphs) }),
        )
    }

    fn update_tags(&self, run: &ConfirmedRun, external_id: &str, tags: &[String]) -> Result<()> {
        self.update_product(
            run,
            "update_tags",
            json!({ "id": external_id, "tags": tags }),
        )
    }

    /// WC8.6: `product { seo { title description } }` through [`seo_of`] (null and blank → none).
    fn product_seo(&self, external_id: &str) -> Result<Seo> {
        let data = self.call(graphql::PRODUCT_SEO_READ, json!({ "id": external_id }))?;
        match data.get("product") {
            Some(Json::Null) | None => Err(Error::NotFound(format!("product {external_id}"))),
            Some(product) => Ok(seo_of(product)),
        }
    }

    /// WC8.4: one `productUpdate {id, seo: {title, description}}` with both fields (a `None`
    /// field is sent as null); `userErrors` are the provider error naming `update_seo`.
    fn update_seo(&self, run: &ConfirmedRun, external_id: &str, seo: &Seo) -> Result<()> {
        let op = "update_seo";
        let data = self.mutate(
            run,
            op,
            graphql::PRODUCT_UPDATE_SEO,
            json!({ "product": {
                "id": external_id,
                "seo": { "title": seo.title, "description": seo.description },
            } }),
        )?;
        match errors::user_errors(&data["productUpdate"]) {
            Some(message) => Err(errors::provider(op, message)),
            None => Ok(()),
        }
    }
}

/// The read-back of `MEDIA_READBACK`'s `product`: gallery media in order (image URL, else the
/// original source), and the condition field's file ids in the field's order with the URLs of
/// their references.
fn media_readback_of(product: &Json) -> Result<MediaReadback> {
    let nodes: Vec<MediaNode> = parse(&product["media"]["nodes"], "media")?;
    let gallery = nodes
        .iter()
        .map(|node| MediaImage {
            id: node.id.clone(),
            url: [node.image.as_ref(), node.original_source.as_ref()]
                .into_iter()
                .flatten()
                .find_map(|u| u.url.clone()),
            bytes: node.original_source.as_ref().and_then(|u| u.file_size),
        })
        .collect();
    let mut condition = Vec::new();
    let metafield = &product["metafield"];
    if let Some(value) = metafield["value"].as_str() {
        let ids: Vec<String> = match condition_metafield_value(value)? {
            Json::Array(ids) => ids
                .into_iter()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect(),
            _ => Vec::new(),
        };
        let references = metafield["references"]["nodes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for id in ids {
            let node = references
                .iter()
                .find(|node| node["id"].as_str() == Some(id.as_str()));
            let url = node.and_then(|node| {
                node["image"]["url"]
                    .as_str()
                    .or_else(|| node["url"].as_str())
                    .map(str::to_owned)
            });
            let bytes = node.and_then(file_size_of);
            condition.push(MediaImage { id, url, bytes });
        }
    }
    Ok(MediaReadback { gallery, condition })
}

fn condition_metafield_value(value: &str) -> Result<Json> {
    serde_json::from_str(value)
        .map_err(|error| Error::InvalidData(format!("condition metafield: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mc13_description_html() {
        assert_eq!(
            description_html("a & b\n\nc < d \"q\""),
            "<p>a &amp; b</p><p>c &lt; d &quot;q&quot;</p>"
        );
        assert_eq!(
            description_html("x > y\nline\n\n\n\nz"),
            "<p>x &gt; y\nline</p><p>z</p>"
        );
        assert_eq!(description_html(""), "");
    }

    #[test]
    fn h1_c2a_projected_refills_by_the_rate() {
        assert_eq!(projected(100.0, 1000.0, 50.0, 4.0), 300.0);
    }

    #[test]
    fn h1_c2b_projected_never_above_the_maximum() {
        assert_eq!(projected(100.0, 1000.0, 50.0, 30.0), 1000.0);
    }

    #[test]
    fn h1_c2c_projected_at_the_reading() {
        assert_eq!(projected(954.0, 1000.0, 50.0, 0.0), 954.0);
    }

    #[test]
    fn h1_c2d_projected_without_a_rate() {
        assert_eq!(projected(954.0, 1000.0, 0.0, 60.0), 954.0);
    }

    #[test]
    fn mc14_condition_file_ids_are_json_values() {
        let value = r#"["gid://shopify/MediaImage/1","gid://shopify/MediaImage/2"]"#;
        assert_eq!(
            condition_metafield_value(value).unwrap(),
            json!(["gid://shopify/MediaImage/1", "gid://shopify/MediaImage/2"])
        );
    }
}
