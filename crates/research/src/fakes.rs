//! Stand-in providers for tests (`master_plan_research.md` §7.5): replies scripted per stage and
//! unit, a log of every request received (each image by SHA-256 and long edge), a queue of
//! `CallFailure` faults, and a `before_call` hook run when a call arrives, before the reply.
//!
//! The hook runs with no lock held, so it may read the database, change settings, or stop the run
//! (a test "kill" unwinds out of the hook with `std::panic::resume_unwind`).

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

use serde_json::{Value as Json, json};

use crate::{
    domain::{CallFailure, FailureKind, Stage},
    images::ResearchImage,
    ports::{
        Exchange, ImageEditProvider, ImageEditReply, ImageEditRequest, ModelProvider, ModelReply,
        ModelRequest, PageReader, PageReply, SearchCandidate, SearchReply, VisualSearchProvider,
    },
};

/// One request a fake received.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    /// `model`, `search` or `reader`.
    pub port: &'static str,
    pub stage: Option<Stage>,
    pub unit_key: String,
    /// Each image as (SHA-256, long edge).
    pub images: Vec<(String, u32)>,
    pub listing_images: Vec<String>,
    pub drawings: Vec<String>,
    pub input: Json,
    pub language: String,
    pub model: String,
    pub instructions: String,
    pub url: Option<String>,
}

pub type Hook = Box<dyn FnMut(&FakeCall) + Send>;

struct Script<R> {
    replies: HashMap<String, R>,
    faults: VecDeque<(Option<String>, CallFailure)>,
    log: Vec<FakeCall>,
}

impl<R> Default for Script<R> {
    fn default() -> Self {
        Self {
            replies: HashMap::new(),
            faults: VecDeque::new(),
            log: Vec::new(),
        }
    }
}

/// The parts every fake shares.
struct Core<R> {
    script: Mutex<Script<R>>,
    hook: Arc<Mutex<Option<Hook>>>,
}

impl<R: Clone> Core<R> {
    fn new() -> Self {
        Self {
            script: Mutex::new(Script::default()),
            hook: Arc::new(Mutex::new(None)),
        }
    }

    /// Logs the call, runs the hook (no lock held), then hands back the first queued fault that
    /// applies to `key`, or the scripted reply.
    fn arrive(&self, call: FakeCall, key: &str) -> Result<Option<R>, CallFailure> {
        self.script.lock().unwrap().log.push(call.clone());
        let hook = self.hook.lock().unwrap().take();
        if let Some(mut hook) = hook {
            hook(&call);
            let mut slot = self.hook.lock().unwrap();
            if slot.is_none() {
                *slot = Some(hook);
            }
        }
        let mut script = self.script.lock().unwrap();
        if let Some(at) = script
            .faults
            .iter()
            .position(|(only, _)| only.as_deref().is_none_or(|k| k == key))
        {
            let (_, fault) = script.faults.remove(at).unwrap();
            return Err(fault);
        }
        Ok(script.replies.get(key).cloned())
    }

    fn set_hook(&self, hook: Hook) {
        *self.hook.lock().unwrap() = Some(hook);
    }

    fn clear_hook(&self) {
        *self.hook.lock().unwrap() = None;
    }

    fn requests(&self) -> Vec<FakeCall> {
        self.script.lock().unwrap().log.clone()
    }

    fn clear_log(&self) {
        self.script.lock().unwrap().log.clear();
    }

    fn fault(&self, key: Option<String>, fault: CallFailure) {
        self.script.lock().unwrap().faults.push_back((key, fault));
    }

    fn reply(&self, key: String, reply: R) {
        self.script.lock().unwrap().replies.insert(key, reply);
    }

    fn scripted(&self, key: &str) -> Option<R> {
        self.script.lock().unwrap().replies.get(key).cloned()
    }
}

/// A transient failure after the request was sent (a timeout; no usage reported).
pub fn transient(text: &str) -> CallFailure {
    CallFailure {
        sent: true,
        status: None,
        kind: FailureKind::Timeout,
        quota: false,
        text: text.to_owned(),
        usage: None,
    }
}

/// A connect failure: no request byte left (`offline`).
pub fn offline() -> CallFailure {
    CallFailure {
        sent: false,
        status: None,
        kind: FailureKind::Connect,
        quota: false,
        text: "could not connect".to_owned(),
        usage: None,
    }
}

/// An HTTP error status from the provider.
pub fn status(code: u16, text: &str) -> CallFailure {
    CallFailure {
        sent: true,
        status: Some(code),
        kind: FailureKind::Status,
        quota: false,
        text: text.to_owned(),
        usage: None,
    }
}

/// A model refusal with its text.
pub fn refusal(text: &str) -> CallFailure {
    CallFailure {
        sent: true,
        status: None,
        kind: FailureKind::Refusal,
        quota: false,
        text: text.to_owned(),
        usage: None,
    }
}

/// A scripted model answer.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelScript {
    pub output: Json,
    pub usage: Option<Vec<(String, i64)>>,
    /// The response body the adapter would record; defaults to the output.
    pub response: Option<Json>,
}

fn model_key(stage: Stage, unit_key: &str) -> String {
    format!("{}:{unit_key}", stage.as_str())
}

/// The model provider stand-in (`fake-model`). Unscripted units answer `{}` with the default
/// usage. The one Observe unit (R12·U1), when not scripted itself, takes a reply scripted for
/// one of its photos under the per-photo unit key used before R12 (`photo:<id>`), the first
/// photo sent first.
pub struct FakeModel {
    core: Core<ModelScript>,
    default_usage: Mutex<Option<Vec<(String, i64)>>>,
}

impl Default for FakeModel {
    fn default() -> Self {
        Self {
            core: Core::new(),
            default_usage: Mutex::new(None),
        }
    }
}

impl FakeModel {
    pub const ID: &'static str = "fake-model";

    pub fn reply(&self, stage: Stage, unit_key: &str, output: Json) {
        self.script(
            stage,
            unit_key,
            ModelScript {
                output,
                usage: None,
                response: None,
            },
        );
    }

    pub fn script(&self, stage: Stage, unit_key: &str, script: ModelScript) {
        self.core.reply(model_key(stage, unit_key), script);
    }

    /// The usage reported by every reply that does not set its own.
    pub fn set_default_usage(&self, usage: Option<Vec<(String, i64)>>) {
        *self.default_usage.lock().unwrap() = usage;
    }

    /// A fault for the next call of any unit.
    pub fn fault(&self, fault: CallFailure) {
        self.core.fault(None, fault);
    }

    /// A fault for the next call of one unit.
    pub fn fault_for(&self, stage: Stage, unit_key: &str, fault: CallFailure) {
        self.core.fault(Some(model_key(stage, unit_key)), fault);
    }

    pub fn before_call(&self, hook: impl FnMut(&FakeCall) + Send + 'static) {
        self.core.set_hook(Box::new(hook));
    }

    pub fn clear_before_call(&self) {
        self.core.clear_hook();
    }

    pub fn requests(&self) -> Vec<FakeCall> {
        self.core.requests()
    }

    pub fn clear_requests(&self) {
        self.core.clear_log();
    }
}

impl ModelProvider for FakeModel {
    fn id(&self) -> String {
        Self::ID.to_owned()
    }

    fn call(&self, request: &ModelRequest) -> Result<ModelReply, CallFailure> {
        let call = FakeCall {
            port: "model",
            stage: Some(request.stage),
            unit_key: request.unit_key.clone(),
            images: request
                .images
                .iter()
                .map(|i| (i.sha256().to_owned(), i.long_edge()))
                .collect(),
            listing_images: request.listing_images.clone(),
            drawings: request.drawings.clone(),
            input: request.input.clone(),
            language: request.language.clone(),
            model: request.model.clone(),
            instructions: request.instructions.clone(),
            url: None,
        };
        let key = model_key(request.stage, &request.unit_key);
        let script = self
            .core
            .arrive(call, &key)?
            .or_else(|| {
                (request.stage == Stage::Observe)
                    .then(|| {
                        request.images.iter().find_map(|image| {
                            self.core.scripted(&model_key(
                                Stage::Observe,
                                &format!("photo:{}", image.photo_id()),
                            ))
                        })
                    })
                    .flatten()
            })
            .unwrap_or(ModelScript {
                output: json!({}),
                usage: None,
                response: None,
            });
        let usage = script
            .usage
            .clone()
            .or_else(|| self.default_usage.lock().unwrap().clone());
        Ok(ModelReply {
            exchange: Exchange {
                request: json!({ "model": request.model, "input": request.input }),
                response: script.response.clone().unwrap_or(script.output.clone()),
            },
            output: script.output,
            usage,
        })
    }
}

/// The visual search stand-in (`fake-search`): one scripted result list for every image.
#[derive(Default)]
pub struct FakeVisualSearch {
    core: CoreHolder<Vec<SearchCandidate>>,
}

/// `Core` with a `Default` for the derive above.
struct CoreHolder<R>(Core<R>);

impl<R: Clone> Default for CoreHolder<R> {
    fn default() -> Self {
        Self(Core::new())
    }
}

impl FakeVisualSearch {
    pub const ID: &'static str = "fake-search";

    pub fn set_results(&self, candidates: Vec<SearchCandidate>) {
        self.core.0.reply(String::new(), candidates);
    }

    pub fn fault(&self, fault: CallFailure) {
        self.core.0.fault(None, fault);
    }

    pub fn before_call(&self, hook: impl FnMut(&FakeCall) + Send + 'static) {
        self.core.0.set_hook(Box::new(hook));
    }

    pub fn clear_before_call(&self) {
        self.core.0.clear_hook();
    }

    pub fn requests(&self) -> Vec<FakeCall> {
        self.core.0.requests()
    }

    pub fn clear_requests(&self) {
        self.core.0.clear_log();
    }
}

impl VisualSearchProvider for FakeVisualSearch {
    fn id(&self) -> String {
        Self::ID.to_owned()
    }

    fn search(&self, image: &ResearchImage) -> Result<SearchReply, CallFailure> {
        let call = FakeCall {
            port: "search",
            stage: Some(Stage::Find),
            unit_key: "cover".to_owned(),
            images: vec![(image.sha256().to_owned(), image.long_edge())],
            listing_images: Vec::new(),
            drawings: Vec::new(),
            input: Json::Null,
            language: String::new(),
            model: String::new(),
            instructions: String::new(),
            url: None,
        };
        let candidates = self.core.0.arrive(call, "")?.unwrap_or_default();
        Ok(SearchReply {
            exchange: Exchange {
                request: json!({ "image": { "image_sha256": image.sha256() } }),
                response: serde_json::to_value(&candidates).unwrap_or(Json::Null),
            },
            candidates,
            usage: None,
        })
    }
}

/// A scripted page.
#[derive(Debug, Clone, PartialEq)]
pub struct PageScript {
    pub obtained: bool,
    pub final_url: Option<String>,
    pub title: String,
    pub text: String,
    pub images: Vec<Vec<u8>>,
    /// The site refuses automated reading (`PageReply::blocked`).
    pub blocked: bool,
}

impl PageScript {
    pub fn page(title: &str, images: Vec<Vec<u8>>) -> Self {
        Self {
            obtained: true,
            final_url: None,
            title: title.to_owned(),
            text: format!("{title} — listing text"),
            images,
            blocked: false,
        }
    }

    pub fn unobtainable() -> Self {
        Self {
            obtained: false,
            final_url: None,
            title: String::new(),
            text: String::new(),
            images: Vec::new(),
            blocked: false,
        }
    }

    /// A page whose site refuses automated reading (403, or 429 with a long `Retry-After`).
    pub fn blocked() -> Self {
        Self {
            blocked: true,
            ..Self::unobtainable()
        }
    }
}

/// The page reader stand-in (`fake-reader`), scripted per URL. An unscripted URL reads as a page
/// titled with its URL, without images.
#[derive(Default)]
pub struct FakePageReader {
    core: CoreHolder<PageScript>,
}

impl FakePageReader {
    pub const ID: &'static str = "fake-reader";

    pub fn set_page(&self, url: &str, page: PageScript) {
        self.core.0.reply(url.to_owned(), page);
    }

    pub fn fault(&self, fault: CallFailure) {
        self.core.0.fault(None, fault);
    }

    pub fn fault_for(&self, url: &str, fault: CallFailure) {
        self.core.0.fault(Some(url.to_owned()), fault);
    }

    pub fn before_call(&self, hook: impl FnMut(&FakeCall) + Send + 'static) {
        self.core.0.set_hook(Box::new(hook));
    }

    pub fn clear_before_call(&self) {
        self.core.0.clear_hook();
    }

    pub fn requests(&self) -> Vec<FakeCall> {
        self.core.0.requests()
    }

    pub fn clear_requests(&self) {
        self.core.0.clear_log();
    }
}

impl PageReader for FakePageReader {
    fn id(&self) -> String {
        Self::ID.to_owned()
    }

    fn read(&self, url: &str) -> Result<PageReply, CallFailure> {
        let call = FakeCall {
            port: "reader",
            stage: Some(Stage::Read),
            unit_key: url.to_owned(),
            images: Vec::new(),
            listing_images: Vec::new(),
            drawings: Vec::new(),
            input: Json::Null,
            language: String::new(),
            model: String::new(),
            instructions: String::new(),
            url: Some(url.to_owned()),
        };
        let page = self
            .core
            .0
            .arrive(call, url)?
            .unwrap_or_else(|| PageScript::page(url, Vec::new()));
        Ok(PageReply {
            exchange: Exchange {
                request: json!({ "url": url }),
                response: json!({
                    "obtained": page.obtained,
                    "final_url": page.final_url,
                    "title": page.title,
                    "text": page.text,
                }),
            },
            obtained: page.obtained,
            final_url: page.final_url,
            title: page.title,
            text: page.text,
            images: page.images,
            usage: None,
            blocked: page.blocked,
            note: None,
        })
    }
}

/// What [`FakeResearchHttp`] answers a matching request with.
pub type HttpScript = Result<crate::adapters::http::HttpReply, crate::adapters::http::HttpFailure>;

struct HttpRule {
    method: String,
    prefix: String,
    reply: HttpScript,
    once: bool,
}

#[derive(Default)]
struct HttpState {
    rules: Vec<HttpRule>,
    log: Vec<crate::adapters::http::HttpRequest>,
}

/// The HTTP seam stand-in (R8·U1): replays scripted replies (typically capture files, see
/// [`reply_from_capture`]) and records every request (method, URL, headers, every body part).
///
/// Matching: the first rule, in the order added, whose method equals the request's and whose URL
/// prefix the request's URL starts with. A `once` rule is used up by its match; an `always` rule
/// stays. An unscripted request gets a fixed 404 reply and is recorded; it never panics.
#[derive(Default)]
pub struct FakeResearchHttp {
    state: Mutex<HttpState>,
}

/// The body of the fixed reply to an unscripted request.
pub const UNSCRIPTED: &str = "not scripted";

impl FakeResearchHttp {
    fn add(&self, method: &str, prefix: &str, reply: HttpScript, once: bool) {
        self.state.lock().unwrap().rules.push(HttpRule {
            method: method.to_owned(),
            prefix: prefix.to_owned(),
            reply,
            once,
        });
    }

    /// Answers the next matching request once.
    pub fn once(&self, method: &str, prefix: &str, reply: HttpScript) {
        self.add(method, prefix, reply, true);
    }

    /// Answers every matching request.
    pub fn always(&self, method: &str, prefix: &str, reply: HttpScript) {
        self.add(method, prefix, reply, false);
    }

    /// Every request received, in order.
    pub fn requests(&self) -> Vec<crate::adapters::http::HttpRequest> {
        self.state.lock().unwrap().log.clone()
    }

    pub fn clear_requests(&self) {
        self.state.lock().unwrap().log.clear();
    }
}

impl crate::adapters::http::ResearchHttp for FakeResearchHttp {
    fn send(&self, request: &crate::adapters::http::HttpRequest) -> HttpScript {
        psm_infra::sqlite::timing::slow_step("research_http");
        let mut state = self.state.lock().unwrap();
        state.log.push(request.clone());
        let found = state.rules.iter().position(|rule| {
            rule.method.eq_ignore_ascii_case(&request.method)
                && request.url.starts_with(&rule.prefix)
        });
        match found {
            Some(at) if state.rules[at].once => state.rules.remove(at).reply,
            Some(at) => state.rules[at].reply.clone(),
            None => Ok(crate::adapters::http::HttpReply {
                status: 404,
                headers: Vec::new(),
                body: UNSCRIPTED.as_bytes().to_vec(),
            }),
        }
    }
}

/// The reply a capture file recorded (`response.status`, `.headers`, `.body`): a string body is
/// its bytes, `null` (an omitted third-party body) is empty, any other JSON is serialized.
pub fn reply_from_capture(capture: &Json) -> crate::adapters::http::HttpReply {
    let response = &capture["response"];
    let headers = response["headers"]
        .as_object()
        .map(|map| {
            map.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_owned()))
                .collect()
        })
        .unwrap_or_default();
    let body = match &response["body"] {
        Json::Null => Vec::new(),
        Json::String(text) => text.as_bytes().to_vec(),
        other => serde_json::to_vec(other).unwrap_or_default(),
    };
    crate::adapters::http::HttpReply {
        status: u16::try_from(response["status"].as_u64().unwrap_or(0)).unwrap_or(0),
        headers,
        body,
    }
}

#[derive(Debug, Clone)]
pub struct ImageEditScript {
    pub png: Vec<u8>,
    pub usage: Option<Vec<(String, i64)>>,
}

/// The image-edit provider test seam: one scripted PNG, faults, and an ordered request log.
pub struct FakeImageEdit {
    core: Core<ImageEditScript>,
}
impl Default for FakeImageEdit {
    fn default() -> Self {
        Self { core: Core::new() }
    }
}
impl FakeImageEdit {
    pub const ID: &'static str = "fake-image-edit";
    /// The reply of every unit that has none of its own.
    pub fn reply(&self, png: Vec<u8>, usage: Option<Vec<(String, i64)>>) {
        self.core
            .reply("style".into(), ImageEditScript { png, usage });
    }
    /// The reply of one unit (`style:2`).
    pub fn reply_for(&self, unit_key: &str, png: Vec<u8>, usage: Option<Vec<(String, i64)>>) {
        self.core
            .reply(unit_key.into(), ImageEditScript { png, usage });
    }
    /// A fault for the next call of any unit.
    pub fn fault(&self, failure: CallFailure) {
        self.core.fault(None, failure);
    }
    /// A fault for the next call (kept for the ID2·U2 tests: any unit).
    pub fn fault_for(&self, failure: CallFailure) {
        self.fault(failure);
    }
    /// A fault for the next call of one unit.
    pub fn fault_unit(&self, unit_key: &str, failure: CallFailure) {
        self.core.fault(Some(unit_key.into()), failure);
    }
    pub fn requests(&self) -> Vec<FakeCall> {
        self.core.requests()
    }
    pub fn before_call(&self, hook: impl FnMut(&FakeCall) + Send + 'static) {
        self.core.set_hook(Box::new(hook));
    }
    pub fn clear_before_call(&self) {
        self.core.clear_hook();
    }
}
/// UCc CS.2: a recorded whole-photo drawing as the style call answers the crop it is sent — the
/// drawing cut to the style crop (`run::style_box`) of its own silhouette, which is what a test's
/// `FakeCutout` of that silhouette makes the call send. Built at run time; fixtures are never
/// edited.
pub fn drawing_of_crop(png: &[u8]) -> Vec<u8> {
    let rgb = image::load_from_memory(png)
        .expect("a drawing PNG")
        .to_rgb8();
    let mask = psm_illustrate::clear::clear_white(&rgb).silhouette;
    let b = crate::illustrator::run::style_box(&mask);
    let crop = image::imageops::crop_imm(&rgb, b.x0, b.y0, b.width(), b.height()).to_image();
    crate::illustrator::images::rgb_png(&crop).expect("a PNG")
}
impl ImageEditProvider for FakeImageEdit {
    fn id(&self) -> String {
        Self::ID.into()
    }
    fn edit(&self, request: &ImageEditRequest) -> Result<ImageEditReply, CallFailure> {
        let call = FakeCall {
            port: "image",
            stage: Some(Stage::Style),
            unit_key: request.unit_key.clone(),
            images: match &request.source {
                crate::ports::EditSource::Photo(photo) => {
                    vec![(photo.sha256().into(), photo.long_edge())]
                }
                crate::ports::EditSource::File(sha) => vec![(sha.clone(), 0)],
            },
            listing_images: request.examples.clone(),
            drawings: Vec::new(),
            input: json!({ "prompt": request.prompt, "quality": request.quality }),
            language: String::new(),
            model: request.model.clone(),
            instructions: request.prompt.clone(),
            url: None,
        };
        let script = self
            .core
            .arrive(call, &request.unit_key)?
            .or_else(|| self.core.scripted("style"))
            .ok_or_else(|| status(400, "no image-edit reply scripted"))?;
        let sha = crate::files::sha256_hex(&script.png);
        Ok(ImageEditReply {
            png: script.png,
            usage: script.usage,
            exchange: Exchange {
                request: match &request.source {
                    crate::ports::EditSource::Photo(photo) => {
                        json!({ "photo": { "image_sha256": photo.sha256() },
                        "examples": request.examples.iter().map(|s| json!({ "image_sha256": s })).collect::<Vec<_>>() })
                    }
                    crate::ports::EditSource::File(sha) => json!({ "file": { "image_sha256": sha },
                        "examples": request.examples.iter().map(|s| json!({ "image_sha256": s })).collect::<Vec<_>>() }),
                },
                response: json!({ "image_sha256": sha }),
            },
        })
    }
}
