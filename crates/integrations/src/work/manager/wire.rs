//! Manager contract v2 field names and refusal codes, and the wake addendum's status body
//! (master plan §5 AD.3–AD.5). No other module owns these words.
use chrono::{TimeZone, Utc};
use psm_core::domain::work::*;
use serde_json::{Value as Json, json};

/// AD.3: an HTTP answer of an API call → its `data`, or the core outcome.
pub fn classify(status: u16, body: &[u8]) -> Result<Json, WorkError> {
    match status {
        // The body may be the edge's HTML: never read (wake §3.2).
        502..=504 => return Err(WorkError::Asleep),
        401 => return Err(WorkError::Refused),
        // The transport never follows a redirect (MC-MG16).
        300..=399 => return Err(WorkError::BadReply("redirect".into())),
        500..=599 => return Err(WorkError::Server(status)),
        _ => {}
    }
    let parsed: Json =
        serde_json::from_slice(body).map_err(|_| WorkError::BadReply("invalid json".into()))?;
    let envelope_ok = parsed.get("ok").and_then(Json::as_bool);
    if status == 200 {
        return match (envelope_ok, parsed.get("data")) {
            (Some(true), Some(data)) => Ok(data.clone()),
            _ => Err(WorkError::BadReply("invalid envelope".into())),
        };
    }
    if status == 404
        && envelope_ok.is_none()
        && parsed.get("detail").and_then(Json::as_str) == Some("Not Found")
    {
        return Err(WorkError::NotDeployed);
    }
    // FastAPI's own validation answer (`{"detail": [...]}`), not the envelope.
    if status == 422 && envelope_ok.is_none() {
        return Err(WorkError::Rejected {
            status,
            refusal: Refusal::InvalidRequest,
        });
    }
    if matches!(status, 404 | 409 | 422)
        && envelope_ok == Some(false)
        && let Some(error) = parsed.get("error").and_then(Json::as_str)
    {
        let code = error.split(':').next().unwrap_or(error).trim();
        return Err(WorkError::Rejected {
            status,
            refusal: refusal(code),
        });
    }
    Err(WorkError::BadReply("unexpected status".into()))
}

fn refusal(code: &str) -> Refusal {
    match code {
        "WORKER_NOT_FOUND" => Refusal::WorkerUnknown,
        "WORKER_NOT_PHOTOGRAPHER" => Refusal::WorkerNotAllowed,
        "PAUSE_REASON_INVALID" => Refusal::ReasonInvalid,
        "ITEM_NOT_FOUND" => Refusal::ItemUnknown,
        "ITEM_REF_CONFLICT" | "ITEM_AMBIGUOUS" => Refusal::ItemUnclear,
        "NO_PHOTOGRAPHY_TASK" => Refusal::NoTask,
        "INSTANCE_SUPERSEDED" => Refusal::Superseded,
        "PHOTOGRAPHY_REF_MISMATCH" => Refusal::RefMismatch,
        "STEP_NOT_OPEN" => Refusal::StepNotOpen,
        "NO_RECORDED_TIME" => Refusal::NoRecordedTime,
        "INVALID_REQUEST" => Refusal::InvalidRequest,
        other => Refusal::Other(other.to_owned()),
    }
}

/// An item reference as the contract's `ItemRef`: only the identifiers present (MC-MG14 §1).
pub fn item(item: &ItemRef) -> Json {
    let mut map = serde_json::Map::new();
    if let Some(v) = &item.supplier_id {
        map.insert("itemId".into(), json!(v));
    }
    if let Some(v) = &item.barcode {
        map.insert("articleNumber".into(), json!(v));
    }
    if let Some(v) = &item.sku {
        map.insert("sku".into(), json!(v));
    }
    Json::Object(map)
}

/// The item reference as the status read's query string (contract §5.4).
pub fn item_query(item: &ItemRef) -> String {
    let mut pairs = Vec::new();
    if let Some(v) = &item.supplier_id {
        pairs.push(("itemId", v.as_str()));
    }
    if let Some(v) = &item.barcode {
        pairs.push(("articleNumber", v.as_str()));
    }
    if let Some(v) = &item.sku {
        pairs.push(("sku", v.as_str()));
    }
    query(&pairs)
}

/// A URL-encoded query string.
pub fn query(pairs: &[(&str, &str)]) -> String {
    let mut url = reqwest::Url::parse("https://query.invalid/").expect("constant URL");
    url.query_pairs_mut().extend_pairs(pairs.iter().copied());
    url.query().unwrap_or("").to_owned()
}

/// The body of `PUT …/activity` (contract §6.2, AD.4). `reason` is the configured pause reason,
/// sent with published-item work only.
pub fn activity_body(req: &ActivityRequest, reason: &str) -> Json {
    let activity = req.activity.as_ref().map(|a| match a.kind {
        WorkKind::Task => {
            let mut v = json!({ "kind": "photography_task" });
            if let Some(i) = &a.item {
                v["item"] = item(i);
            }
            v
        }
        WorkKind::Published => {
            let mut v = json!({ "kind": "non_task", "pauseReasonId": reason });
            if let Some(i) = &a.item {
                v["item"] = item(i);
            }
            if let Some(d) = &a.description {
                v["description"] = json!(d);
            }
            v
        }
    });
    json!({
        "instanceId": req.instance_id,
        "sequence": req.sequence,
        "intent": match req.intent {
            Intent::Set => "set",
            Intent::Heartbeat => "heartbeat",
        },
        "takeOver": req.take_over,
        "sessionRef": req.session_ref,
        "observedAt": observed_at(req.observed_at_ms),
        "activity": activity,
    })
}

/// RFC 3339 UTC with milliseconds (`2026-12-11T09:15:02.000Z`).
fn observed_at(ms: i64) -> Option<String> {
    Utc.timestamp_millis_opt(ms)
        .single()
        .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
}

pub fn activity_answer(data: &Json) -> Result<ActivityAnswer, WorkError> {
    let applied = match data.get("applied").and_then(Json::as_str) {
        Some("started") => Applied::Started,
        Some("resumed") => Applied::Resumed,
        Some("switched") => Applied::Switched,
        Some("paused") => Applied::Paused,
        Some("unchanged") => Applied::Unchanged,
        Some("stale_ignored") => Applied::StaleIgnored,
        Some("ended") => Applied::Ended,
        _ => return Err(WorkError::BadReply("applied".into())),
    };
    let state = activity_state(
        data.get("activity")
            .ok_or_else(|| WorkError::BadReply("activity".into()))?,
    )?;
    Ok(ActivityAnswer { applied, state })
}

pub fn activity_state(data: &Json) -> Result<ActivityState, WorkError> {
    let text = |v: &Json, key: &str| v.get(key).and_then(Json::as_str).map(str::to_owned);
    let current = match data.get("current").filter(|v| !v.is_null()) {
        None => None,
        Some(v) => Some(CurrentActivity {
            kind: match v.get("kind").and_then(Json::as_str) {
                Some("photography_task") => WorkKind::Task,
                Some("non_task") => WorkKind::Published,
                _ => return Err(WorkError::BadReply("kind".into())),
            },
            supplier_id: text(v, "itemId"),
            work_ref: text(v, "photographyRef"),
            session_ref: text(v, "sessionRef"),
        }),
    };
    let ended = match data.get("ended").filter(|v| !v.is_null()) {
        None => None,
        Some(v) => Some(match v.get("reason").and_then(Json::as_str) {
            Some("connection_lost") => EndedReason::ConnectionLost,
            Some("changed_in_manager") => EndedReason::ChangedInManager,
            Some("completed") => EndedReason::Completed,
            _ => return Err(WorkError::BadReply("ended".into())),
        }),
    };
    Ok(ActivityState {
        owner_instance_id: text(data, "ownerInstanceId"),
        current,
        ended,
    })
}

fn field(v: &Json, key: &str) -> Result<String, WorkError> {
    v.get(key)
        .and_then(Json::as_str)
        .map(str::to_owned)
        .ok_or_else(|| WorkError::BadReply(key.into()))
}

fn list<'a>(data: &'a Json, key: &str) -> Result<&'a Vec<Json>, WorkError> {
    data.get(key)
        .and_then(Json::as_array)
        .ok_or_else(|| WorkError::BadReply(key.into()))
}

pub fn workers(data: &Json) -> Result<Vec<Photographer>, WorkError> {
    list(data, "workers")?
        .iter()
        .map(|w| {
            Ok(Photographer {
                worker_id: field(w, "workerId")?,
                username: field(w, "username")?,
            })
        })
        .collect()
}

pub fn reasons(data: &Json) -> Result<Vec<PauseReasonChoice>, WorkError> {
    list(data, "pauseReasons")?
        .iter()
        .map(|v| {
            Ok(PauseReasonChoice {
                id: field(v, "pauseReasonId")?,
                name: field(v, "name")?,
            })
        })
        .collect()
}

pub fn status(data: &Json) -> Result<ItemStatus, WorkError> {
    let p = data
        .get("photography")
        .ok_or_else(|| WorkError::BadReply("photography".into()))?;
    Ok(ItemStatus {
        status: match p.get("status").and_then(Json::as_str) {
            Some("open") => StepStatus::Open,
            Some("addable") => StepStatus::Addable,
            Some("unavailable") => StepStatus::Unavailable,
            _ => return Err(WorkError::BadReply("status".into())),
        },
        step_state: match p.get("stepState").and_then(Json::as_str) {
            Some("pending") => Some(StepState::Pending),
            Some("working") => Some(StepState::Working),
            Some("paused") => Some(StepState::Paused),
            _ => None,
        },
        work_ref: p
            .get("photographyRef")
            .and_then(Json::as_str)
            .map(str::to_owned),
        completed_before: p
            .get("completedBefore")
            .and_then(Json::as_bool)
            .unwrap_or(false),
    })
}

/// Contract §7: `photographyRef` is sent only when there is one (MC-MG12 §7: a reference
/// mismatch is resent without it).
pub fn completion_body(req: &CompletionRequest) -> Json {
    let mut body = json!({
        "workerId": req.worker_id,
        "item": item(&req.item),
        "markTimeInaccurate": req.mark_inaccurate,
        "instanceId": req.instance_id,
        "sessionRef": req.session_ref,
    });
    if let (Some(work_ref), Some(fields)) = (&req.work_ref, body.as_object_mut()) {
        fields.insert("photographyRef".into(), Json::String(work_ref.clone()));
    }
    body
}

pub fn completion(data: &Json) -> Result<CompletionAnswer, WorkError> {
    let already = match data.get("result").and_then(Json::as_str) {
        Some("completed") => false,
        Some("already_completed") => true,
        _ => return Err(WorkError::BadReply("result".into())),
    };
    Ok(CompletionAnswer {
        already,
        work_ref: data
            .get("photographyRef")
            .and_then(Json::as_str)
            .map(str::to_owned),
        marked: data
            .get("timeMarkedInaccurate")
            .and_then(Json::as_bool)
            .unwrap_or(false),
    })
}

pub fn mark_body(req: &MarkRequest) -> Json {
    json!({
        "workerId": req.worker_id,
        "item": item(&req.item),
        "photographyRef": req.work_ref,
    })
}

pub fn mark(data: &Json) -> Result<MarkAnswer, WorkError> {
    let already = match data.get("result").and_then(Json::as_str) {
        Some("marked") => false,
        Some("already_marked") => true,
        _ => return Err(WorkError::BadReply("result".into())),
    };
    Ok(MarkAnswer {
        already,
        work_ref: data
            .get("photographyRef")
            .and_then(Json::as_str)
            .map(str::to_owned),
    })
}

pub fn search(data: &Json) -> Result<SupplierPage, WorkError> {
    let text =
        |v: &Json, pointer: &str| v.pointer(pointer).and_then(Json::as_str).map(str::to_owned);
    let hits = list(data, "items")?
        .iter()
        .map(|v| {
            Ok(SupplierHit {
                supplier_id: field(v, "itemId")?,
                sku: text(v, "/sku"),
                barcode: text(v, "/articleNumber"),
                category: text(v, "/itemType/name"),
                upholstery: v
                    .get("upholstery")
                    .filter(|u| !u.is_null())
                    .map(|u| Upholstery {
                        name: text(u, "/name").unwrap_or_default(),
                        code: text(u, "/code"),
                        swatch_url: text(u, "/imageUrl"),
                    }),
                preview: text(v, "/previewImage/url").map(|url| PreviewRef { url }),
            })
        })
        .collect::<Result<Vec<_>, WorkError>>()?;
    Ok(SupplierPage {
        hits,
        truncated: data
            .get("truncated")
            .and_then(Json::as_bool)
            .unwrap_or(false),
    })
}

/// The wake service's status body (wake §3.4): a version other than 1 or an unknown state is
/// `Unknown`; a phase other than the four is none.
pub fn wake(data: &Json) -> WakeStatus {
    if data.get("version").and_then(Json::as_u64) != Some(1) {
        return WakeStatus::Unknown;
    }
    match data.get("state").and_then(Json::as_str) {
        Some("READY") => WakeStatus::Ready,
        Some("SLEEPING") => WakeStatus::Sleeping,
        Some("FAILED") => WakeStatus::Failed {
            needs_operator: data
                .get("needs_operator")
                .and_then(Json::as_bool)
                .unwrap_or(false),
        },
        Some("STARTING") => WakeStatus::Starting {
            phase: match data.get("phase").and_then(Json::as_str) {
                Some("DATABASE") => Some(WakePhase::Database),
                Some("SERVER") => Some(WakePhase::Server),
                Some("APPLICATION") => Some(WakePhase::Application),
                Some("HEALTH_CHECK") => Some(WakePhase::HealthCheck),
                _ => None,
            },
            retry_after_s: data
                .get("retry_after_seconds")
                .and_then(Json::as_u64)
                .map_or(3, |s| u32::try_from(s).unwrap_or(u32::MAX)),
        },
        _ => WakeStatus::Unknown,
    }
}
