//! The fake Manager (master plan §5 AD.6): an HTTP-level stand-in behind the adapter's
//! `ManagerHttp`, so every suite row runs the real adapter (envelope, codes, headers, key) and
//! only the wire is fake. It records every call (whether the key was sent, never its value) and
//! answers, per route, from a script queue first, else from a small model of contract v2: the
//! workers and reason below, one activity per worker (§6.2, §6.6 with the observed quirks P1, P3,
//! P4), the five scenario items `PSMT-01…05` (09D §14.1; made-up test values), a prefix search
//! over them. Wake routes answer only from the script. Nothing here touches the network.
use psm_integrations::work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError};
use serde_json::{Value as Json, json};
use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
};

/// The key the fake accepts (made up).
pub const MANAGER_KEY: &str = "mk-test-1";
/// The first test photographer (made up).
pub const WORKER_A: &str = "wrk-a";
pub const WORKER_A_NAME: &str = "photographer-a";
/// The second test photographer (made up).
pub const WORKER_B: &str = "wrk-b";
pub const WORKER_B_NAME: &str = "photographer-b";
/// The one personal pause reason both photographers may use (made up).
pub const REASON: &str = "rsn-photos";
pub const REASON_NAME: &str = "Product photos";
/// The fake's server and wake addresses (made up).
pub const SERVER: &str = "https://manager.test";
pub const WAKE: &str = "https://wake.test";
/// The instant every model record carries (Manager's own clock; never read by the app).
const AT: &str = "2026-12-11T09:00:00.000Z";

/// One recorded call.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    pub method: String,
    pub host: String,
    pub path: String,
    pub query: Option<String>,
    pub activity_header: Option<String>,
    pub key_sent: bool,
    pub body: Option<Json>,
}

/// One scripted answer: a JSON body, raw bytes, a time-out or a connection error.
#[derive(Debug, Clone)]
pub enum FakeAnswer {
    Reply(u16, Json),
    Raw(u16, Vec<u8>),
    Hang,
    Refuse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskState {
    Working,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StepState {
    Pending,
    Working,
    Paused,
    Done,
}

#[derive(Debug, Clone)]
struct Step {
    work_ref: String,
    state: StepState,
    worked: bool,
    marked: bool,
}

#[derive(Debug, Clone)]
struct Item {
    id: String,
    sku: String,
    article: String,
    category: Option<(&'static str, &'static str)>,
    upholstery: bool,
    /// `None`: no task (or only a closed one).
    task: Option<TaskState>,
    /// Another open step besides Photography keeps the task in work after a completion.
    other_open_step: bool,
    steps: Vec<Step>,
}

impl Item {
    fn open_step(&self) -> Option<usize> {
        self.steps.iter().rposition(|s| s.state != StepState::Done)
    }
    fn json(&self) -> Json {
        json!({
            "itemId": self.id,
            "sku": self.sku,
            "articleNumber": self.article,
            "itemType": self.category.map(|(name, major)| json!({"id": format!("cat-{name}"), "name": name, "majorCategory": major})),
            "upholstery": self.upholstery.then(|| json!({"name": "Velvet Moss", "code": "VM-22", "imageUrl": null, "source": "internal"})),
            "canHaveUpholstery": self.upholstery,
            "previewImage": null,
            "match": {"field": "sku", "kind": "prefix"},
        })
    }
}

#[derive(Debug, Clone, Default)]
struct Activity {
    owner: Option<String>,
    last_sequence: Option<u64>,
    current: Option<Json>,
    ended: Option<Json>,
}

#[derive(Debug)]
struct Model {
    workers: Vec<(String, String)>,
    items: Vec<Item>,
    activity: HashMap<String, Activity>,
}

fn scenario_items() -> Vec<Item> {
    let item = |n: u32| Item {
        id: format!("itm_{n}"),
        sku: format!("PSMT-0{n}"),
        article: format!("PSMA-0{n}"),
        category: None,
        upholstery: false,
        task: Some(TaskState::Working),
        other_open_step: false,
        steps: vec![],
    };
    let pending = |n: u32| Step {
        work_ref: format!("step-{n}"),
        state: StepState::Pending,
        worked: false,
        marked: false,
    };
    vec![
        // 01: Armchair (seat), an upholstery; the task's only open step is Photography, pending.
        Item {
            category: Some(("Armchair", "seat")),
            upholstery: true,
            steps: vec![pending(1)],
            ..item(1)
        },
        // 02: a wood category; a READY task, every step done, no Photography step.
        Item {
            category: Some(("Sideboard", "wood")),
            task: Some(TaskState::Ready),
            ..item(2)
        },
        // 03: no category; a task in work with an open Restoration step, no Photography step.
        Item {
            other_open_step: true,
            ..item(3)
        },
        // 04: no task.
        Item {
            task: None,
            ..item(4)
        },
        // 05: a pending Photography step, never started.
        Item {
            steps: vec![pending(5)],
            ..item(5)
        },
    ]
}

impl Default for Model {
    fn default() -> Self {
        Self {
            workers: vec![
                (WORKER_A.into(), WORKER_A_NAME.into()),
                (WORKER_B.into(), WORKER_B_NAME.into()),
            ],
            items: scenario_items(),
            activity: HashMap::new(),
        }
    }
}

type Answer = Result<(u16, Json), NetError>;

fn ok(data: Json) -> Answer {
    Ok((200, json!({"ok": true, "data": data, "warnings": []})))
}

fn refuse(status: u16, code: &str) -> Answer {
    Ok((
        status,
        json!({"ok": false, "error": format!("{code}: refused by the fake")}),
    ))
}

/// `application/x-www-form-urlencoded` decoding of one query value.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() && text.is_char_boundary(i + 3) => {
                match u8::from_str_radix(&text[i + 1..i + 3], 16) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_value(query: Option<&str>, key: &str) -> Option<String> {
    query?
        .split('&')
        .filter_map(|pair| pair.split_once('=').or(Some((pair, ""))))
        .find(|(k, _)| decode(k) == key)
        .map(|(_, v)| decode(v))
}

/// `scheme://host[:port]/path?query` → (host, path, query).
fn split_url(url: &str) -> Option<(String, String, Option<String>)> {
    let (_, rest) = url.split_once("://")?;
    let (authority, path_query) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, "/"),
    };
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => host,
        _ => authority,
    };
    let (path, query) = match path_query.split_once('?') {
        Some((path, query)) => (path, Some(query.to_owned())),
        None => (path_query, None),
    };
    Some((host.to_owned(), path.to_owned(), query))
}

impl Model {
    fn worker_known(&self, worker: &str) -> bool {
        self.workers.iter().any(|(id, _)| id == worker)
    }

    /// Contract §4.1: precedence `itemId` > `articleNumber` > `sku`; a field that matches nothing
    /// is ignored; two fields naming different items conflict.
    fn resolve(&self, item_ref: &Json) -> Result<usize, Answer> {
        let field = |k: &str| {
            item_ref
                .get(k)
                .and_then(Json::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        let (id, article, sku) = (field("itemId"), field("articleNumber"), field("sku"));
        if id.is_none() && article.is_none() && sku.is_none() {
            return Err(refuse(422, "INVALID_REQUEST"));
        }
        let find = |value: &Option<String>, get: fn(&Item) -> &str| {
            value.as_ref().and_then(|v| {
                self.items.iter().position(|i| get(i) == v).or_else(|| {
                    self.items
                        .iter()
                        .position(|i| get(i).eq_ignore_ascii_case(v))
                })
            })
        };
        let found: Vec<usize> = [
            find(&id, |i| &i.id),
            find(&article, |i| &i.article),
            find(&sku, |i| &i.sku),
        ]
        .into_iter()
        .flatten()
        .collect();
        match found.first() {
            None => Err(refuse(404, "ITEM_NOT_FOUND")),
            Some(first) if found.iter().any(|f| f != first) => {
                Err(refuse(409, "ITEM_REF_CONFLICT"))
            }
            Some(first) => Ok(*first),
        }
    }

    fn state_json(&self, worker: &str) -> Json {
        let a = self.activity.get(worker).cloned().unwrap_or_default();
        json!({
            "workerId": worker,
            "ownerInstanceId": a.owner,
            "lastSequence": a.last_sequence,
            "current": a.current,
            "lastHeartbeatAt": a.current.as_ref().map(|_| AT),
            "heartbeatExpiresAt": a.current.as_ref().map(|_| AT),
            "ended": a.ended,
        })
    }

    /// Pauses the Photography step a worker's current task work runs on.
    fn pause_current(&mut self, worker: &str) {
        let Some(work_ref) = self
            .activity
            .get(worker)
            .and_then(|a| a.current.as_ref())
            .and_then(|c| c.get("photographyRef"))
            .and_then(Json::as_str)
            .map(str::to_owned)
        else {
            return;
        };
        for step in self.items.iter_mut().flat_map(|i| i.steps.iter_mut()) {
            if step.work_ref == work_ref && step.state == StepState::Working {
                step.state = StepState::Paused;
            }
        }
    }

    /// The `current` a `set` asks for (contract §6.3, §6.4), or its refusal.
    fn desired(&mut self, activity: &Json, session_ref: &Json) -> Result<Json, Answer> {
        let kind = activity.get("kind").and_then(Json::as_str);
        let reason = activity.get("pauseReasonId");
        match kind {
            Some("photography_task") => {
                if reason.is_some() {
                    return Err(refuse(422, "INVALID_REQUEST"));
                }
                let item_ref = activity
                    .get("item")
                    .ok_or_else(|| refuse(422, "INVALID_REQUEST"))?;
                let index = self.resolve(item_ref)?;
                let item = &mut self.items[index];
                if item.task.is_none() {
                    return Err(refuse(409, "NO_PHOTOGRAPHY_TASK"));
                }
                let step = match item.open_step() {
                    Some(step) => step,
                    None => {
                        let n = item.steps.len() + 1;
                        item.steps.push(Step {
                            work_ref: format!("step-{}-{n}", item.sku.to_ascii_lowercase()),
                            state: StepState::Pending,
                            worked: false,
                            marked: false,
                        });
                        item.task = Some(TaskState::Working);
                        item.steps.len() - 1
                    }
                };
                Ok(json!({
                    "kind": "photography_task",
                    "itemId": item.id,
                    "item": {"sku": item.sku, "articleNumber": item.article},
                    "photographyRef": item.steps[step].work_ref,
                    "pauseReasonId": null,
                    "since": AT,
                    "sessionRef": session_ref,
                }))
            }
            Some("non_task") => {
                if reason.and_then(Json::as_str) != Some(REASON) {
                    return Err(refuse(422, "PAUSE_REASON_INVALID"));
                }
                // An item Manager cannot match is accepted (contract §6.4).
                let item = activity
                    .get("item")
                    .and_then(|r| self.resolve(r).ok())
                    .map(|i| &self.items[i]);
                Ok(json!({
                    "kind": "non_task",
                    "itemId": item.map(|i| i.id.clone()),
                    "item": item.map(|i| json!({"sku": i.sku, "articleNumber": i.article})),
                    "photographyRef": null,
                    "pauseReasonId": REASON,
                    "since": AT,
                    "sessionRef": session_ref,
                }))
            }
            _ => Err(refuse(422, "INVALID_REQUEST")),
        }
    }

    fn same(a: &Json, b: &Json) -> bool {
        a.get("kind") == b.get("kind")
            && a.get("itemId") == b.get("itemId")
            && a.get("photographyRef") == b.get("photographyRef")
    }

    fn put_activity(&mut self, worker: &str, body: Option<&Json>) -> Answer {
        if !self.worker_known(worker) {
            return refuse(404, "WORKER_NOT_FOUND");
        }
        let Some(body) = body else {
            return refuse(422, "INVALID_REQUEST");
        };
        let instance = body.get("instanceId").and_then(Json::as_str);
        let sequence = body
            .get("sequence")
            .and_then(Json::as_u64)
            .filter(|s| *s >= 1);
        let intent = body.get("intent").and_then(Json::as_str);
        let (Some(instance), Some(sequence), Some(intent)) = (instance, sequence, intent) else {
            return refuse(422, "INVALID_REQUEST");
        };
        let take_over = body
            .get("takeOver")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        let activity = body.get("activity").cloned().unwrap_or(Json::Null);
        let session_ref = body.get("sessionRef").cloned().unwrap_or(Json::Null);
        let state = self.activity.entry(worker.to_owned()).or_default().clone();
        let other_owner_running = state.current.is_some()
            && state
                .owner
                .as_deref()
                .is_some_and(|owner| owner != instance);
        // §6.6 (and probe P4): a non-owner's heartbeat, or its `set` without `takeOver`, while the
        // owner's activity runs.
        if other_owner_running && (intent == "heartbeat" || !take_over) {
            return refuse(409, "INSTANCE_SUPERSEDED");
        }
        // Probe P1: the sequence is checked only for the owner.
        if state.owner.as_deref() == Some(instance)
            && state.last_sequence.is_some_and(|last| sequence <= last)
        {
            return ok(json!({"applied": "stale_ignored", "activity": self.state_json(worker)}));
        }
        match intent {
            "heartbeat" => {
                let applied = if state.current.is_some() {
                    "unchanged"
                } else {
                    // Probe P3: after a leave, `ended` with `ended: null`.
                    "ended"
                };
                if state.owner.as_deref() == Some(instance) {
                    self.activity.get_mut(worker).expect("entry").last_sequence = Some(sequence);
                }
                ok(json!({"applied": applied, "activity": self.state_json(worker)}))
            }
            "set" => {
                let applied = if activity.is_null() {
                    self.pause_current(worker);
                    if state.current.is_some() {
                        "paused"
                    } else {
                        "unchanged"
                    }
                } else {
                    let desired = match self.desired(&activity, &session_ref) {
                        Ok(desired) => desired,
                        Err(answer) => return answer,
                    };
                    let applied = match &state.current {
                        Some(current) if Self::same(current, &desired) => "unchanged",
                        Some(_) => "switched",
                        None => "started",
                    };
                    if applied != "unchanged" {
                        self.pause_current(worker);
                    }
                    let resumed = self.start_step(&desired);
                    let applied = if applied == "started" && resumed {
                        "resumed"
                    } else {
                        applied
                    };
                    let entry = self.activity.get_mut(worker).expect("entry");
                    entry.current = Some(desired);
                    applied
                };
                let entry = self.activity.get_mut(worker).expect("entry");
                if activity.is_null() {
                    entry.current = None;
                }
                entry.owner = Some(instance.to_owned());
                entry.last_sequence = Some(sequence);
                entry.ended = None;
                ok(json!({"applied": applied, "activity": self.state_json(worker)}))
            }
            _ => refuse(422, "INVALID_REQUEST"),
        }
    }

    /// Starts (or resumes) the step a task `current` names; answers whether it was paused.
    fn start_step(&mut self, current: &Json) -> bool {
        let Some(work_ref) = current.get("photographyRef").and_then(Json::as_str) else {
            return false;
        };
        let mut resumed = false;
        for step in self.items.iter_mut().flat_map(|i| i.steps.iter_mut()) {
            if step.work_ref == work_ref {
                resumed = step.state == StepState::Paused;
                step.state = StepState::Working;
                step.worked = true;
            }
        }
        resumed
    }

    fn item_status(&self, query: Option<&str>) -> Answer {
        let item_ref = json!({
            "itemId": query_value(query, "itemId"),
            "articleNumber": query_value(query, "articleNumber"),
            "sku": query_value(query, "sku"),
        });
        let index = match self.resolve(&item_ref) {
            Ok(index) => index,
            Err(answer) => return answer,
        };
        let item = &self.items[index];
        let open = item.open_step().map(|s| &item.steps[s]);
        let status = match (item.task, open) {
            (None, _) => "unavailable",
            (Some(_), Some(_)) => "open",
            (Some(_), None) => "addable",
        };
        ok(json!({
            "itemId": item.id,
            "photography": {
                "status": status,
                "completedBefore": item.steps.iter().any(|s| s.state == StepState::Done),
                "photographyRef": open.map(|s| s.work_ref.clone()),
                "stepState": open.map(|s| match s.state {
                    StepState::Pending => "pending",
                    StepState::Working => "working",
                    _ => "paused",
                }),
                "taskState": item.task.map(|t| match t {
                    TaskState::Working => "working",
                    TaskState::Ready => "ready",
                }),
            }
        }))
    }

    /// The step `complete` / `mark` names: the reference's, else the open one, else the latest
    /// completed one.
    fn step_for(&self, index: usize, work_ref: Option<&str>) -> Result<usize, Answer> {
        let item = &self.items[index];
        if item.task.is_none() && item.steps.is_empty() {
            return Err(refuse(409, "NO_PHOTOGRAPHY_TASK"));
        }
        if let Some(work_ref) = work_ref {
            return item
                .steps
                .iter()
                .position(|s| s.work_ref == work_ref)
                .ok_or_else(|| refuse(409, "PHOTOGRAPHY_REF_MISMATCH"));
        }
        item.open_step()
            .or_else(|| item.steps.len().checked_sub(1))
            .ok_or_else(|| refuse(409, "NO_PHOTOGRAPHY_TASK"))
    }

    fn complete(&mut self, body: Option<&Json>) -> Answer {
        let body = body.cloned().unwrap_or(Json::Null);
        let worker = body.get("workerId").and_then(Json::as_str).unwrap_or("");
        if !self.worker_known(worker) {
            return refuse(404, "WORKER_NOT_FOUND");
        }
        let index = match self.resolve(body.get("item").unwrap_or(&Json::Null)) {
            Ok(index) => index,
            Err(answer) => return answer,
        };
        let work_ref = body.get("photographyRef").and_then(Json::as_str);
        let step = match self.step_for(index, work_ref) {
            Ok(step) => step,
            Err(answer) => return answer,
        };
        let mark = body
            .get("markTimeInaccurate")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        let item = &mut self.items[index];
        let already = item.steps[step].state == StepState::Done;
        item.steps[step].state = StepState::Done;
        if mark {
            item.steps[step].marked = true;
        }
        if !already && !item.other_open_step {
            item.task = Some(TaskState::Ready);
        }
        let done_ref = item.steps[step].work_ref.clone();
        let answer = json!({
            "result": if already { "already_completed" } else { "completed" },
            "itemId": item.id,
            "photographyRef": done_ref,
            "timeMarkedInaccurate": item.steps[step].marked,
            "task": {"state": match item.task { Some(TaskState::Ready) => "ready", _ => "working" }},
        });
        for activity in self.activity.values_mut() {
            let on_step = activity
                .current
                .as_ref()
                .and_then(|c| c.get("photographyRef"))
                .and_then(Json::as_str)
                == Some(done_ref.as_str());
            if on_step {
                activity.current = None;
                activity.ended = Some(json!({"reason": "completed", "at": AT}));
            }
        }
        ok(answer)
    }

    fn mark(&mut self, body: Option<&Json>) -> Answer {
        let body = body.cloned().unwrap_or(Json::Null);
        let worker = body.get("workerId").and_then(Json::as_str).unwrap_or("");
        if !self.worker_known(worker) {
            return refuse(404, "WORKER_NOT_FOUND");
        }
        let index = match self.resolve(body.get("item").unwrap_or(&Json::Null)) {
            Ok(index) => index,
            Err(answer) => return answer,
        };
        let step = match self.step_for(index, body.get("photographyRef").and_then(Json::as_str)) {
            Ok(step) => step,
            Err(answer) => return answer,
        };
        let item = &mut self.items[index];
        let step = &mut item.steps[step];
        if !step.worked {
            return refuse(409, "NO_RECORDED_TIME");
        }
        let already = step.marked;
        step.marked = true;
        ok(json!({
            "result": if already { "already_marked" } else { "marked" },
            "itemId": item.id,
            "photographyRef": step.work_ref,
        }))
    }

    /// Contract §5.1: exactly one of `sku`, `articleNumber`, `q`; 3…128 characters; prefix,
    /// ignoring case; exact first, then by length, then alphabetical; at most 10.
    fn search(&self, query: Option<&str>) -> Answer {
        let given: Vec<(&str, String)> = ["sku", "articleNumber", "q"]
            .into_iter()
            .filter_map(|k| query_value(query, k).map(|v| (k, v.trim().to_owned())))
            .collect();
        let [(field, value)] = given.as_slice() else {
            return refuse(422, "INVALID_REQUEST");
        };
        if !(3..=128).contains(&value.chars().count()) {
            return refuse(422, "INVALID_REQUEST");
        }
        let needle = value.to_ascii_lowercase();
        let mut hits: Vec<(&Item, &str)> = self
            .items
            .iter()
            .filter_map(|item| {
                let candidates: Vec<&str> = match *field {
                    "sku" => vec![&item.sku],
                    "articleNumber" => vec![&item.article],
                    _ => vec![&item.sku, &item.article],
                };
                candidates
                    .into_iter()
                    .find(|c| c.to_ascii_lowercase().starts_with(&needle))
                    .map(|c| (item, c))
            })
            .collect();
        hits.sort_by(|(_, a), (_, b)| {
            (*a != value.as_str(), a.len(), *a).cmp(&(*b != value.as_str(), b.len(), *b))
        });
        let truncated = hits.len() > 10;
        let items: Vec<Json> = hits.iter().take(10).map(|(item, _)| item.json()).collect();
        ok(json!({"items": items, "truncated": truncated}))
    }
}

pub struct FakeManager {
    calls: Mutex<Vec<FakeCall>>,
    scripts: Mutex<HashMap<String, VecDeque<FakeAnswer>>>,
    model: Mutex<Model>,
}

impl Default for FakeManager {
    fn default() -> Self {
        Self {
            calls: Mutex::new(vec![]),
            scripts: Mutex::new(HashMap::new()),
            model: Mutex::new(Model::default()),
        }
    }
}

impl FakeManager {
    /// Queues answers for `route` (the path, e.g. `/api/v1/photography/workers`), used before the
    /// model, first in first out.
    pub fn script(&self, route: &str, answers: Vec<FakeAnswer>) {
        self.scripts
            .lock()
            .unwrap()
            .entry(route.into())
            .or_default()
            .extend(answers);
    }
    /// Every call received, in order.
    pub fn calls(&self) -> Vec<FakeCall> {
        self.calls.lock().unwrap().clone()
    }
    /// The calls to one route (path).
    pub fn calls_to(&self, route: &str) -> Vec<FakeCall> {
        self.calls()
            .into_iter()
            .filter(|c| c.path == route)
            .collect()
    }
    /// A change made "in Manager": the worker's current activity becomes task work on `sku`, or
    /// nothing (no `ended`).
    pub fn set_current(&self, worker: &str, sku: Option<&str>) {
        let mut model = self.model.lock().unwrap();
        let current = sku.and_then(|sku| {
            model.items.iter().find(|i| i.sku == sku).map(|i| {
                json!({
                    "kind": "photography_task",
                    "itemId": i.id,
                    "item": {"sku": i.sku, "articleNumber": i.article},
                    "photographyRef": i.open_step().map(|s| i.steps[s].work_ref.clone()),
                    "pauseReasonId": null,
                    "since": AT,
                    "sessionRef": null,
                })
            })
        });
        model.activity.entry(worker.into()).or_default().current = current;
    }
    /// The worker's activity stops on Manager's side with `reason` (`connection_lost`,
    /// `changed_in_manager`, `completed`).
    pub fn end(&self, worker: &str, reason: &str) {
        let mut model = self.model.lock().unwrap();
        model.pause_current(worker);
        let activity = model.activity.entry(worker.into()).or_default();
        activity.current = None;
        activity.ended = Some(json!({"reason": reason, "at": AT}));
    }
    /// The worker's ActivityState as Manager holds it (contract §6.2's shape).
    pub fn activity(&self, worker: &str) -> Json {
        self.model.lock().unwrap().state_json(worker)
    }

    fn model_answer(&self, call: &FakeCall, key_ok: bool) -> Answer {
        let Some(route) = call.path.strip_prefix("/api/v1/") else {
            // Wake routes and images answer only from the script.
            return Err(NetError::Connect);
        };
        if !key_ok {
            return Ok((401, json!({"ok": false, "error": "Unauthorized."})));
        }
        let mut model = self.model.lock().unwrap();
        let segments: Vec<&str> = route.split('/').collect();
        let query = call.query.as_deref();
        match (call.method.as_str(), segments.as_slice()) {
            ("GET", ["photography", "workers"]) => ok(json!({
                "workers": model.workers.iter().map(|(id, name)| json!({"workerId": id, "username": name})).collect::<Vec<_>>()
            })),
            ("GET", ["photography", "pause-reasons"]) => match query_value(query, "workerId") {
                Some(worker) if !model.worker_known(&worker) => refuse(404, "WORKER_NOT_FOUND"),
                _ => ok(json!({"pauseReasons": [
                    {"pauseReasonId": REASON, "name": REASON_NAME, "requiresDescription": false, "imageUrl": null}
                ]})),
            },
            ("PUT", ["photography", "workers", worker, "activity"]) => {
                model.put_activity(worker, call.body.as_ref())
            }
            ("GET", ["photography", "workers", worker, "activity"]) => {
                if model.worker_known(worker) {
                    ok(json!({"activity": model.state_json(worker)}))
                } else {
                    refuse(404, "WORKER_NOT_FOUND")
                }
            }
            ("GET", ["photography", "items", "status"]) => model.item_status(query),
            ("POST", ["photography", "items", "complete"]) => model.complete(call.body.as_ref()),
            ("POST", ["photography", "items", "mark-time-inaccurate"]) => {
                model.mark(call.body.as_ref())
            }
            ("GET", ["session-manager", "items", "search"]) => model.search(query),
            _ => Ok((404, json!({"detail": "Not Found"}))),
        }
    }
}

impl ManagerHttp for FakeManager {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        let (host, path, query) = split_url(&req.url).ok_or(NetError::Other)?;
        let header = |name: &str| {
            req.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.clone())
        };
        let key = header("X-API-KEY");
        let call = FakeCall {
            method: req.method.clone(),
            host,
            path,
            query,
            activity_header: header("X-Beyo-Activity"),
            key_sent: key.is_some(),
            body: req
                .body
                .as_ref()
                .and_then(|b| serde_json::from_slice(b).ok()),
        };
        self.calls.lock().unwrap().push(call.clone());
        let scripted = self
            .scripts
            .lock()
            .unwrap()
            .get_mut(&call.path)
            .and_then(VecDeque::pop_front);
        if let Some(answer) = scripted {
            return match answer {
                FakeAnswer::Reply(status, body) => Ok(HttpReply {
                    status,
                    body: body.to_string().into_bytes(),
                }),
                FakeAnswer::Raw(status, body) => Ok(HttpReply { status, body }),
                FakeAnswer::Hang => Err(NetError::Timeout),
                FakeAnswer::Refuse => Err(NetError::Connect),
            };
        }
        let (status, body) = self.model_answer(&call, key.as_deref() == Some(MANAGER_KEY))?;
        Ok(HttpReply {
            status,
            body: body.to_string().into_bytes(),
        })
    }
}
