//! KV (`master_plan_corrections.md` §5 KV, §4.25; book 11 "Instant actions, one standard" rule 7;
//! CR28·U3): the views of every session that is not published, kept ready on the Mac.
//!
//! - **KV1 What is kept.** Per kept session four parts — `Session` (`session_get`'s view),
//!   `Template` (`template_session_view`'s, with the examples' paths), `Drawings`
//!   (`illustrations_list`'s; absent without an illustrator) and `Phone` (the phone's serialized
//!   session and its `holds_until`) — each with the revision it was read at and a `fresh` flag; and
//!   the phone's open-sessions pages. Views only: paths, numbers and text, never image bytes.
//! - **KV2 Filled at start.** [`start`] runs the thread `kept-views`: every kept-eligible session
//!   (newest created first, the Unassigned last) is built one at a time with the commands' own
//!   builders, inside `timing::scope("kept")`; `kept.ready sessions=<n> ms=<n>` once, when the queue
//!   first empties.
//! - **KV3 Kept current.** [`KeptViews`] observes the App's event hub and only marks parts stale
//!   and queues sessions (it never touches the store: an event may be emitted by a thread that
//!   holds the connection). A build stores its result only when no event made that part stale
//!   again meanwhile (a generation per part), with the revision read before it.
//! - **KV4 Served.** A part is served iff it is fresh, its revision is the session's revision now,
//!   and (Template) its `incoming` is empty / (Phone) its `holds_until` is `None`. Otherwise the
//!   read is built from the store as before and offered back as the part's fresh value.
//! - **KV6.** Only the serve points read this set; no action, save, publish or export does.
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use psm_core::{
    Error, Result,
    domain::{
        composition::Shape,
        session::{ListFilter, SessionStatus, SessionView},
        template::TemplateView,
    },
    events::AppEvent,
    ports::{events::EventSink, store::Store},
    services::{
        phone_view::{ViewBuild, phone_view_build},
        sessions::SessionsService,
        template_placement,
    },
};
use psm_infra::sqlite::timing;
use psm_research::illustrator::api::IllustrationsView;

use crate::{AppHandles, EventHub, session_actions::SessionsPage};

/// The Unassigned session (always kept: it exists and is never published).
const UNASSIGNED: i64 = 1;
/// The page the phone's Sessions screen opens on; built at start with the sessions (KV2).
const FIRST_PAGE: u32 = 1;

/// The phone's part: its serialized session and how long what it shows on the way stays so.
#[derive(Clone)]
struct PhonePart {
    session: serde_json::Value,
    holds_until: Option<i64>,
}

/// The session's part: `session_get`'s view and the dimensions still to take (10I MC-MT20).
#[derive(Clone)]
pub(crate) struct SessionPart {
    pub view: SessionView,
    pub dimensions_to_take: Vec<String>,
}

/// One part of one session (KV1).
struct Part<T> {
    value: Option<T>,
    rev: u64,
    fresh: bool,
    /// Raised each time an event makes the part stale; a build started before it is not stored.
    generation: u64,
}

impl<T> Default for Part<T> {
    fn default() -> Self {
        Self {
            value: None,
            rev: 0,
            fresh: false,
            generation: 0,
        }
    }
}

impl<T: Clone> Part<T> {
    fn stale(&mut self) {
        self.fresh = false;
        self.generation += 1;
    }
    /// KV4: the value when fresh at `rev` (and `servable` says it may be served).
    fn serve(&self, rev: u64, servable: impl FnOnce(&T) -> bool) -> Option<T> {
        match &self.value {
            Some(value) if self.fresh && self.rev == rev && servable(value) => Some(value.clone()),
            _ => None,
        }
    }
    /// A fresh part whose revision is behind the session's: an event raised the revision before
    /// its observer ran, or the counter was carried from another App (a rebuild). Rebuilt.
    fn behind(&self, rev: u64) -> bool {
        self.fresh && self.rev != rev
    }
    fn offer(&mut self, ticket: u64, rev: u64, value: T) -> bool {
        if self.generation != ticket {
            return false;
        }
        self.value = Some(value);
        self.rev = rev;
        self.fresh = true;
        true
    }
}

#[derive(Default)]
struct Entry {
    session: Part<SessionPart>,
    template: Part<TemplateView>,
    drawings: Part<IllustrationsView>,
    phone: Part<PhonePart>,
    /// The revision the last activation of this session gave its fresh parts (KV3); a build in
    /// flight across it stores at least this revision (activation changes no part's content).
    advanced: u64,
}

impl Entry {
    fn all_stale(&mut self) {
        self.session.stale();
        self.template.stale();
        self.drawings.stale();
        self.phone.stale();
    }
    fn any_stale(&self) -> bool {
        !(self.session.fresh && self.template.fresh && self.drawings.fresh && self.phone.fresh)
    }
}

/// Which part a build or an offer is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Session,
    Template,
    Drawings,
    Phone,
}

#[derive(Default)]
struct PagePart {
    value: Option<SessionsPage>,
    fresh: bool,
}

#[derive(Default)]
struct State {
    entries: HashMap<i64, Entry>,
    queue: VecDeque<i64>,
    queued: HashSet<i64>,
    pages: BTreeMap<u32, PagePart>,
    pages_generation: u64,
    /// The active session as the hub last announced it (the kept thread reads it at start).
    active: Option<i64>,
    /// A session's build is running on the kept thread.
    busy: bool,
    /// `kept.ready` was written.
    ready: bool,
}

impl State {
    fn enqueue(&mut self, session_id: i64) {
        if self.queued.insert(session_id) {
            self.queue.push_back(session_id);
        }
    }
    fn pages_stale(&mut self) {
        self.pages_generation += 1;
        for page in self.pages.values_mut() {
            page.fresh = false;
        }
    }
    fn pages_pending(&self) -> bool {
        self.pages.values().any(|p| !p.fresh)
    }
    fn idle(&self) -> bool {
        self.ready && self.queue.is_empty() && !self.busy && !self.pages_pending()
    }
}

/// KV1: the kept views of one App (`AppHandles.kept`).
#[derive(Default)]
pub struct KeptViews {
    state: Mutex<State>,
    /// The kept thread waits on it for work; [`wait_idle`] for the end of the work.
    changed: Condvar,
    started: AtomicBool,
    stop: AtomicBool,
    /// The App's hub (its revisions); set when the observer is registered.
    hub: std::sync::OnceLock<Weak<EventHub>>,
}

impl KeptViews {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn of(&self, session_id: i64) -> Option<u64> {
        self.hub
            .get()
            .and_then(Weak::upgrade)
            .map(|hub| hub.revisions().of(session_id))
    }

    fn started(&self) -> bool {
        self.started.load(Ordering::SeqCst)
    }

    /// DB4 (b): `true` once `kept.ready` was written (the housekeeping thread's first pass waits
    /// for it).
    pub fn is_ready(&self) -> bool {
        self.state().ready
    }

    /// Registers the observer on `hub` (once per App, at its build).
    pub(crate) fn observe(self: &Arc<Self>, hub: &Arc<EventHub>) {
        let _ = self.hub.set(Arc::downgrade(hub));
        hub.observe(Arc::new(Observer(Arc::downgrade(self))));
    }

    /// Stops the kept thread after its current build (the App's shutdown).
    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.changed.notify_all();
    }

    /// KV5: a template write succeeded: every `Template` and `Phone` part is stale, and every
    /// `Session` part (a set's conditions and guide say which dimensions are to take).
    pub fn templates_changed(&self) {
        if !self.started() {
            return;
        }
        let mut state = self.state();
        let ids: Vec<i64> = state.entries.keys().copied().collect();
        for id in ids {
            if let Some(entry) = state.entries.get_mut(&id) {
                entry.session.stale();
                entry.template.stale();
                entry.phone.stale();
            }
            state.enqueue(id);
        }
        drop(state);
        self.changed.notify_all();
    }

    /// A write succeeded on an item's type, identity (SKU, barcode), title or attribute values
    /// (they send no change message; CR28 review r1 B1-1): every part of that item's kept sessions
    /// is stale (the item shows in the session view and the phone's; the set in use is settled on
    /// read, RU6; the drawings follow the type's guide), and the pages. An entry whose session
    /// view is not kept yet cannot be matched to its item: it is made stale too.
    /// DS11 (10I MC-MT18): first tells the app's own observers (`ItemValuesChanged`), also before
    /// the kept thread runs: an open measuring run chooses its set again.
    pub fn item_changed(&self, item_id: i64) {
        if let Some(hub) = self.hub.get().and_then(Weak::upgrade) {
            hub.emit(AppEvent::ItemValuesChanged { item_id });
        }
        if !self.started() {
            return;
        }
        let mut state = self.state();
        let ids: Vec<i64> = state
            .entries
            .iter()
            .filter(|(_, entry)| {
                entry
                    .session
                    .value
                    .as_ref()
                    .is_none_or(|part| part.view.session.session.item_id == Some(item_id))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            if let Some(entry) = state.entries.get_mut(&id) {
                entry.all_stale();
            }
            state.enqueue(id);
        }
        state.pages_stale();
        drop(state);
        self.changed.notify_all();
    }

    /// A deleted session (A17 announces no change message for it): its entry goes, the pages are
    /// stale.
    pub fn session_deleted(&self, session_id: i64) {
        if !self.started() {
            return;
        }
        let mut state = self.state();
        state.entries.remove(&session_id);
        state.pages_stale();
        drop(state);
        self.changed.notify_all();
    }

    /// KV3: what one event marks.
    fn heard(&self, event: &AppEvent) {
        if !self.started() {
            return;
        }
        let mut state = self.state();
        match event {
            AppEvent::SessionChanged { session_id }
            | AppEvent::PhotoAdded { session_id, .. }
            | AppEvent::PhotoChanged { session_id, .. } => {
                if let Some(entry) = state.entries.get_mut(session_id) {
                    entry.all_stale();
                }
                state.enqueue(*session_id);
                state.pages_stale();
            }
            AppEvent::IllustrationsChanged { session_id } => {
                if let Some(entry) = state.entries.get_mut(session_id) {
                    entry.drawings.stale();
                }
                state.enqueue(*session_id);
            }
            // 10I MC-MT20: values the research or the writer wrote may be dimensions to take.
            AppEvent::ResearchChanged { session_id } => {
                let Some(entry) = state.entries.get_mut(session_id) else {
                    return;
                };
                entry.session.stale();
                entry.phone.stale();
                state.enqueue(*session_id);
            }
            // The guide says which dimensions are required.
            AppEvent::GuideSaved { .. } => {
                let ids: Vec<i64> = state.entries.keys().copied().collect();
                for id in ids {
                    if let Some(entry) = state.entries.get_mut(&id) {
                        entry.session.stale();
                        entry.phone.stale();
                    }
                    state.enqueue(id);
                }
            }
            AppEvent::ActiveSessionChanged { session_id } => {
                let previous = std::mem::replace(&mut state.active, *session_id);
                if let Some(s) = session_id {
                    // CS7 forgets the current shot on every switch: what was built while `s` was
                    // not active is what it shows now. Its fresh parts take its new revision.
                    let rev = self.of(*s);
                    if let (Some(entry), Some(rev)) = (state.entries.get_mut(s), rev) {
                        entry.advanced = entry.advanced.max(rev);
                        for (fresh, part_rev) in [
                            (entry.session.fresh, &mut entry.session.rev),
                            (entry.template.fresh, &mut entry.template.rev),
                            (entry.drawings.fresh, &mut entry.drawings.rev),
                            (entry.phone.fresh, &mut entry.phone.rev),
                        ] {
                            if fresh {
                                *part_rev = rev;
                            }
                        }
                    } else {
                        state.enqueue(*s);
                    }
                    // A session started meanwhile joins the open-sessions pages.
                    state.pages_stale();
                }
                // The previously active session showed its current shot: those parts are stale
                // (also when the same session is announced again).
                if let Some(p) = previous {
                    if let Some(entry) = state.entries.get_mut(&p) {
                        entry.template.stale();
                        entry.phone.stale();
                    }
                    state.enqueue(p);
                }
            }
            _ => return,
        }
        drop(state);
        self.changed.notify_all();
    }

    /// The generation of a part now (a build's ticket); `None` when the session is not kept.
    fn ticket(&self, session_id: i64, which: Which) -> Option<u64> {
        if !self.started() {
            return None;
        }
        let state = self.state();
        let entry = state.entries.get(&session_id)?;
        Some(match which {
            Which::Session => entry.session.generation,
            Which::Template => entry.template.generation,
            Which::Drawings => entry.drawings.generation,
            Which::Phone => entry.phone.generation,
        })
    }

    /// Serves `which` of `session_id` (KV4), or marks a part that is behind stale.
    fn served<T: Clone>(
        &self,
        session_id: i64,
        rev: u64,
        part: impl Fn(&mut Entry) -> &mut Part<T>,
        servable: impl FnOnce(&T) -> bool,
    ) -> Option<T> {
        if !self.started() {
            return None;
        }
        let mut state = self.state();
        let entry = state.entries.get_mut(&session_id)?;
        let p = part(entry);
        if let Some(value) = p.serve(rev, servable) {
            return Some(value);
        }
        if p.behind(rev) {
            p.stale();
            state.enqueue(session_id);
            drop(state);
            self.changed.notify_all();
        }
        None
    }

    fn offer<T: Clone>(
        &self,
        session_id: i64,
        ticket: Option<u64>,
        rev: u64,
        part: impl Fn(&mut Entry) -> &mut Part<T>,
        value: T,
    ) -> bool {
        let Some(ticket) = ticket else {
            return false;
        };
        let mut state = self.state();
        let Some(entry) = state.entries.get_mut(&session_id) else {
            return false;
        };
        let rev = rev.max(entry.advanced);
        part(entry).offer(ticket, rev, value)
    }

    /// Offers a session part. 10I MC-MT20: when the dimensions to take are other ones than the part
    /// held before, the screens are told as of any change of the session (a value's write sends
    /// them no message of its own); the build that follows finds the same ones and is silent.
    fn offer_session(
        &self,
        session_id: i64,
        ticket: Option<u64>,
        rev: u64,
        part: SessionPart,
    ) -> bool {
        let now = part.dimensions_to_take.clone();
        let before = self
            .state()
            .entries
            .get(&session_id)
            .and_then(|entry| entry.session.value.as_ref())
            .map(|held| held.dimensions_to_take.clone());
        let stored = self.offer(session_id, ticket, rev, |e| &mut e.session, part);
        if stored
            && before.is_some_and(|before| before != now)
            && let Some(hub) = self.hub.get().and_then(Weak::upgrade)
        {
            hub.emit(AppEvent::SessionChanged { session_id });
        }
        stored
    }

    /// KV4: the session's view at `rev`, when kept fresh at it.
    pub fn session(&self, session_id: i64, rev: u64) -> Option<SessionView> {
        self.session_part(session_id, rev).map(|part| part.view)
    }
    fn session_part(&self, session_id: i64, rev: u64) -> Option<SessionPart> {
        self.served(session_id, rev, |e| &mut e.session, |_| true)
    }
    /// KV4: the template view at `rev`, when kept fresh at it and nothing is on its way.
    pub fn template(&self, session_id: i64, rev: u64) -> Option<TemplateView> {
        self.served(
            session_id,
            rev,
            |e| &mut e.template,
            |v| v.incoming.is_empty(),
        )
    }
    /// KV4: the drawings list at `rev`, when kept fresh at it.
    pub fn drawings(&self, session_id: i64, rev: u64) -> Option<IllustrationsView> {
        self.served(session_id, rev, |e| &mut e.drawings, |_| true)
    }
    /// KV4: the phone's serialized session at `rev`, when kept fresh at it and it holds nothing
    /// that ends by time (SA3 (b)).
    pub fn phone(&self, session_id: i64, rev: u64) -> Option<serde_json::Value> {
        self.served(
            session_id,
            rev,
            |e| &mut e.phone,
            |p| p.holds_until.is_none(),
        )
        .map(|p| p.session)
    }
    /// KV4: the phone's open-sessions page, when kept fresh.
    pub fn page(&self, page: u32) -> Option<SessionsPage> {
        if !self.started() {
            return None;
        }
        let state = self.state();
        let part = state.pages.get(&page)?;
        part.value.clone().filter(|_| part.fresh)
    }
    fn page_ticket(&self) -> Option<u64> {
        self.started().then(|| self.state().pages_generation)
    }
    fn offer_page(&self, page: u32, ticket: Option<u64>, value: SessionsPage) {
        let Some(ticket) = ticket else {
            return;
        };
        let mut state = self.state();
        if state.pages_generation == ticket {
            state.pages.insert(
                page,
                PagePart {
                    value: Some(value),
                    fresh: true,
                },
            );
        }
    }
}

/// KV3: the hub's observer (a weak reference: the hub never keeps the set alive).
struct Observer(Weak<KeptViews>);
impl EventSink for Observer {
    fn emit(&self, event: AppEvent) {
        if let Some(kept) = self.0.upgrade() {
            kept.heard(&event);
        }
    }
}

// ---- the builders (the commands' own; KV2 "with the same builders as the commands") ----

/// `session_get`'s view (OW1: one acquisition).
pub(crate) fn build_session(h: &AppHandles, session_id: i64) -> Result<SessionPart> {
    Ok(SessionPart {
        view: SessionsService::new(h.store.as_ref(), h.clock.as_ref())
            .with_commerce(h.commerce.as_deref())
            .view(session_id)?,
        dimensions_to_take: crate::session_actions::dimensions_to_take(h, session_id)?,
    })
}

/// `template_session_view`'s view, with its examples' paths.
pub(crate) fn build_template(h: &AppHandles, session_id: i64) -> Result<TemplateView> {
    let mut view = template_placement::session_view_with_current(
        h.store.as_ref(),
        h.camera_runtime.current_shots().as_ref(),
        h.clock.now_ms(),
        session_id,
    )?;
    if let Some(template_id) = view.template_id {
        for c in &mut view.containers {
            c.example_path = c.example_file.as_ref().map(|file| {
                h.paths
                    .root
                    .join("templates")
                    .join(template_id.to_string())
                    .join(file)
                    .to_string_lossy()
                    .into_owned()
            });
        }
    }
    Ok(view)
}

/// `illustrations_list`'s list.
pub(crate) fn build_drawings(h: &AppHandles, session_id: i64) -> Result<IllustrationsView> {
    h.illustrator
        .as_ref()
        .ok_or_else(|| Error::InvalidData("research_unavailable".into()))?
        .list(session_id)
}

/// The phone's `default_shape` setting (PH6c).
pub(crate) fn default_shape(h: &AppHandles) -> Shape {
    Shape::parse(&h.settings.default_shape).unwrap_or(Shape::Square)
}

/// The phone's view of `session_id` (`phone_view_build`), with the dimensions still to take.
pub(crate) fn phone_view(h: &AppHandles, session_id: Option<i64>, now: i64) -> Result<ViewBuild> {
    let mut built = phone_view_build(
        h.store.as_ref(),
        h.camera_runtime.current_shots().as_ref(),
        default_shape(h),
        session_id,
        now,
    )?;
    if let Some(session) = &mut built.view.session {
        session.dimensions_to_take = crate::session_actions::dimensions_to_take(h, session.id)?;
    }
    Ok(built)
}

/// [`phone_view`] of `session_id`, serialized.
fn build_phone(h: &AppHandles, session_id: i64) -> Result<PhonePart> {
    let built = phone_view(h, Some(session_id), h.clock.now_ms())?;
    Ok(PhonePart {
        session: serde_json::to_value(&built.view.session)
            .map_err(|e| Error::InvalidData(e.to_string()))?,
        holds_until: built.holds_until,
    })
}

// ---- the serve points' helpers (KV4) ----

/// `session_get`: kept, else built and offered. The `bool` says it was kept.
pub(crate) fn session_view(h: &AppHandles, session_id: i64) -> Result<(SessionPart, u64, bool)> {
    let rev = h.revisions().of(session_id);
    if let Some(part) = h.kept.session_part(session_id, rev) {
        return Ok((part, rev, true));
    }
    let ticket = h.kept.ticket(session_id, Which::Session);
    let rev = h.revisions().of(session_id);
    let part = build_session(h, session_id)?;
    h.kept.offer_session(session_id, ticket, rev, part.clone());
    Ok((part, rev, false))
}

/// `template_session_view`: kept, else built and offered.
pub(crate) fn template_view(h: &AppHandles, session_id: i64) -> Result<(TemplateView, u64, bool)> {
    let rev = h.revisions().of(session_id);
    if let Some(view) = h.kept.template(session_id, rev) {
        return Ok((view, rev, true));
    }
    let ticket = h.kept.ticket(session_id, Which::Template);
    let rev = h.revisions().of(session_id);
    let view = build_template(h, session_id)?;
    h.kept
        .offer(session_id, ticket, rev, |e| &mut e.template, view.clone());
    Ok((view, rev, false))
}

/// `illustrations_list`: kept, else built and offered.
pub(crate) fn drawings(h: &AppHandles, session_id: i64) -> Result<(IllustrationsView, bool)> {
    let rev = h.revisions().of(session_id);
    if let Some(view) = h.kept.drawings(session_id, rev) {
        return Ok((view, true));
    }
    let ticket = h.kept.ticket(session_id, Which::Drawings);
    let rev = h.revisions().of(session_id);
    let view = build_drawings(h, session_id)?;
    h.kept
        .offer(session_id, ticket, rev, |e| &mut e.drawings, view.clone());
    Ok((view, false))
}

/// The phone's `session_at` for the active `session_id` read at `rev`: the kept view, if served.
pub(crate) fn phone_served(h: &AppHandles, session_id: i64, rev: u64) -> Option<serde_json::Value> {
    h.kept.phone(session_id, rev)
}

/// The phone's ticket for a build of `session_id`'s view (taken before the build).
pub(crate) fn phone_ticket(h: &AppHandles, session_id: i64) -> Option<u64> {
    h.kept.ticket(session_id, Which::Phone)
}

/// A phone view built from the store at `rev`, offered as the session's fresh part.
pub(crate) fn phone_offer(
    h: &AppHandles,
    session_id: i64,
    ticket: Option<u64>,
    rev: u64,
    session: serde_json::Value,
    holds_until: Option<i64>,
) {
    h.kept.offer(
        session_id,
        ticket,
        rev,
        |e| &mut e.phone,
        PhonePart {
            session,
            holds_until,
        },
    );
}

/// `GET /sessions?page=`: kept, else built (`session_actions::open_sessions`) and offered.
pub(crate) fn open_sessions(h: &AppHandles, page: u32) -> Result<(SessionsPage, bool)> {
    let page = page.max(1);
    if let Some(kept) = h.kept.page(page) {
        return Ok((kept, true));
    }
    let ticket = h.kept.page_ticket();
    let built = crate::session_actions::open_sessions(h, page)?;
    h.kept.offer_page(page, ticket, built.clone());
    Ok((built, false))
}

// ---- KV2: the kept thread ----

/// Whether `session_id` is kept: it exists and is not published (the Unassigned always).
fn eligible(h: &AppHandles, session_id: i64) -> Result<bool> {
    if session_id == UNASSIGNED {
        return Ok(true);
    }
    Ok(SessionsService::new(h.store.as_ref(), h.clock.as_ref())
        .with_remote(h.remote.as_ref())
        .row(session_id)?
        .is_some_and(|row| row.status != SessionStatus::Published))
}

/// Builds the stale parts of one session (each under its own ticket), or removes its entry when
/// the session is gone or published.
fn rebuild(h: &AppHandles, session_id: i64) {
    let kept = &h.kept;
    match eligible(h, session_id) {
        Ok(true) => {}
        Ok(false) | Err(Error::NotFound(_)) => {
            let mut state = kept.state();
            if state.entries.remove(&session_id).is_some() {
                state.pages_stale();
            }
            return;
        }
        Err(error) => {
            tracing::warn!(target: "psm::views", %error, "kept.build_failed session={session_id}");
            return;
        }
    }
    let stale: Vec<Which> = {
        let mut state = kept.state();
        let entry = state.entries.entry(session_id).or_default();
        [
            (entry.session.fresh, Which::Session),
            (entry.template.fresh, Which::Template),
            (entry.drawings.fresh, Which::Drawings),
            (entry.phone.fresh, Which::Phone),
        ]
        .into_iter()
        .filter(|(fresh, _)| !fresh)
        .map(|(_, which)| which)
        .collect()
    };
    let mut again = false;
    for which in stale {
        let ticket = kept.ticket(session_id, which);
        // SY1's reading rule: the revision read before the build.
        let rev = h.revisions().of(session_id);
        let stored = match which {
            Which::Session => build_session(h, session_id)
                .map(|part| kept.offer_session(session_id, ticket, rev, part)),
            Which::Template => build_template(h, session_id)
                .map(|v| kept.offer(session_id, ticket, rev, |e| &mut e.template, v)),
            Which::Drawings => {
                if h.illustrator.is_none() {
                    // Absent without an illustrator: nothing to build, never served.
                    let mut state = kept.state();
                    if let Some(entry) = state.entries.get_mut(&session_id) {
                        entry.drawings.fresh = true;
                        entry.drawings.value = None;
                    }
                    Ok(true)
                } else {
                    build_drawings(h, session_id)
                        .map(|v| kept.offer(session_id, ticket, rev, |e| &mut e.drawings, v))
                }
            }
            Which::Phone => build_phone(h, session_id)
                .map(|v| kept.offer(session_id, ticket, rev, |e| &mut e.phone, v)),
        };
        match stored {
            Ok(true) => {}
            // An event made the part stale during the build: built again.
            Ok(false) => again = true,
            Err(Error::NotFound(_)) => {
                kept.state().entries.remove(&session_id);
                return;
            }
            Err(error) => {
                tracing::warn!(target: "psm::views", %error, "kept.build_failed session={session_id} part={which:?}");
            }
        }
    }
    if again {
        let mut state = kept.state();
        if state.entries.get(&session_id).is_some_and(Entry::any_stale) {
            state.enqueue(session_id);
        }
    }
}

/// Rebuilds every stale page (after the sessions in the queue).
fn rebuild_pages(h: &AppHandles) {
    let pages: Vec<u32> = {
        let state = h.kept.state();
        state
            .pages
            .iter()
            .filter(|(_, p)| !p.fresh)
            .map(|(n, _)| *n)
            .collect()
    };
    for page in pages {
        let ticket = h.kept.page_ticket();
        match crate::session_actions::open_sessions(h, page) {
            Ok(built) => h.kept.offer_page(page, ticket, built),
            Err(error) => {
                tracing::warn!(target: "psm::views", %error, "kept.build_failed page={page}");
                // Not built: dropped, so the next ask builds it from the store.
                h.kept.state().pages.remove(&page);
            }
        }
    }
}

/// The start's queue: every kept-eligible session, newest created first, the Unassigned last.
fn startup_queue(h: &AppHandles) -> Result<(Option<i64>, Vec<i64>)> {
    let active = h.store.active_session_id()?;
    let list = SessionsService::new(h.store.as_ref(), h.clock.as_ref())
        .with_remote(h.remote.as_ref())
        .list(ListFilter::Open, None)?;
    let mut ids: Vec<i64> = list
        .groups
        .into_iter()
        .flat_map(|g| g.rows)
        .map(|r| r.id)
        .collect();
    ids.push(UNASSIGNED);
    Ok((active, ids))
}

fn run(h: AppHandles) {
    let kept = h.kept.clone();
    let started = Instant::now();
    match startup_queue(&h) {
        Ok((active, ids)) => {
            let mut state = kept.state();
            state.active = active;
            for id in ids {
                state.enqueue(id);
            }
            state.pages.entry(FIRST_PAGE).or_default();
        }
        Err(error) => tracing::warn!(target: "psm::views", %error, "kept.start_failed"),
    }
    loop {
        let next = {
            let mut state = kept.state();
            loop {
                if kept.stop.load(Ordering::SeqCst) {
                    return;
                }
                if let Some(id) = state.queue.pop_front() {
                    state.queued.remove(&id);
                    state.busy = true;
                    break Some(id);
                }
                if state.pages_pending() {
                    state.busy = true;
                    break None;
                }
                if !state.ready {
                    state.ready = true;
                    tracing::info!(
                        target: "psm::views",
                        "kept.ready sessions={} ms={}",
                        state.entries.len(),
                        started.elapsed().as_millis()
                    );
                }
                kept.changed.notify_all();
                state = kept
                    .changed
                    .wait_timeout(state, Duration::from_millis(500))
                    .map(|(s, _)| s)
                    .unwrap_or_else(|e| e.into_inner().0);
            }
        };
        match next {
            Some(id) => rebuild(&h, id),
            None => rebuild_pages(&h),
        }
        kept.state().busy = false;
        kept.changed.notify_all();
    }
}

/// KV2: starts the kept thread `kept-views` (once per App).
pub fn start(h: &AppHandles) {
    if h.kept.started.swap(true, Ordering::SeqCst) {
        return;
    }
    let handles = h.clone();
    let spawned = thread::Builder::new()
        .name("kept-views".into())
        .spawn(move || timing::scope("kept", || run(handles)));
    if let Err(error) = spawned {
        tracing::warn!(target: "psm::views", %error, "kept.start_failed");
        h.kept.started.store(false, Ordering::SeqCst);
    }
}

/// For tests: waits until the kept thread has nothing left to build (`true`), or `timeout`.
pub fn wait_idle(h: &AppHandles, timeout: Duration) -> bool {
    let end = Instant::now() + timeout;
    let kept = &h.kept;
    let mut state = kept.state();
    loop {
        if state.idle() {
            return true;
        }
        let now = Instant::now();
        if now >= end {
            return false;
        }
        state = kept
            .changed
            .wait_timeout(state, end - now)
            .map(|(s, _)| s)
            .unwrap_or_else(|e| e.into_inner().0);
    }
}
