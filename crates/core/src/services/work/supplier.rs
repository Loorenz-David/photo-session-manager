//! The item supplier's search (book 09D §5; MC-MG14 §4; MC-MG15; master plan §4.6, §5 WJ, D11).
//!
//! One search at a time is kept: the last query asked, its answer and (MG6·U2) the images fetched
//! for it, in memory only. A search is a photographer's call (`user`) that may wake a sleeping
//! Manager: it joins the one wake flow (`Joiner::Search(query)`) and answers `Waking` at once; it
//! is still waiting while its query is the last one asked and the dialog has not stopped it. After
//! `READY` the lane re-sends it (the same query, up to 3 more times 3 s apart while asleep), keeps
//! its answer and says `work_search_ready`; the dialog asks again and gets the kept answer with no
//! new call. The answer handed out never holds an address of the supplier (no preview
//! URL): only whether there is one (MC-MG14 §4).
use super::{
    WorkService,
    wake::{Joiner, RESEND_EVERY, RESENDS},
};
use crate::{
    Result,
    domain::work::*,
    events::AppEvent,
    mechanisms::work::{data_url, proposed_type, search_text},
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// One hit as the window (and the phone) sees it: never an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierHitView {
    pub supplier_id: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub category: Option<String>,
    pub has_preview: bool,
    /// The shop's product type equal to `category` (trimmed, ignoring case), if any (MC-MG14 §3).
    pub proposed_type: Option<String>,
}

/// `items_search_supplier`'s answer (master plan §4.6 `SupplierSearchDto.state`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupplierSearch {
    Hits {
        hits: Vec<SupplierHitView>,
        truncated: bool,
    },
    /// Manager sleeps; the search waits in the wake flow (`work_search_ready` follows).
    Waking { phase: Option<WakePhase> },
    /// Configured, but Manager did not answer with hits (09D §5 "Manager unavailable").
    Unavailable,
    /// No key stored (09D §5: the group is absent).
    Off,
}

/// The last search asked and what is kept for it (in memory only; dropped with the next query,
/// the dialog's stop and the quit).
#[derive(Debug, Clone)]
pub struct SearchMemory {
    /// The trimmed query.
    pub query: String,
    /// Its answer, once Manager gave one.
    pub page: Option<SupplierPage>,
    /// Manager answered something other than hits, or its wake ended without `READY`.
    pub unavailable: bool,
    /// Waits in the wake flow (MC-MG15 §2).
    pub waiting: bool,
    /// The re-send after `READY`: when, and the re-sends answered asleep so far (MC-MG15 §3).
    pub resend: Option<(Instant, u32)>,
    /// A phone's search waits only until this instant (refreshed by each ask; master plan §11).
    pub until: Option<Instant>,
    /// The shop's product types, read once for this answer's proposals.
    pub types: Option<Vec<String>>,
    /// The images fetched for this answer: (supplier id, which) → `data:` URL (MG6·U2).
    pub images: Vec<((String, ImageKind), String)>,
}

/// Which image of a hit (`items_supplier_image`'s `which`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageKind {
    Preview,
}

impl SearchMemory {
    fn new(query: &str, until: Option<Instant>) -> Self {
        Self {
            query: query.to_owned(),
            page: None,
            unavailable: false,
            waiting: false,
            resend: None,
            until,
            types: None,
            images: Vec::new(),
        }
    }
}

/// How long a phone's search keeps waiting after its last ask (master plan §11).
pub const PHONE_WAIT: Duration = Duration::from_secs(10);

impl WorkService {
    /// Ask whether the supplier holds this exact SKU without joining a wake or changing search memory.
    pub fn holds_sku(&self, sku: &str) -> Option<bool> {
        if !matches!(self.key_stored(), Ok(true)) {
            return None;
        }
        {
            let inner = self.inner();
            if inner.wake.running() {
                return None;
            }
        }
        match self.supplier.find_sku(sku) {
            Ok(held) => Some(held),
            Err(crate::domain::work::WorkError::Refused) => {
                let mut inner = self.inner();
                self.answer_off(&mut inner, OffReason::KeyRefused);
                let _ = self.recompute(&mut inner, None);
                self.settle(inner);
                None
            }
            Err(_) => None,
        }
    }

    /// `items_search_supplier` (09D §5, MC-MG14 §4): the supplier's hits for `text`. Off without
    /// a key; no call below 3 or above 128 characters (trimmed); the kept answer of the same query
    /// with no new call. `types` reads the shop's product types (only when a hit has a category).
    pub fn search(&self, text: &str, types: &dyn Fn() -> Vec<String>) -> Result<SupplierSearch> {
        self.search_held(text, types, None)
    }

    /// The phone's search (master plan §11): as [`Self::search`], but a wait for a sleeping
    /// Manager lasts only [`PHONE_WAIT`] after each ask.
    pub fn search_from_phone(
        &self,
        text: &str,
        types: &dyn Fn() -> Vec<String>,
    ) -> Result<SupplierSearch> {
        self.search_held(text, types, Some(PHONE_WAIT))
    }

    fn search_held(
        &self,
        text: &str,
        types: &dyn Fn() -> Vec<String>,
        hold: Option<Duration>,
    ) -> Result<SupplierSearch> {
        if !self.key_stored()? {
            self.drop_search();
            return Ok(SupplierSearch::Off);
        }
        let Some(query) = search_text(text) else {
            // The box moved on to a text that asks nothing.
            self.drop_search();
            return Ok(SupplierSearch::Hits {
                hits: vec![],
                truncated: false,
            });
        };
        {
            let mut inner = self.inner();
            let until = hold.map(|h| self.clock.mono() + h);
            if let Some(kept) = inner.search.as_mut().filter(|s| s.query == query) {
                if until.is_some() {
                    kept.until = until;
                }
                if let Some(page) = kept.page.clone() {
                    let cached = kept.types.clone();
                    drop(inner);
                    return Ok(self.hits(query, page, cached, types));
                }
                if kept.unavailable {
                    return Ok(SupplierSearch::Unavailable);
                }
                if kept.waiting || kept.resend.is_some() {
                    return Ok(SupplierSearch::Waking {
                        phase: inner.wake.phase,
                    });
                }
            }
            inner.search = Some(SearchMemory::new(query, until));
            // The photographer's call may wake again after a flow that did not end `FAILED`.
            inner.wake.lift();
        }
        let answer = self.supplier.search(query);
        let mut inner = self.inner();
        let ours = inner.search.as_ref().is_some_and(|s| s.query == query);
        let outcome = match answer {
            Ok(page) => {
                inner.wake.lift();
                if !ours {
                    drop(inner);
                    return Ok(self.hits(query, page, None, types));
                }
                if let Some(kept) = inner.search.as_mut() {
                    kept.page = Some(page.clone());
                }
                drop(inner);
                return Ok(self.hits(query, page, None, types));
            }
            Err(WorkError::Asleep) if ours => {
                let may_start = inner.wake.may_start(true);
                let joiner = Joiner::Search(query.to_owned());
                if inner
                    .wake
                    .join(joiner.clone(), may_start, self.clock.mono())
                {
                    if let Some(kept) = inner.search.as_mut() {
                        kept.waiting = true;
                    }
                    SupplierSearch::Waking {
                        phase: inner.wake.phase,
                    }
                } else {
                    // A `FAILED` wake bars it: only Try again wakes (MC-MG15 §4).
                    inner.wake.joiners.retain(|j| *j != joiner);
                    if let Some(kept) = inner.search.as_mut() {
                        kept.unavailable = true;
                    }
                    SupplierSearch::Unavailable
                }
            }
            Err(WorkError::NotConfigured) => SupplierSearch::Off,
            Err(error) => {
                if !matches!(error, WorkError::Asleep) {
                    inner.wake.lift();
                }
                if ours && let Some(kept) = inner.search.as_mut() {
                    kept.unavailable = true;
                }
                if error == WorkError::Refused {
                    // 09D §4: a 401 at any time turns tracking off.
                    self.answer_off(&mut inner, OffReason::KeyRefused);
                    self.recompute(&mut inner, None)?;
                }
                SupplierSearch::Unavailable
            }
        };
        self.settle(inner);
        Ok(outcome)
    }

    /// The hits as handed out, with the proposed item types (the shop's types read once per kept
    /// answer, outside the memory's lock, and only when a hit has a category).
    fn hits(
        &self,
        query: &str,
        page: SupplierPage,
        cached: Option<Vec<String>>,
        types: &dyn Fn() -> Vec<String>,
    ) -> SupplierSearch {
        let wanted = page
            .hits
            .iter()
            .any(|h| h.category.as_deref().is_some_and(|c| !c.trim().is_empty()));
        let known = match cached {
            Some(known) => known,
            None if wanted => {
                let read = types();
                let mut inner = self.inner();
                if let Some(kept) = inner.search.as_mut().filter(|s| s.query == query) {
                    kept.types = Some(read.clone());
                }
                read
            }
            None => vec![],
        };
        SupplierSearch::Hits {
            hits: page
                .hits
                .iter()
                .map(|hit| SupplierHitView {
                    supplier_id: hit.supplier_id.clone(),
                    sku: hit.sku.clone(),
                    barcode: hit.barcode.clone(),
                    category: hit.category.clone(),
                    has_preview: hit.preview.is_some(),
                    proposed_type: proposed_type(hit.category.as_deref(), &known),
                })
                .collect(),
            truncated: page.truncated,
        }
    }

    /// The kept search, its answer and its images are dropped; a wait it had ends at the next
    /// turn of the flow (nobody else waiting → the flow ends `nobody`).
    fn drop_search(&self) {
        let mut inner = self.inner();
        if inner.search.take().is_some() {
            self.settle(inner);
        }
    }

    /// `items_search_supplier_stop`: the dialog closed (MC-MG15 §2, MC-MG14 §4).
    pub fn search_stop(&self) -> Result<()> {
        self.drop_search();
        Ok(())
    }

    /// `items_supplier_image` (MC-MG14 §4): a hit's preview as a `data:` URL, fetched
    /// by the backend (no key, no activity header) and held only in the kept answer's memory;
    /// `None` (and no call) when `query` is not the kept answer's, the hit has no such image, or
    /// the image could not be fetched. Nothing is written to disk.
    pub fn image(
        &self,
        query: &str,
        supplier_id: &str,
        which: ImageKind,
    ) -> Result<Option<String>> {
        let Some(query) = search_text(query) else {
            return Ok(None);
        };
        let key = (supplier_id.to_owned(), which);
        let url = {
            let inner = self.inner();
            let Some(kept) = inner.search.as_ref().filter(|s| s.query == query) else {
                return Ok(None);
            };
            if let Some((_, data)) = kept.images.iter().find(|(k, _)| *k == key) {
                return Ok(Some(data.clone()));
            }
            let hit = kept
                .page
                .as_ref()
                .and_then(|p| p.hits.iter().find(|h| h.supplier_id == supplier_id));
            let url = hit.and_then(|h| match which {
                ImageKind::Preview => h.preview.as_ref().map(|p| p.url.clone()),
            });
            match url {
                Some(url) => url,
                None => return Ok(None),
            }
        };
        let bytes = match self.supplier.preview(&PreviewRef { url }) {
            Ok(bytes) => bytes,
            Err(_) => return Ok(None),
        };
        let data = data_url(&bytes);
        let mut inner = self.inner();
        if let Some(kept) = inner.search.as_mut().filter(|s| s.query == query) {
            kept.images.push((key, data.clone()));
        }
        Ok(Some(data))
    }

    /// The pick's last step (MC-MG14 §3), one transaction: the item's link to the supplier when
    /// it has none (a different one is kept and logged `work.link_kept`) and its barcode when it
    /// has none.
    pub fn link_pick(&self, item_id: i64, supplier_id: &str, barcode: Option<&str>) -> Result<()> {
        let at = self.clock.now_ms();
        if self
            .store
            .link_supplier_item(item_id, supplier_id, barcode, at)?
            .is_some()
        {
            tracing::info!(target: "psm::work", "work.link_kept item_id={item_id}");
        }
        Ok(())
    }

    /// `work_search_ready { query }` (D11).
    pub(super) fn search_ready(&self, query: String) {
        self.events.emit(AppEvent::WorkSearchReady { query });
    }

    /// A phone's search whose last ask is older than [`PHONE_WAIT`] stops waiting.
    pub(super) fn expire_search(inner: &mut super::tracker::Inner, mono: Instant) {
        if let Some(kept) = inner.search.as_mut()
            && kept.waiting
            && kept.until.is_some_and(|until| mono >= until)
        {
            kept.waiting = false;
        }
    }

    /// The flow ended without `READY`: a waiting search becomes unavailable; its query is told.
    pub(super) fn ended_search(inner: &mut super::tracker::Inner) -> Option<String> {
        let kept = inner.search.as_mut().filter(|s| s.waiting)?;
        kept.waiting = false;
        kept.resend = None;
        kept.unavailable = true;
        Some(kept.query.clone())
    }

    /// The search's re-send after `READY` (MC-MG15 §3): its answer is kept and told
    /// (`work_search_ready`); asleep again → up to 3 more times, 3 s apart, then unavailable.
    pub(super) fn search_turn(&self) -> Result<()> {
        let query = {
            let inner = self.inner();
            let mono = self.clock.mono();
            match inner.search.as_ref() {
                Some(kept) if kept.resend.is_some_and(|(at, _)| mono >= at) => kept.query.clone(),
                _ => return Ok(()),
            }
        };
        let answer = self.supplier.search(&query);
        let mut inner = self.inner();
        let mono = self.clock.mono();
        let Some(kept) = inner
            .search
            .as_mut()
            .filter(|s| s.query == query && s.resend.is_some())
        else {
            // The dialog stopped it, or the box moved on, meanwhile.
            return Ok(());
        };
        let sent = kept.resend.map_or(0, |(_, n)| n);
        match answer {
            Err(WorkError::Asleep) if sent < RESENDS => {
                kept.resend = Some((mono + RESEND_EVERY, sent + 1));
                return Ok(());
            }
            Ok(page) => {
                kept.page = Some(page);
                kept.waiting = false;
                kept.resend = None;
                inner.wake.lift();
            }
            Err(error) => {
                kept.waiting = false;
                kept.resend = None;
                kept.unavailable = true;
                if error == WorkError::Refused {
                    self.answer_off(&mut inner, OffReason::KeyRefused);
                    self.recompute(&mut inner, None)?;
                }
            }
        }
        self.settle(inner);
        self.search_ready(query);
        Ok(())
    }
}
