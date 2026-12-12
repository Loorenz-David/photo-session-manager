//! The completion outbox (book 09D §7; MC-MG12, MC-MG13 §3; master plan §4.1, §4.4, §5 TK).
//!
//! The row: `PublishService` freezes the photographer chosen on this Mac into each confirmed
//! publish item ([`PublishWork::frozen_worker`]) and, at the item's success commit, asks
//! [`new_completion`] for the row the store inserts in that same transaction: only when tracking
//! is switched on, a key is stored and a photographer was frozen (MC-MG12 §2).
use super::WorkService;
use crate::{
    Error, Result,
    domain::work::NewCompletion,
    mechanisms::work::item_ref,
    ports::work::{CompletionRow, PublishWork},
};

impl WorkService {
    /// Whether a key is stored, read once with the settings' memory (cleared by every save).
    pub(super) fn key_known(&self, inner: &mut super::tracker::Inner) -> Result<bool> {
        if let Some(key) = self.cached(inner)?.key {
            return Ok(key);
        }
        let key = self.key_stored()?;
        if let Some(cached) = inner.cached.as_mut() {
            cached.key = Some(key);
        }
        Ok(key)
    }
}

impl PublishWork for WorkService {
    /// R-MG8: the photographer chosen on this Mac now (the confirming transaction freezes it).
    fn frozen_worker(&self) -> Option<String> {
        let mut inner = self.inner();
        self.cached(&mut inner).ok()?.settings.current
    }

    /// MC-MG12 §2: the switch is on and a key is stored (whatever Manager last answered). The
    /// key is read at the commit itself, not from memory.
    fn completion_wanted(&self) -> bool {
        let enabled = {
            let mut inner = self.inner();
            self.cached(&mut inner)
                .map(|c| c.settings.enabled)
                .unwrap_or(false)
        };
        enabled && self.key_stored().unwrap_or(false)
    }

    /// MC-MG14 §1 and MC-MG13 §3: the item reference, the stored work reference and whether no
    /// task work on the item was accepted from this Mac, as they are at the commit.
    fn completion_ref(&self, item_id: i64) -> Result<CompletionRow> {
        let session = self
            .store
            .session_for_item(item_id)?
            .ok_or_else(|| Error::NotFound(format!("session of item {item_id}")))?;
        let facts = self
            .store
            .work_facts(session)?
            .ok_or_else(|| Error::NotFound(format!("session {session}")))?;
        let work = self.store.work_item(item_id)?;
        Ok(CompletionRow {
            item: item_ref(
                &facts.sku,
                facts.barcode.as_deref(),
                facts.supplier_id.as_deref(),
            ),
            work_ref: work.as_ref().and_then(|w| w.work_ref.clone()),
            untracked: work.as_ref().is_none_or(|w| w.task_first_at.is_none()),
        })
    }
}

/// MC-MG12 §1–§3: the completion row a publish item's success commit carries, or `None` (no
/// photographer frozen at confirmation, tracking off or no key at the commit).
pub fn new_completion(
    work: &dyn PublishWork,
    frozen_worker: Option<&str>,
    session_id: i64,
    item_id: i64,
) -> Result<Option<NewCompletion>> {
    let Some(worker) = frozen_worker.filter(|w| !w.is_empty()) else {
        return Ok(None);
    };
    if !work.completion_wanted() {
        return Ok(None);
    }
    let row = work.completion_ref(item_id)?;
    Ok(Some(NewCompletion {
        session_id,
        item_id,
        session_ref: session_id.to_string(),
        worker_id: worker.to_owned(),
        item: row.item,
        work_ref: row.work_ref,
        untracked: row.untracked,
    }))
}
