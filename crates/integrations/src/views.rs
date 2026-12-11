//! Timed bodies of the reads that feed the Mac's screens.
use std::time::Instant;

use psm_core::{
    Error, Result,
    domain::{
        attribute::Form,
        session::{ListFilter, SessionPage},
    },
    ports::clock::SystemClock,
    services::attributes::AttributesService,
};
use psm_infra::sqlite::timing;
use psm_research::illustrator::api::IllustrationsView;

use crate::{AppHandles, session_actions};

pub(crate) fn read<T>(
    kind: &str,
    id: Option<i64>,
    from: &str,
    f: impl FnOnce() -> Result<T>,
) -> Result<T> {
    read_kept(kind, id, || f().map(|value| (value, from == "kept")))
}

/// ML3 with KV4: `f` answers its value and whether the kept set served it (`from=kept`, then no
/// acquisition: `locks=0`); a failing read is logged `from=store`.
pub(crate) fn read_kept<T>(
    kind: &str,
    id: Option<i64>,
    f: impl FnOnce() -> Result<(T, bool)>,
) -> Result<T> {
    let started = Instant::now();
    let (answer, tally) = timing::measured(f);
    let from = match &answer {
        Ok((_, true)) => "kept",
        _ => "store",
    };
    tracing::info!(target: "psm::views", "view.read kind={kind} id={} from={from} ms={} wait_ms={} work_ms={} locks={}",
        id.map_or("-".to_owned(), |id| id.to_string()), started.elapsed().as_millis(), tally.wait_us / 1000, tally.work_us / 1000, tally.locks);
    answer.map(|(value, _)| value)
}

/// `illustrations_list`'s body; KV4 (CR28): the kept list when it is fresh.
pub fn drawings(h: &AppHandles, session_id: i64) -> Result<IllustrationsView> {
    read_kept("drawings", Some(session_id), || {
        crate::kept::drawings(h, session_id)
    })
}

pub fn sessions_page(
    h: &AppHandles,
    filter: ListFilter,
    query: Option<String>,
    created_from: Option<i64>,
    only_ids: Option<&[i64]>,
    page: u32,
) -> Result<SessionPage> {
    read("sessions_page", None, "store", || {
        session_actions::session_page(h, filter, query, created_from, only_ids, page)
    })
}

pub fn form(h: &AppHandles, item_id: i64) -> Result<Form> {
    read("form", Some(item_id), "store", || {
        let integration = h
            .settings
            .integration
            .as_ref()
            .and_then(|v| v.get("kind"))
            .and_then(|v| v.as_str());
        AttributesService::new(h.store.as_ref(), &SystemClock, integration)
            .with_history(h.history.as_ref())
            .form_get(item_id)
    })
}

pub fn screen_shown(screen: &str, id: Option<i64>, ms: u32, from: &str) -> Result<()> {
    if !matches!(
        screen,
        "sessions" | "session" | "details" | "phone_sessions" | "phone_session"
    ) || !matches!(from, "kept" | "read")
        || (matches!(screen, "session" | "details" | "phone_session") && id.is_none())
        || (matches!(screen, "sessions" | "phone_sessions") && id.is_some())
    {
        return Err(Error::InvalidValue("screen, id or from".into()));
    }
    tracing::info!(target: "psm::screens", "screen.shown screen={screen} id={} ms={ms} from={from}", id.map_or("-".to_owned(), |v| v.to_string()));
    Ok(())
}
