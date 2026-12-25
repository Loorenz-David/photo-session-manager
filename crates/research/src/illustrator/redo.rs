//! Redo published drawings (book 08D MC-DI11, §32 point 12): one pass over the published sessions
//! with a drawing that is not what the present plan says. Each goes onto the sheet as a whole,
//! with no model call and its approvals kept, or is left as it is and listed with what it needs,
//! so that a shop never loses a drawing by it. Nothing is sent: the owner publishes.
//!
//! The pass lives in memory. After a restart nothing runs, and a new press goes on with what is
//! left, because every pass asks each session anew.

use std::collections::VecDeque;

use psm_core::{Error, Result, events::AppEvent, ports::store::StoreTx};
use serde::{Deserialize, Serialize};

use super::{
    LOG,
    sheet_plan::{Purpose, SheetWork},
};
use crate::{service::ResearchService, store::db};

// What a session needs. The first two are the cards' sentences (MC-DI12).
pub(crate) const SET_UP: &str = "Set up this view in Settings › Views";
pub(crate) const MEASUREMENTS: &str = "Waiting for measurements";
pub(crate) const PUBLISHING_NOW: &str = "Publishing now";
pub(crate) const DRAWING_NOW: &str = "Drawing now";
pub(crate) const NOT_REDONE: &str = "Could not be redone";

/// A session the pass left as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedoAttention {
    pub session_id: i64,
    /// The item's title, its type when it has none.
    pub title: String,
    /// One text per view, `<view>: <what it needs>`; or one for the session as a whole.
    pub needs: Vec<String>,
}

/// The pass as the screen shows it: `redone + attention.len()` of `total` are done.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedoStatus {
    pub running: bool,
    /// The published sessions with a drawing to redo when the pass began (0 until it has looked).
    pub total: usize,
    pub redone: usize,
    pub attention: Vec<RedoAttention>,
}

/// The pass: its status and the (session, item) left to do, `None` until it has looked.
#[derive(Debug, Default)]
pub struct RedoPublished {
    status: RedoStatus,
    queue: Option<VecDeque<(i64, i64)>>,
    started_at: i64,
}

impl ResearchService {
    fn redo_state<T>(&self, op: impl FnOnce(&mut RedoPublished) -> T) -> Result<T> {
        let mut state = self
            .state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(op(&mut state.illustrator.redo))
    }

    /// Starts a pass; nothing while one runs. The research runner's turns do the work.
    pub fn illustrator_redo_published(&self) -> Result<()> {
        let started_at = self.clock.now_ms();
        let started = self.redo_state(|redo| {
            if redo.status.running {
                return false;
            }
            *redo = RedoPublished {
                status: RedoStatus {
                    running: true,
                    ..RedoStatus::default()
                },
                queue: None,
                started_at,
            };
            true
        })?;
        if started {
            self.events.emit(AppEvent::IllustratorRedoChanged);
        }
        Ok(())
    }

    /// The running pass, or the last one of this start of the app.
    pub fn illustrator_redo_status(&self) -> Result<RedoStatus> {
        self.redo_state(|redo| redo.status.clone())
    }

    /// One runner turn of the pass: at its start the sessions are looked for, then one is redone.
    pub(crate) fn redo_turn(&self) -> Result<()> {
        let (running, looked) = self.redo_state(|r| (r.status.running, r.queue.is_some()))?;
        if !running {
            return Ok(());
        }
        if !looked {
            let found = self.redo_sessions().unwrap_or_else(|error| {
                tracing::warn!(target: LOG, %error, "illustrator.redo: sessions not read");
                VecDeque::new()
            });
            self.redo_state(|redo| {
                redo.status.total = found.len();
                redo.queue = Some(found);
            })?;
            self.events.emit(AppEvent::IllustratorRedoChanged);
        }
        let next = self.redo_state(|redo| redo.queue.as_mut().and_then(VecDeque::pop_front))?;
        let done = next.map(|(session_id, item_id)| self.redo_session(session_id, item_id));
        let now = self.clock.now_ms();
        let ended = self.redo_state(|redo| {
            match done {
                Some(Outcome::Done) => redo.status.redone += 1,
                Some(Outcome::Attention(entry)) => redo.status.attention.push(entry),
                Some(Outcome::Gone) => redo.status.total = redo.status.total.saturating_sub(1),
                None => {}
            }
            let ended = redo.queue.as_ref().is_none_or(VecDeque::is_empty);
            redo.status.running = !ended;
            ended.then(|| {
                (
                    redo.status.redone,
                    redo.status.attention.len(),
                    now.saturating_sub(redo.started_at),
                )
            })
        })?;
        if let Some((redone, attention, ms)) = ended {
            tracing::info!(
                target: LOG,
                "illustrator.redo.done redone={redone} attention={attention} ms={ms}"
            );
        }
        self.events.emit(AppEvent::IllustratorRedoChanged);
        Ok(())
    }

    /// The published sessions with a drawing whose file is not what the plan says. One that cannot
    /// be read is among them: it is then listed as not redone.
    fn redo_sessions(&self) -> Result<VecDeque<(i64, i64)>> {
        let published: Vec<(i64, i64)> = self.store.research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(
                    "SELECT id,item_id FROM sessions s \
                     WHERE published_at IS NOT NULL AND item_id IS NOT NULL \
                     AND EXISTS(SELECT 1 FROM illustrations i \
                     WHERE i.session_id=s.id AND i.drawing_id IS NOT NULL) ORDER BY id",
                )
                .map_err(db)?;
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)
        })?;
        Ok(published
            .into_iter()
            .filter(|(session, item)| self.sheets_differ(*session, *item).unwrap_or(true))
            .collect())
    }

    fn redo_session(&self, session_id: i64, item_id: i64) -> Outcome {
        let work = SheetWork::whole(session_id, item_id, Purpose::Redo, false);
        let needs = match self.recompose(&work) {
            Ok(done) => {
                if done.changed {
                    self.illustrations_changed(session_id);
                }
                done.needs
            }
            Err(error) => {
                tracing::warn!(target: LOG, session_id, %error, "illustrator.redo: not redone");
                vec![NOT_REDONE.to_owned()]
            }
        };
        if needs.is_empty() {
            return Outcome::Done;
        }
        let item = self.store.research_transaction(|tx| {
            // Deleted while the pass ran.
            if tx.session(session_id).is_err() {
                return Ok(None);
            }
            tx.item(item_id).map(Some)
        });
        let title = match item {
            Ok(None) => return Outcome::Gone,
            Ok(Some(item)) if !item.title.trim().is_empty() => item.title,
            Ok(Some(item)) => item.item_type,
            Err(_) => String::new(),
        };
        Outcome::Attention(RedoAttention {
            session_id,
            title,
            needs,
        })
    }
}

/// What the pass did with one session.
enum Outcome {
    Done,
    Attention(RedoAttention),
    /// The session was deleted meanwhile.
    Gone,
}
