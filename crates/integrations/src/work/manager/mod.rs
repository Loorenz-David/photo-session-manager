//! The Manager adapter (master plan §5 AD): `WorkTracker` and `ItemSupplier` over `ManagerHttp`.
//! Contract words live in `wire.rs`; this file builds addresses and headers and maps transport
//! failures. The key is read from the secrets port on each call and sent only to the configured
//! server; wake calls carry no key and no activity header (MC-MG16).
pub mod address;
pub mod hours;
pub mod transport;
pub mod wire;

use psm_core::{
    domain::work::*,
    ports::{
        secrets::SecretStore,
        work::{ItemSupplier, WorkTracker},
    },
};
use serde_json::Value as Json;
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};
use transport::{HttpCall, ManagerHttp, NetError};

/// Every Manager call's total time-out, in seconds (MC-MG16).
pub const CALL_TIMEOUT_S: u32 = 15;

/// The live settings the adapter reads at each call (server, wake server, pause reason).
pub type SettingsSource = Arc<dyn Fn() -> WorkSettings + Send + Sync>;

pub struct ManagerAdapter {
    http: Arc<dyn ManagerHttp>,
    secrets: Arc<dyn SecretStore>,
    settings: SettingsSource,
    /// AD.4: the bytes of the last activity request, kept for its retries (same instance and
    /// sequence → the same bytes).
    built: Mutex<Option<(String, u64, Vec<u8>)>>,
}

fn kind_header(kind: CallKind) -> &'static str {
    match kind {
        CallKind::User => "user",
        CallKind::Background => "background",
    }
}

impl ManagerAdapter {
    pub fn new(
        http: Arc<dyn ManagerHttp>,
        secrets: Arc<dyn SecretStore>,
        settings: SettingsSource,
    ) -> Self {
        Self {
            http,
            secrets,
            settings,
            built: Mutex::new(None),
        }
    }

    /// One API call: `route` is the path template logged (never ids or the query), `path` the
    /// real path and query under `<server>/api/v1/`.
    fn call(
        &self,
        method: &str,
        route: &str,
        path: &str,
        body: Option<Vec<u8>>,
        kind: CallKind,
    ) -> Result<Json, WorkError> {
        let settings = (self.settings)();
        let server = address::checked_server(&settings.server).ok_or(WorkError::NotConfigured)?;
        let url = format!("{server}/api/v1/{path}");
        let key = self
            .secrets
            .get(KEY_ACCOUNT)
            .ok()
            .flatten()
            .filter(|k| !k.trim().is_empty())
            .ok_or(WorkError::NotConfigured)?;
        let mut headers = vec![
            ("X-Beyo-Activity".to_owned(), kind_header(kind).to_owned()),
            ("Accept".to_owned(), "application/json".to_owned()),
        ];
        // The key goes only to an address under the configured server.
        if url.starts_with(&format!("{server}/")) {
            headers.push(("X-API-KEY".to_owned(), key));
        }
        let started = Instant::now();
        let reply = self.http.send(HttpCall {
            method: method.into(),
            url,
            headers,
            body,
            timeout_s: CALL_TIMEOUT_S,
        });
        let ms = started.elapsed().as_millis();
        let status = match &reply {
            Ok(r) if matches!(r.status, 502..=504) => "asleep".to_owned(),
            Ok(r) => r.status.to_string(),
            Err(NetError::Timeout | NetError::Connect) => "asleep".to_owned(),
            Err(NetError::Other) => "net".to_owned(),
        };
        tracing::info!(
            target: "psm::work",
            "work.call {route} kind={} status={status} ms={ms}",
            kind_header(kind)
        );
        let reply = reply.map_err(|e| match e {
            NetError::Timeout | NetError::Connect => WorkError::Asleep,
            NetError::Other => WorkError::BadReply("transport".into()),
        })?;
        wire::classify(reply.status, &reply.body)
    }

    fn json_bytes(body: &Json) -> Vec<u8> {
        body.to_string().into_bytes()
    }

    /// AD.5: a wake-service call (no key, no activity header).
    fn wake_call(&self, method: &str, path: &str) -> Result<WakeStatus, WakeError> {
        let settings = (self.settings)();
        let server =
            address::checked_server(&settings.wake_server).ok_or(WakeError::Unavailable)?;
        let reply = self
            .http
            .send(HttpCall {
                method: method.into(),
                url: format!("{server}/system/{path}"),
                headers: vec![("Accept".into(), "application/json".into())],
                body: None,
                timeout_s: CALL_TIMEOUT_S,
            })
            .map_err(|_| WakeError::RateLimited)?;
        match reply.status {
            200 | 202 => serde_json::from_slice::<Json>(&reply.body)
                .map(|json| wire::wake(&json))
                .map_err(|_| WakeError::Unavailable),
            429 | 500..=599 => Err(WakeError::RateLimited),
            403 | 404 => Err(WakeError::Refused(reply.status)),
            _ => Err(WakeError::Unavailable),
        }
    }

    /// The activity request's bytes: built once per (instance, sequence) and kept for retries.
    fn activity_bytes(&self, req: &ActivityRequest) -> Vec<u8> {
        let mut built = self.built.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((instance, sequence, bytes)) = built.as_ref()
            && *instance == req.instance_id
            && *sequence == req.sequence
        {
            return bytes.clone();
        }
        let settings = (self.settings)();
        let reason = settings
            .pause_reason
            .as_ref()
            .map(|r| r.id.as_str())
            .unwrap_or("");
        let bytes = Self::json_bytes(&wire::activity_body(req, reason));
        *built = Some((req.instance_id.clone(), req.sequence, bytes.clone()));
        bytes
    }
}

impl WorkTracker for ManagerAdapter {
    fn put_activity(
        &self,
        req: &ActivityRequest,
        kind: CallKind,
    ) -> Result<ActivityAnswer, WorkError> {
        let body = self.activity_bytes(req);
        let data = self.call(
            "PUT",
            "photography/workers/{workerId}/activity",
            &format!("photography/workers/{}/activity", encode(&req.worker_id)),
            Some(body),
            kind,
        )?;
        wire::activity_answer(&data)
    }

    fn read_activity(&self, worker_id: &str, kind: CallKind) -> Result<ActivityState, WorkError> {
        let data = self.call(
            "GET",
            "photography/workers/{workerId}/activity",
            &format!("photography/workers/{}/activity", encode(worker_id)),
            None,
            kind,
        )?;
        wire::activity_state(
            data.get("activity")
                .ok_or_else(|| WorkError::BadReply("activity".into()))?,
        )
    }

    fn complete(&self, req: &CompletionRequest) -> Result<CompletionAnswer, WorkError> {
        let body = Self::json_bytes(&wire::completion_body(req));
        let data = self.call(
            "POST",
            "photography/items/complete",
            "photography/items/complete",
            Some(body),
            CallKind::Background,
        )?;
        wire::completion(&data)
    }

    fn mark_inaccurate(&self, req: &MarkRequest, kind: CallKind) -> Result<MarkAnswer, WorkError> {
        let body = Self::json_bytes(&wire::mark_body(req));
        let data = self.call(
            "POST",
            "photography/items/mark-time-inaccurate",
            "photography/items/mark-time-inaccurate",
            Some(body),
            kind,
        )?;
        wire::mark(&data)
    }

    fn item_status(&self, item: &ItemRef, kind: CallKind) -> Result<ItemStatus, WorkError> {
        let data = self.call(
            "GET",
            "photography/items/status",
            &format!("photography/items/status?{}", wire::item_query(item)),
            None,
            kind,
        )?;
        wire::status(&data)
    }

    fn workers(&self, kind: CallKind) -> Result<Vec<Photographer>, WorkError> {
        let data = self.call(
            "GET",
            "photography/workers",
            "photography/workers",
            None,
            kind,
        )?;
        wire::workers(&data)
    }

    fn pause_reasons(
        &self,
        worker_id: &str,
        kind: CallKind,
    ) -> Result<Vec<PauseReasonChoice>, WorkError> {
        let data = self.call(
            "GET",
            "photography/pause-reasons",
            &format!(
                "photography/pause-reasons?{}",
                wire::query(&[("workerId", worker_id)])
            ),
            None,
            kind,
        )?;
        wire::reasons(&data)
    }

    fn wake(&self) -> Result<WakeStatus, WakeError> {
        self.wake_call("POST", "wake")
    }

    fn wake_status(&self) -> Result<WakeStatus, WakeError> {
        self.wake_call("GET", "status")
    }

    fn awake_hours(&self, now_ms: i64) -> AwakeHours {
        hours::awake_hours(now_ms)
    }
}

impl ItemSupplier for ManagerAdapter {
    fn find_sku(&self, sku: &str) -> Result<bool, WorkError> {
        let sku = sku.trim();
        if !(3..=128).contains(&sku.chars().count()) {
            return Ok(false);
        }
        let data = self.call(
            "GET",
            "session-manager/items/search",
            &format!(
                "session-manager/items/search?{}",
                wire::query(&[("sku", sku)])
            ),
            None,
            CallKind::User,
        )?;
        let page = wire::search(&data)?;
        Ok(page.hits.iter().any(|hit| {
            hit.sku
                .as_deref()
                .is_some_and(|s| s.trim().to_lowercase() == sku.to_lowercase())
        }))
    }
    fn search(&self, text: &str) -> Result<SupplierPage, WorkError> {
        let Some(text) = psm_core::mechanisms::work::search_text(text) else {
            return Ok(SupplierPage {
                hits: vec![],
                truncated: false,
            });
        };
        let data = self.call(
            "GET",
            "session-manager/items/search",
            &format!(
                "session-manager/items/search?{}",
                wire::query(&[("q", text)])
            ),
            None,
            CallKind::User,
        )?;
        wire::search(&data)
    }

    /// The preview's bytes (in memory only; MC-MG14 §4). Public https addresses; never the key.
    fn preview(&self, preview: &PreviewRef) -> Result<Vec<u8>, WorkError> {
        let url = reqwest::Url::parse(&preview.url)
            .map_err(|_| WorkError::BadReply("preview address".into()))?;
        if url.scheme() != "https" {
            return Err(WorkError::BadReply("preview address".into()));
        }
        let reply = self
            .http
            .send(HttpCall {
                method: "GET".into(),
                url: preview.url.clone(),
                headers: vec![],
                body: None,
                timeout_s: CALL_TIMEOUT_S,
            })
            .map_err(|e| match e {
                NetError::Timeout | NetError::Connect => WorkError::Asleep,
                NetError::Other => WorkError::BadReply("transport".into()),
            })?;
        if reply.status != 200 {
            return Err(WorkError::BadReply("preview".into()));
        }
        Ok(reply.body)
    }
}

/// A path segment, percent-encoded.
fn encode(segment: &str) -> String {
    let mut url = reqwest::Url::parse("https://segment.invalid/").expect("constant URL");
    url.path_segments_mut()
        .map(|mut s| {
            s.push(segment);
        })
        .ok();
    url.path().trim_start_matches('/').to_owned()
}
