//! DS6 (book 08D MC-DI12, §32B): what the illustrator asks before it spends anything. The guide,
//! the values, the declared units and the counts of a session go into DS1's `view_size`, the only
//! function that answers whether a view can be sized.

use std::collections::{BTreeSet, HashMap, HashSet};

use psm_core::{
    Result,
    domain::{
        attribute::{AiStatus, CoreType},
        dimension_guide::{DimensionGuide, GuideView},
        illustration::Illustration,
    },
    mechanisms::drawing_size::{FieldValues, ViewSize, view_size},
    ports::store::StoreTx,
};
use psm_infra::sqlite::store::SqliteTx;

use super::{place, sheet_plan::ViewWait};
use crate::{service::ResearchService, store};

/// The item's values, units and counts of every field a view of `guide` is drawn at.
pub(crate) fn field_values(
    tx: &SqliteTx<'_>,
    guide: &DimensionGuide,
    item_id: i64,
) -> Result<FieldValues> {
    let keys: Vec<String> = guide
        .views
        .iter()
        .filter_map(|v| v.drawn_at.as_ref())
        .flat_map(|d| d.horizontal.iter().chain(&d.vertical))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    field_values_of(tx, guide, item_id, &keys)
}

/// `field_values` for `keys`.
pub(crate) fn field_values_of(
    tx: &SqliteTx<'_>,
    guide: &DimensionGuide,
    item_id: i64,
    keys: &[String],
) -> Result<FieldValues> {
    let rows = tx.attribute_values(item_id)?;
    let counts = guide
        .dimensions
        .iter()
        .filter(|d| keys.contains(&d.attribute_key))
        .filter_map(|d| {
            let row = rows.iter().find(|r| Some(&r.key) == d.count_key.as_ref())?;
            (row.valid && row.ai_status != Some(AiStatus::Cleared))
                .then(|| row.json())
                .flatten()
                .map(|count| (d.attribute_key.clone(), count))
        })
        .collect();
    Ok(FieldValues {
        values: place::values_now(tx, item_id, keys)?.into_iter().collect(),
        unit_lengths_dmm: place::unit_lengths(tx, keys)?,
        counts,
    })
}

/// The keys whose field holds a list: a view drawn at one is of the extended group (§32B point 4).
pub(crate) fn list_keys(tx: &SqliteTx<'_>, keys: &[String]) -> Result<HashSet<String>> {
    let mut out = HashSet::new();
    for key in keys {
        if place::core_type_of(tx, key)? == Some(CoreType::DecimalList) {
            out.insert(key.clone());
        }
    }
    Ok(out)
}

/// The files a finished publish of the session sent.
pub(crate) fn sent_files(tx: &SqliteTx<'_>, session_id: i64) -> Result<HashSet<String>> {
    let mut stmt = tx
        .conn()
        .prepare(
            "SELECT frozen_illustrations FROM publish_items WHERE session_id=?1 AND step='done' \
             AND frozen_illustrations IS NOT NULL",
        )
        .map_err(store::db)?;
    let frozen = stmt
        .query_map([session_id], |r| r.get::<_, String>(0))
        .map_err(store::db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(store::db)?;
    Ok(frozen
        .iter()
        .filter_map(|text| serde_json::from_str::<serde_json::Value>(text).ok())
        .flat_map(|entries| {
            entries
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e["webp_sha"].as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .collect())
}

/// Which views of a session cannot be sized now, and whether its drawings are exempt.
#[derive(Debug, Clone, Default)]
pub(crate) struct SessionSizes {
    waits: HashMap<i64, ViewWait>,
    /// MC-DI12 "Exception": a published session with no drawing on the sheet yet. The files a
    /// publish sent stay ready as they are, whatever the guide now says.
    pub(crate) old_layout: bool,
    /// Those files (read only for such a session).
    sent: HashSet<String>,
}

impl SessionSizes {
    pub(crate) fn read(
        tx: &SqliteTx<'_>,
        guide: &DimensionGuide,
        session_id: i64,
        item_id: i64,
    ) -> Result<Self> {
        let values = field_values(tx, guide, item_id)?;
        // A detail view is never refused and never waits for a size (§32B point 5).
        let waits = guide
            .views
            .iter()
            .filter(|v| v.detail_of.is_none())
            .filter_map(|v| {
                let wait = match view_size(guide, v, &values) {
                    ViewSize::NotSet => ViewWait::NotSet,
                    ViewSize::Missing(keys) => ViewWait::WaitingForValues(keys),
                    ViewSize::Sized { .. } => return None,
                };
                Some((v.id, wait))
            })
            .collect();
        let old_layout = tx.session(session_id)?.published_at.is_some()
            && store::illustrations(tx.conn(), session_id)?
                .iter()
                .all(|r| r.sheet_key.is_none());
        let sent = if old_layout {
            sent_files(tx, session_id)?
        } else {
            HashSet::new()
        };
        Ok(Self {
            waits,
            old_layout,
            sent,
        })
    }

    /// Why the view cannot be sized now; `None`: it can, or it is a detail view.
    pub(crate) fn wait(&self, view_id: i64) -> Option<&ViewWait> {
        self.waits.get(&view_id)
    }

    /// MC-DI12 "Exception": whether the view's card keeps today's state: the session is published
    /// and still on the old layout, and the view shows a file that was sent, or has no drawing.
    pub(crate) fn exempt(&self, row: Option<&Illustration>) -> bool {
        self.old_layout
            && row.is_none_or(|r| match &r.webp_sha {
                Some(sha) => self.sent.contains(sha),
                None => r.drawing_id.is_none(),
            })
    }

    /// MC-DI12 "No call": whether these views of one photo are worth a run: at least one that is
    /// not a detail view can be sized, or all of them are detail views.
    pub(crate) fn startable(&self, views: &[&GuideView]) -> bool {
        let mut sized = views
            .iter()
            .filter(|v| v.detail_of.is_none())
            .map(|v| !self.waits.contains_key(&v.id))
            .peekable();
        if sized.peek().is_none() {
            !views.is_empty()
        } else {
            sized.any(|s| s)
        }
    }

    /// The waiting views, for noticing a change between two scans.
    pub(crate) fn waiting(&self) -> BTreeSet<i64> {
        self.waits.keys().copied().collect()
    }
}

impl ResearchService {
    pub(crate) fn session_sizes(
        &self,
        guide: &DimensionGuide,
        session_id: i64,
        item_id: i64,
    ) -> Result<SessionSizes> {
        self.store
            .research_transaction(|tx| SessionSizes::read(tx, guide, session_id, item_id))
    }
}
