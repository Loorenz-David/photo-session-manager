//! Confirmed publish runs over the commerce port (07A MC-10…MC-12).
use crate::{
    Error, Result,
    domain::{
        attribute::{CoreType, Definition},
        composition::{CompositionState, OutputSlot},
        illustration::{DeliveredFormat, IllustrationState},
        output::slot_name,
        photo::{Classification, Integrity},
        publish::{
            ConfirmedRun, FrozenIllustration, IllustrationLink, Notification, PhotoLink,
            PreviewConflict, PublishActivity, PublishIllustration, PublishItem, PublishPreview,
            PublishPreviewItem, Seo, ShownSuggestions, StockChoice, StockLocations, StockOutcome,
            UploadFormat,
        },
        research::FeedbackAction,
        session::PublishStep,
    },
    events::AppEvent,
    mechanisms::{
        attribute_write::{merge_tags, write_set},
        backoff::{EDITOR_WAIT_EXPIRED, WAITING_FOR_EDITOR},
        drawing_size::exported_views,
        hash::sha256_file,
        illustrations::{not_ready, sendable},
        naming::{ExportGroup, folder_key, output_names, review_label},
        publish::{frozen_main, publish_summary, replacement_candidates, upload_waves},
        publish_partition::{Partition, partition},
        reconcile,
        review::TrustedKeys,
        status::progress_percent,
        upload_name,
        values::canonicalize,
    },
    ports::{
        clock::Clock,
        commerce::{CommerceAdapter, StockDefaults},
        events::EventSink,
        store::{Store, StoreTx},
        trust::TrustSource,
    },
    services::{
        attributes::{PRODUCT_SEO_DESCRIPTION, PRODUCT_SEO_TITLE, layout_keys},
        dimension_guide::DimensionGuideService,
        export::ExportService,
        health::{DrawingsFieldStatus, drawings_field_sentence, drawings_field_status},
        integrity::IntegrityCheck,
    },
};
use serde_json::Value as Json;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// What publishing reads from the illustrator: where a delivered file version is stored. The wiring sets it; a service without it
/// publishes no dimension drawings.
pub trait PublishDrawings: Send + Sync {
    /// The stored delivered file of that SHA-256 in that format (MC-DI13: the ending follows the
    /// format, never a constant).
    fn delivered_path(&self, webp_sha: &str, format: DeliveredFormat) -> PathBuf;
    /// UCo CP.6: the illustration ids of the session whose card lists at least one line without
    /// a place. Read at preview only, outside any store transaction.
    fn lines_missing(&self, session_id: i64) -> Result<HashSet<i64>>;
    /// DS6 (08D MC-DI12): the illustration ids of the session whose view is not set up or waits
    /// for a measurement; empty for a published session still on the old layout. Asked outside any
    /// store transaction. An error stops the preview and the confirmation: a drawing that may not
    /// be sent is never let through by it.
    fn waiting(&self, session_id: i64) -> Result<HashSet<i64>>;
    /// DS9 (08D MC-DI13 "Before freezing"): the session's drawings that differ from the present
    /// plan are composed again, with no model call. Answers the illustration ids whose file still
    /// is not what the plan says; empty for a published session still on the old layout that did
    /// not change. Asked outside any store transaction; an error stops the preview and the
    /// confirmation, as `waiting` does.
    fn bring_up_to_date(&self, session_id: i64) -> Result<HashSet<i64>>;
}

/// One output of a photo list (10D MC-29): its group, photo, slot and staged file name.
struct Output {
    group: ExportGroup,
    photo_id: i64,
    slot: OutputSlot,
    name: String,
}

/// One `manifest.json` entry of a staging folder (P29): what the file was rendered from.
struct Staged {
    photo_id: i64,
    slot: String,
    adjusted_gen: i64,
    composition_rev: i64,
}

/// `manifest.json` of a staging folder: the output format key and the entries by file name.
fn read_manifest(staging: &Path) -> Option<(String, HashMap<String, Staged>)> {
    let text = std::fs::read_to_string(staging.join("manifest.json")).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let format_key = json.get("format_key")?.as_str()?.to_string();
    let mut entries = HashMap::new();
    for (name, entry) in json.get("outputs")?.as_object()? {
        entries.insert(
            name.clone(),
            Staged {
                photo_id: entry.get("photo_id")?.as_i64()?,
                slot: entry.get("slot")?.as_str()?.to_string(),
                adjusted_gen: entry.get("adjusted_gen")?.as_i64()?,
                composition_rev: entry.get("composition_rev")?.as_i64()?,
            },
        );
    }
    Some((format_key, entries))
}

pub struct PublishService {
    store: Arc<dyn Store>,
    commerce: Arc<dyn CommerceAdapter>,
    export: Arc<ExportService>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventSink>,
    exports: Mutex<HashMap<i64, i64>>,
    /// P64: what each running publish item is doing, its last error and a requested cancel
    /// (in memory: after a restart the persisted step and counts are shown).
    live: Mutex<HashMap<i64, Live>>,
    /// Changelog 45 (P65): the remembered stock default (Settings → Shopify); `None` in bare
    /// services.
    stock_defaults: Mutex<Option<Arc<dyn StockDefaults>>>,
    /// The platform's stock locations, read once per app run.
    stock_locations: Mutex<Option<StockLocations>>,
    /// H4 (MC-H3.6): the first-open read a preview runs for an `Unknown` item; `None` in bare
    /// services (an `Unknown` item is then previewed as before).
    remote: std::sync::OnceLock<Arc<crate::services::remote::RemoteItems>>,
    /// ID4: the illustrator's side of publishing the dimension drawings.
    drawings: std::sync::OnceLock<Arc<dyn PublishDrawings>>,
    /// MG7 (09D §7): the work tracker's side of a publish (the frozen photographer, the
    /// completion row); `None` in bare services (no row is ever written).
    work: std::sync::OnceLock<Arc<dyn crate::ports::work::PublishWork>>,
    /// UCi (PT): the owner's trusted fields and texts, read once per preview or confirmation;
    /// unset in bare services (nothing trusted).
    trust: std::sync::OnceLock<Arc<dyn TrustSource>>,
}

/// The integration whose links and stock this service writes.
const INTEGRATION: &str = "shopify";

/// P64: the in-memory activity of one publish item.
#[derive(Debug, Clone, Default)]
struct Live {
    started_at: i64,
    text: String,
    error: Option<String>,
    retried: bool,
    cancel: bool,
    /// P69 (changelog 47): time spent in the upload step, and in Shopify requests outside it
    /// (finding or creating the product, the update step), this attempt.
    upload_ms: i64,
    shopify_ms: i64,
}

fn active(step: PublishStep) -> bool {
    matches!(
        step,
        PublishStep::Prepare | PublishStep::Upload | PublishStep::Update | PublishStep::Describe
    )
}

/// MC-A10 at confirmation, read in `tx`: the item's rows split against the built-in definitions
/// and the integration's (WC4.8: a description with a prior is a real conflict) and the item's
/// current layout, under the trust read for this preview or confirmation (PT).
fn partition_in(
    tx: &dyn StoreTx,
    item_id: i64,
    trusted: &TrustedKeys,
) -> Result<(Partition, Vec<Definition>)> {
    let item = tx.item(item_id)?;
    let mut definitions = crate::services::attributes::builtin_definitions();
    definitions.extend(tx.attribute_definitions(INTEGRATION)?);
    let layout = layout_keys(tx, &item.item_type, Some(INTEGRATION))?;
    let values = tx.attribute_values(item_id)?;
    Ok((
        partition(&values, &definitions, &layout, trusted),
        definitions,
    ))
}

/// The conflicts of a partition as the confirmation shows them, in key order.
fn shown_conflicts(partition: &Partition, definitions: &[Definition]) -> Vec<PreviewConflict> {
    partition
        .pending
        .values()
        .filter_map(|row| {
            let prior = row.ai_prior.as_ref()?;
            Some(PreviewConflict {
                key: row.key.clone(),
                label: definitions
                    .iter()
                    .find(|d| d.key == row.key)
                    .map_or_else(|| row.key.clone(), |d| d.label.clone()),
                prior_value: prior.value.clone(),
                prior_valid: prior.valid,
                prior_provenance: prior.provenance,
                suggestion: row.value.clone(),
                confidence: row.ai_confidence,
            })
        })
        .collect()
}

/// MC-A10 resolution, in the photographer action's own transaction: when `key` is pending
/// without a resolution on the `held` publish item of `item_id`, records `{value, action, at,
/// step_token}` (`value: null` is "no value": never sent) and, at the last pending key, releases
/// the item (step `prepare`, `released_at`, its job queued). Returns the entry it wrote; `None`
/// when the key was not waiting (a later action on a resolved key changes nothing).
pub fn resolve_pending_in(
    tx: &mut dyn StoreTx,
    item_id: i64,
    key: &str,
    value: Option<Json>,
    action: FeedbackAction,
    step_token: &str,
    now: i64,
) -> Result<Option<(Json, Option<Released>)>> {
    let Some(mut held) = tx.held_publish_item_for_item(item_id)? else {
        return Ok(None);
    };
    if !held.pending_conflicts.contains_key(key) || held.resolved_attributes.contains_key(key) {
        return Ok(None);
    }
    let entry = serde_json::json!({
        "value": value,
        "action": action.as_str(),
        "at": now,
        "step_token": step_token,
    });
    held.resolved_attributes
        .insert(key.to_owned(), entry.clone());
    tx.set_publish_resolved(held.id, &held.resolved_attributes)?;
    let mut released = None;
    if held.unresolved_conflicts() == 0 {
        tx.release_publish_item(held.id, now)?;
        released = Some(Released {
            session_id: held.session_id,
            publish_item_id: held.id,
        });
    }
    Ok(Some((entry, released)))
}

/// A held publish item that a resolution released (MC-A10): its session and id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Released {
    pub session_id: i64,
    pub publish_item_id: i64,
}

/// R7·U1 (R6 review): the one release signal, for every path that can release a held item (an
/// attribute action, an undo or a redo), emitted once the releasing transaction committed. The
/// session's row label leaves "Waiting for you · n conflicts" and its publish starts.
pub fn emit_released(events: &dyn EventSink, released: Released) {
    events.emit(AppEvent::SessionChanged {
        session_id: released.session_id,
    });
    events.emit(AppEvent::PublishProgress {
        session_id: released.session_id,
        item_id: released.publish_item_id,
        step: crate::domain::session::PublishStep::Prepare,
        uploaded: 0,
        total: 0,
    });
}

/// MC-A10 undo of a resolution: while the item is still `held`, the entries the undone step
/// wrote (its token) are removed and their keys wait again.
pub fn unresolve_in(tx: &mut dyn StoreTx, item_id: i64, step_token: &str) -> Result<()> {
    let Some(mut held) = tx.held_publish_item_for_item(item_id)? else {
        return Ok(());
    };
    let before = held.resolved_attributes.len();
    held.resolved_attributes
        .retain(|_, entry| entry.get("step_token").and_then(Json::as_str) != Some(step_token));
    if held.resolved_attributes.len() != before {
        tx.set_publish_resolved(held.id, &held.resolved_attributes)?;
    }
    Ok(())
}

impl PublishService {
    pub fn new(
        store: Arc<dyn Store>,
        commerce: Arc<dyn CommerceAdapter>,
        export: Arc<ExportService>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventSink>,
    ) -> Self {
        Self {
            store,
            commerce,
            export,
            clock,
            events,
            exports: Mutex::new(HashMap::new()),
            live: Mutex::new(HashMap::new()),
            stock_defaults: Mutex::new(None),
            stock_locations: Mutex::new(None),
            remote: std::sync::OnceLock::new(),
            drawings: std::sync::OnceLock::new(),
            work: std::sync::OnceLock::new(),
            trust: std::sync::OnceLock::new(),
        }
    }

    /// UCi (PT): where the owner's trusted fields and texts are read (unset: nothing trusted).
    pub fn set_trust(&self, trust: Arc<dyn TrustSource>) {
        let _ = self.trust.set(trust);
    }

    /// The trust in force now (one read).
    fn trusted(&self) -> TrustedKeys {
        self.trust
            .get()
            .map(|trust| trust.trusted())
            .unwrap_or_default()
    }

    /// MG7 (MC-MG12): where the photographer to freeze and the completion row come from.
    pub fn set_work(&self, work: Arc<dyn crate::ports::work::PublishWork>) {
        let _ = self.work.set(work);
    }

    /// ID4: where the illustrator's approval setting and WebP files are read.
    pub fn set_drawings(&self, drawings: Arc<dyn PublishDrawings>) {
        let _ = self.drawings.set(drawings);
    }

    /// ID4 (PB.2): the configured drawings key, `None` when it is empty (the feature is off).
    fn drawings_key_set(&self) -> Option<String> {
        let key = self.commerce.dimension_illustrations_key();
        let key = key.trim();
        (!key.is_empty() && self.drawings.get().is_some()).then(|| key.to_owned())
    }

    /// ID4 (PB.2): the drawings key when the shop maps it as a file list (`media_list`).
    fn drawings_key(&self) -> Result<Option<String>> {
        let Some(key) = self.drawings_key_set() else {
            return Ok(None);
        };
        let mut found = false;
        self.store.transaction(&mut |tx| {
            found = tx
                .attribute_definitions("shopify")?
                .iter()
                .any(|d| d.core_type == CoreType::MediaList && d.key == key);
            Ok(())
        })?;
        Ok(found.then_some(key))
    }

    /// IC2 (PB.1, PB.3 amended; GS.6): the session's illustrations of views in its effective
    /// guide (`for_session`), in that guide's view order, `view_index` = the view's index there.
    /// An illustration of a view the set in use leaves out is not read.
    fn effective_illustrations(&self, session_id: i64) -> Result<Vec<PublishIllustration>> {
        let guide = DimensionGuideService::new(self.store.as_ref()).for_session(session_id)?;
        let rows = self.store.publish_illustrations(session_id)?;
        Ok(guide
            .views
            .iter()
            .enumerate()
            .filter_map(|(index, view)| {
                rows.iter().find(|r| r.view_id == view.id).map(|r| {
                    let mut row = r.clone();
                    row.view_index = index;
                    row
                })
            })
            .collect())
    }

    /// PA1–PA2: sendable drawings and their approval/readiness counts in guide view order.
    /// MC-DI13: the drawings are first brought to the present plan; then only the exported views
    /// are sent, and a detail view is not counted as not ready. A published session still on the
    /// old layout keeps sending the files a publish sent, its detail views included.
    fn drawing_partition(
        &self,
        session_id: i64,
    ) -> Result<(Vec<FrozenIllustration>, usize, usize, usize)> {
        let (Some(_), Some(drawings)) = (self.drawings_key_set(), self.drawings.get()) else {
            return Ok((Vec::new(), 0, 0, 0));
        };
        let delivered = |r: &PublishIllustration| {
            matches!(
                r.state,
                IllustrationState::ToCheck
                    | IllustrationState::NeedsCheck
                    | IllustrationState::NeedsPoints
            )
        };
        if !self
            .effective_illustrations(session_id)?
            .iter()
            .any(delivered)
        {
            return self.partition_of(session_id, &HashSet::new());
        }
        let mut held = drawings.bring_up_to_date(session_id)?;
        // MC-DI12: only a drawing that would be sent can be held back by its view's wait.
        if self
            .effective_illustrations(session_id)?
            .iter()
            .any(|r| sendable(Some(r.state), r.webp_sha.is_some(), false))
        {
            held.extend(drawings.waiting(session_id)?);
        }
        self.partition_of(session_id, &held)
    }

    /// The partition of the rows as stored, the drawings `held` back not ready.
    fn partition_of(
        &self,
        session_id: i64,
        held: &HashSet<i64>,
    ) -> Result<(Vec<FrozenIllustration>, usize, usize, usize)> {
        let mut sent = Vec::new();
        let mut approved_now = 0;
        let mut flagged_now = 0;
        let mut not_ready_count = 0;
        let guide = DimensionGuideService::new(self.store.as_ref()).for_session(session_id)?;
        let exported: HashSet<i64> = exported_views(&guide).into_iter().map(|v| v.id).collect();
        let details: HashSet<i64> = guide
            .views
            .iter()
            .filter(|v| v.detail_of.is_some())
            .map(|v| v.id)
            .collect();
        let old_layout = self
            .store
            .session(session_id)?
            .session
            .published_at
            .is_some()
            && self
                .store
                .publish_illustrations(session_id)?
                .iter()
                .all(|r| !r.on_sheet);
        for row in self.effective_illustrations(session_id)? {
            let state = Some(row.state);
            let has_webp = row.webp_sha.is_some();
            let kept_back = held.contains(&row.illustration_id)
                || !(old_layout || exported.contains(&row.view_id));
            match row.webp_sha {
                Some(webp_sha) if sendable(state, has_webp, kept_back) => {
                    // PA2: approved by this publish when not yet approved; flagged when needs check.
                    if !row.approved {
                        approved_now += 1;
                        if row.state == IllustrationState::NeedsCheck {
                            flagged_now += 1;
                        }
                    }
                    sent.push(FrozenIllustration {
                        illustration_id: row.illustration_id,
                        webp_sha,
                        format: row.file_format,
                    });
                }
                _ if not_ready(state, has_webp, kept_back) && !details.contains(&row.view_id) => {
                    not_ready_count += 1;
                }
                _ => {}
            }
        }
        Ok((sent, approved_now, flagged_now, not_ready_count))
    }

    /// UCo CP.6 (D20): how many of the drawings this publish sends have a line without a place;
    /// no illustrator, or its list fails → 0 (one warning), the preview answers.
    fn lines_missing_of(&self, session_id: i64, sent: &[FrozenIllustration]) -> usize {
        let (Some(drawings), false) = (self.drawings.get(), sent.is_empty()) else {
            return 0;
        };
        let missing = drawings.lines_missing(session_id).unwrap_or_else(|error| {
            tracing::warn!(target: "psm::publish", %error, session = session_id,
                "publish preview: drawings with lines missing not read");
            HashSet::new()
        });
        sent.iter()
            .filter(|d| missing.contains(&d.illustration_id))
            .count()
    }

    /// ID4 (PB.4): the item's frozen drawings with their view's guide index; a drawing whose
    /// illustration no longer exists is left out.
    fn frozen_drawings(&self, item: &PublishItem) -> Result<Vec<(FrozenIllustration, usize)>> {
        let rows = self.effective_illustrations(item.session_id)?;
        Ok(item
            .frozen_illustrations
            .iter()
            .filter_map(|frozen| {
                rows.iter()
                    .find(|r| r.illustration_id == frozen.illustration_id)
                    .map(|r| (frozen.clone(), r.view_index))
            })
            .collect())
    }

    /// H4 (MC-H3.6): the remote items whose first-open read a preview runs.
    pub fn set_remote(&self, remote: Arc<crate::services::remote::RemoteItems>) {
        let _ = self.remote.set(remote);
    }

    /// MC-H3.6: whether the session publishes its details only: its item is `Remote(_)`; an
    /// `Unknown` item is read first, at once (a press, MC-H5.4); a failed read is not an error
    /// here and the item is previewed as before.
    fn details_only(&self, session_id: i64) -> Result<bool> {
        use crate::domain::remote::RemoteState;
        let mut state =
            crate::mechanisms::remote::remote_state(self.store.remote_input(session_id)?);
        if state == RemoteState::Unknown
            && let Some(remote) = self.remote.get()
        {
            state = remote.ensure_record(session_id).unwrap_or_else(|error| {
                tracing::warn!(%error, session = session_id, "publish preview: remote record not read");
                RemoteState::Unknown
            });
        }
        Ok(matches!(state, RemoteState::Remote(_)))
    }

    /// Changelog 45 (P65): where the stock default is read and remembered.
    pub fn set_stock_defaults(&self, defaults: Arc<dyn StockDefaults>) {
        *self
            .stock_defaults
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(defaults);
    }
    fn defaults(&self) -> Option<Arc<dyn StockDefaults>> {
        self.stock_defaults
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    /// The remembered stock default, `None` without one (or when it cannot be read).
    pub fn stock_default(&self) -> Option<StockChoice> {
        self.defaults().and_then(|d| match d.get() {
            Ok(choice) => choice,
            Err(error) => {
                tracing::warn!(%error, "stock default not read");
                None
            }
        })
    }
    /// Settings → Shopify: sets the remembered stock default.
    pub fn set_stock_default(&self, choice: &StockChoice) -> Result<()> {
        validate_stock(choice)?;
        self.defaults()
            .ok_or_else(|| Error::InvalidValue("stock default".into()))?
            .remember(choice)
    }
    /// The platform's active stock locations, read once per app run (a read that fails is asked
    /// again next time).
    pub fn stock_locations(&self) -> Result<StockLocations> {
        let mut cached = self
            .stock_locations
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(locations) = cached.as_ref() {
            return Ok(locations.clone());
        }
        let locations = self.commerce.stock_locations()?;
        *cached = Some(locations.clone());
        Ok(locations)
    }
    /// Whether the item is not on the platform yet (a publish will create it).
    pub fn is_new_item(&self, item_id: i64) -> Result<bool> {
        Ok(self.store.item_link(item_id, INTEGRATION)?.is_none())
    }
    /// The item form's stock for a new item: its own choice, else the remembered default.
    /// `None` for an item already on the platform (its stock is the platform's).
    pub fn item_stock(&self, item_id: i64) -> Result<Option<StockChoice>> {
        if self.store.item_link(item_id, INTEGRATION)?.is_some() {
            return Ok(None);
        }
        Ok(match self.store.item_stock(item_id, INTEGRATION)? {
            // "No location" chosen in the form: created untracked, whatever the default.
            Some(choice) if choice.location_id.is_empty() => None,
            Some(choice) => Some(choice),
            None => self.stock_default(),
        })
    }
    /// The item form sets the stock a new item will be created with; `None` = no location (the
    /// item is created without stock tracking).
    pub fn set_item_stock(&self, item_id: i64, choice: Option<&StockChoice>) -> Result<()> {
        let none = StockChoice {
            location_id: String::new(),
            location_name: String::new(),
            quantity: 0,
        };
        let stored = match choice {
            Some(choice) => {
                validate_stock(choice)?;
                choice
            }
            None => &none,
        };
        self.store
            .set_item_stock(item_id, INTEGRATION, Some(stored))
    }

    fn with_live<T>(&self, item_id: i64, f: impl FnOnce(&mut Live) -> T) -> T {
        let mut live = self.live.lock().unwrap_or_else(|e| e.into_inner());
        let now = self.clock.now_ms();
        f(live.entry(item_id).or_insert_with(|| Live {
            started_at: now,
            ..Live::default()
        }))
    }
    fn set_text(&self, item_id: i64, text: impl Into<String>) {
        let text = text.into();
        self.with_live(item_id, |live| live.text = text);
    }
    fn cancel_requested(&self, item_id: i64) -> bool {
        self.live
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&item_id)
            .is_some_and(|live| live.cancel)
    }
    /// Changelog 44 (P64): asks a running publish item to stop at its next safe point: after
    /// the request in flight, never between a mutation and recording its result (H4). Nothing
    /// already on the platform is deleted; the next publish reuses it.
    pub fn cancel(&self, item_id: i64) -> Result<()> {
        let item = self.store.publish_item(item_id)?;
        if item.step == PublishStep::Held {
            // MC-A10: nothing was sent, so nothing needs a safe point.
            let mut cancelled = false;
            self.store.transaction(&mut |tx| {
                cancelled = tx.cancel_held_publish_item(item_id)?;
                Ok(())
            })?;
            if cancelled {
                self.with_live(item_id, |live| live.text = "Publish cancelled".into());
                self.emit(&item, PublishStep::Cancelled);
                return Ok(());
            }
            return self.cancel(item_id);
        }
        if !active(item.step) {
            return Err(Error::InvalidValue("publish item is not running".into()));
        }
        self.with_live(item_id, |live| live.cancel = true);
        self.emit(&item, item.step);
        Ok(())
    }
    /// P64: what the progress popover shows for the session's latest publish item.
    pub fn activity(&self, session_id: i64) -> Result<Option<PublishActivity>> {
        let Some(latest) = self.store.latest_publish(session_id)? else {
            return Ok(None);
        };
        let item = self.store.publish_item(latest.item_id)?;
        let live = self
            .live
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&item.id)
            .cloned();
        let running = active(item.step);
        let waiting = running
            && item.step == PublishStep::Prepare
            && item
                .export_run_id
                .is_some_and(|export| self.export.waiting(export));
        let text = match item.step {
            _ if running && live.as_ref().is_some_and(|l| l.cancel) => "Cancelling…".to_string(),
            // Changelog 45 (P65): a render waits for Capture One; the publish is queued, not failed.
            _ if waiting => WAITING_FOR_EDITOR.to_string(),
            _ if running && live.as_ref().is_some_and(|l| !l.text.is_empty()) => {
                live.as_ref().map(|l| l.text.clone()).unwrap_or_default()
            }
            PublishStep::Prepare => "Preparing outputs".into(),
            PublishStep::Held => {
                format!(
                    "Waiting for you · {} conflicts",
                    item.unresolved_conflicts()
                )
            }
            PublishStep::Upload => format!("Uploading photos {} of {}", item.uploaded, item.total),
            PublishStep::Update => "Updating the product".into(),
            PublishStep::Describe => "Writing the description".into(),
            PublishStep::Done => "Published".into(),
            PublishStep::Failed => "Publish failed".into(),
            PublishStep::Cancelled => "Publish cancelled".into(),
        };
        let started_at = match &live {
            Some(live) => live.started_at,
            None => self.store.confirmed_run(item.run_id)?.unwrap_or(0),
        };
        let error = item
            .error
            .clone()
            .or_else(|| live.as_ref().and_then(|l| l.error.clone()));
        let retry = if item.step == PublishStep::Failed {
            Some("retry_available".to_string())
        } else if running && error.is_some() && live.as_ref().is_some_and(|l| l.retried) {
            Some("retrying".to_string())
        } else {
            None
        };
        // P69: how many of the item's masters were ready when its export started.
        let masters_ready = if running {
            let known = self
                .exports
                .lock()
                .ok()
                .and_then(|exports| exports.get(&item.id).copied());
            known
                .or(item.export_run_id)
                .and_then(|export| self.export.timing(export))
                .map(|t| {
                    format!(
                        "Masters ready in advance: {} of {}",
                        t.masters_ready, t.masters_total
                    )
                })
        } else {
            None
        };
        Ok(Some(PublishActivity {
            item_id: item.id,
            step: item.step,
            text,
            percent: progress_percent(item.step, item.uploaded, item.total),
            elapsed_ms: (self.clock.now_ms() - started_at).max(0),
            error,
            retry,
            // MC-A10: a held item can be cancelled (at once).
            can_cancel: item.step == PublishStep::Held
                || (running && !live.as_ref().is_some_and(|l| l.cancel)),
            masters_ready,
        }))
    }
    /// Ends a cancelled item: step `cancelled` (not an error, not published, 07 / changelog 44).
    fn finish_cancel(&self, item: &PublishItem) -> Result<()> {
        if item.step == PublishStep::Prepare {
            // Changelog 45 (P65): an export still rendering (or waiting for Capture One) for this
            // publish is ended with it.
            let known = self
                .exports
                .lock()
                .map_err(|e| Error::InvalidData(e.to_string()))?
                .remove(&item.id);
            for export in known.into_iter().chain(item.export_run_id) {
                if self.export.has_run(export) {
                    self.export.cancel_run(export)?;
                }
            }
        }
        self.store.set_publish_step(
            item.id,
            PublishStep::Cancelled,
            None,
            None,
            self.clock.now_ms(),
        )?;
        self.with_live(item.id, |live| {
            live.cancel = false;
            live.text = "Publish cancelled".into();
        });
        self.emit(item, PublishStep::Cancelled);
        Ok(())
    }

    fn selected(&self, session_id: i64, ids: &[i64]) -> Result<Vec<i64>> {
        let mut selected = Vec::new();
        for id in ids {
            let photo = self.store.photo(*id)?;
            if photo.session_id == session_id && photo.classification != Classification::Deleted {
                selected.push(*id);
            }
        }
        Ok(selected)
    }
    /// The outputs of the main then condition photos, in order, by their current composition
    /// kind (10D MC-29 §Outputs; names as the export stages them).
    fn outputs(&self, key: &str, main: &[i64], condition: &[i64]) -> Result<Vec<Output>> {
        let mut out = Vec::new();
        for (group, ids) in [
            (ExportGroup::Main, main),
            (ExportGroup::Condition, condition),
        ] {
            let mut kinds = Vec::new();
            for &id in ids {
                kinds.push((id, self.store.composition(id)?.kind.slots()));
            }
            out.extend(output_names(key, group, &kinds).into_iter().map(
                |(photo_id, slot, name)| Output {
                    group,
                    photo_id,
                    slot,
                    name,
                },
            ));
        }
        Ok(out)
    }
    /// 10D MC-27 §Revisions: the labels (`Main 02`, `Condition 01`) of the photos that need
    /// re-framing, in display order.
    fn needs_review(&self, main: &[i64], condition: &[i64]) -> Result<Vec<String>> {
        let mut flagged = Vec::new();
        for (group, ids) in [
            (ExportGroup::Main, main),
            (ExportGroup::Condition, condition),
        ] {
            for (index, &id) in ids.iter().enumerate() {
                if self.store.composition(id)?.state == CompositionState::NeedsReview {
                    flagged.push(review_label(group, index + 1, ids.len()));
                }
            }
        }
        Ok(flagged)
    }
    /// MC-28 §Cache key: a staging folder is reused only when its `manifest.json` holds exactly
    /// the current outputs, each rendered from the RAW's current `adjusted_gen` and the photo's
    /// current composition revision with the current output format. NE13 (PC-4, projection L3 b):
    /// the generation is the one reader's (`ExportService::generations`): a native photo's own
    /// `adjusted_gen`, so a staged native output is never judged current after its photo changed.
    fn staging_current(
        &self,
        staging: &Path,
        key: &str,
        main: &[i64],
        condition: &[i64],
    ) -> Result<bool> {
        if !staging.join("item.json").exists() {
            return Ok(false);
        }
        let Some((format_key, entries)) = read_manifest(staging) else {
            return Ok(false);
        };
        if format_key != self.export.format().format_key() {
            return Ok(false);
        }
        let outputs = self.outputs(key, main, condition)?;
        if outputs.len() != entries.len() {
            return Ok(false);
        }
        for output in outputs {
            let Some(entry) = entries.get(&output.name) else {
                return Ok(false);
            };
            if entry.photo_id != output.photo_id
                || entry.slot != slot_name(output.slot)
                || entry.adjusted_gen != self.export.generations(output.photo_id)?.adjusted
                || entry.composition_rev != self.store.composition(output.photo_id)?.revision
                || !staging.join(&output.name).is_file()
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// The session's frozen-main candidates (changelog 44: main then unreviewed, each in the order
    /// the workspace shows them), its condition photos in position order, and how many unreviewed photos are included.
    fn split(&self, session_id: i64) -> Result<(Vec<i64>, Vec<i64>, usize)> {
        let photos = self.store.photos_in_session(session_id)?;
        let classes: Vec<_> = photos
            .iter()
            .map(|p| (p.classification, p.position, p.captured_at, p.id))
            .collect();
        let mut condition: Vec<(i64, i64)> = photos
            .iter()
            .filter(|p| p.classification == Classification::Condition)
            .map(|p| (p.position.unwrap_or(0), p.id))
            .collect();
        condition.sort();
        let unreviewed = photos
            .iter()
            .filter(|p| p.classification == Classification::Unreviewed)
            .count();
        Ok((
            frozen_main(&classes),
            condition.into_iter().map(|(_, id)| id).collect(),
            unreviewed,
        ))
    }
    /// PV1 (CR27): the photos the shop page's gallery will show, in publish order: the first
    /// part of [`Self::split`] (`frozen_main` over the session's local photos), never a second
    /// rule. Unlike `preview`, it does not take the details-only short cut of a remote session.
    pub fn page_photos(&self, session_id: i64) -> Result<Vec<i64>> {
        Ok(self.split(session_id)?.0)
    }
    fn frozen_attributes(&self, item_id: i64) -> Result<BTreeMap<String, serde_json::Value>> {
        let mut out = BTreeMap::new();
        self.store.transaction(&mut |tx| {
            for value in tx.attribute_values(item_id)? {
                if value.valid
                    && value.is_live()
                    && let Some(json) = value.json()
                {
                    out.insert(value.key, json);
                }
            }
            Ok(())
        })?;
        Ok(out)
    }
    fn condition_key(&self) -> Result<Option<String>> {
        let mut key = None;
        self.store.transaction(&mut |tx| {
            key = tx
                .attribute_definitions("shopify")?
                .into_iter()
                .find(|d| {
                    d.core_type == CoreType::MediaList
                        && d.key == self.commerce.condition_photos_key()
                })
                .map(|d| d.key);
            Ok(())
        })?;
        Ok(key)
    }
    fn filtered_condition(&self, item_id: i64, ids: &[i64]) -> Result<Vec<i64>> {
        let key = self.commerce.condition_photos_key();
        let attributes = self.frozen_attributes(item_id)?;
        let excluded: HashSet<i64> = attributes
            .get(key)
            .and_then(|v| v.get("excluded"))
            .and_then(|v| serde_json::from_value::<Vec<i64>>(v.clone()).ok())
            .unwrap_or_default()
            .into_iter()
            .collect();
        Ok(ids
            .iter()
            .copied()
            .filter(|id| !excluded.contains(id))
            .collect())
    }
    pub fn preview(&self, session_ids: &[i64]) -> Result<PublishPreview> {
        self.preview_with(session_ids, &self.trusted())
    }

    /// SC6 (MC-SR12 §3, projection L18): of the photos a publish sends, those clean-up applies
    /// to whose status is `check`: `(photo_id, RAW file name, reasons in stored order)`.
    fn cleanup_check<'i>(
        &self,
        photo_ids: impl Iterator<Item = &'i i64>,
    ) -> Result<Vec<crate::domain::studio::CleanupCheck>> {
        let ids: Vec<i64> = photo_ids.copied().collect();
        let mut out = Vec::new();
        self.store.transaction(&mut |tx| {
            out.clear();
            for &id in &ids {
                let Some(cleanup) = tx.photo_cleanup(id)? else {
                    continue;
                };
                if cleanup.status != Some(crate::domain::studio::CleanupStatus::Check)
                    || cleanup.decision_key.is_none()
                {
                    continue;
                }
                let Some(develop) = tx.photo_develop(id)? else {
                    continue;
                };
                let photo = tx.photo(id)?;
                let parts = crate::mechanisms::studio_cleanup::applies_to(
                    develop.source,
                    photo.classification,
                    cleanup.enabled,
                    &crate::domain::studio::CleanupPreset::default(),
                );
                if !parts.applies {
                    continue;
                }
                let file = std::path::Path::new(&photo.raw_path)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                out.push((id, file, cleanup.reasons.clone()));
            }
            Ok(())
        })?;
        Ok(out)
    }

    /// The preview under `trusted` (PT: one read of the trust per preview or confirmation).
    fn preview_with(&self, session_ids: &[i64], trusted: &TrustedKeys) -> Result<PublishPreview> {
        let mut items = Vec::new();
        for &session_id in session_ids {
            let session = self.store.session(session_id)?;
            let item_id = session
                .session
                .item_id
                .ok_or_else(|| Error::InvalidValue("unassigned cannot publish".into()))?;
            let details_only = self.details_only(session_id)?;
            let (main, condition, unreviewed) = if details_only {
                (Vec::new(), Vec::new(), 0)
            } else {
                self.split(session_id)?
            };
            let condition = self.filtered_condition(item_id, &condition)?;
            let link = self.store.item_link(item_id, "shopify")?;
            let mut announced_removals = Vec::new();
            // MC-H3.6: a details-only publish reads nothing about the item's media.
            if let Some(link) = link.as_ref().filter(|_| !details_only) {
                let own: HashSet<String> = self
                    .store
                    .photo_links_for_item(item_id)?
                    .into_iter()
                    .filter(|p| p.role == "gallery")
                    .flat_map(|p| p.external_id.into_iter().chain(p.superseded_ids))
                    .collect();
                announced_removals = self
                    .commerce
                    .item_get(&link.external_id)?
                    .media
                    .into_iter()
                    .filter(|m| !own.contains(&m.id))
                    .map(|m| m.id)
                    .collect();
            }
            let mut main_thumbnails = Vec::new();
            let mut condition_thumbnails = Vec::new();
            for id in &main {
                main_thumbnails.push(self.store.photo(*id)?.adjusted_preview_path);
            }
            for id in &condition {
                condition_thumbnails.push(self.store.photo(*id)?.adjusted_preview_path);
            }
            let mut definitions = Vec::new();
            self.store.transaction(&mut |tx| {
                definitions = tx.attribute_definitions("shopify")?;
                Ok(())
            })?;
            let attributes = self.frozen_attributes(item_id)?;
            let mut split = None;
            self.store.transaction(&mut |tx| {
                split = Some(partition_in(tx, item_id, trusted)?);
                Ok(())
            })?;
            let (suggestions, all_definitions) =
                split.ok_or_else(|| Error::InvalidData("partition".into()))?;
            let details_total = definitions
                .iter()
                .filter(|d| d.group == crate::domain::attribute::AttributeGroup::Details)
                .count();
            let details_filled = definitions
                .iter()
                .filter(|d| {
                    d.group == crate::domain::attribute::AttributeGroup::Details
                        && attributes.contains_key(&d.key)
                })
                .count();
            let (drawings, drawings_approved_now, drawings_flagged_now, drawings_not_ready) =
                self.drawing_partition(session_id)?;
            let drawings_lines_missing = self.lines_missing_of(session_id, &drawings);
            let cleanup_check = self.cleanup_check(main.iter().chain(&condition))?;
            let item = self.store.item(item_id)?;
            items.push(PublishPreviewItem {
                session_id,
                name: if item.item_type.is_empty() {
                    item.title.clone()
                } else {
                    item.item_type.clone()
                },
                sku: item.sku,
                main,
                condition,
                main_thumbnails,
                condition_thumbnails,
                details_filled,
                details_total,
                unreviewed,
                announced_removals,
                create_item: link.is_none() && !details_only,
                n_withheld: suggestions.withheld.len(),
                conflicts: shown_conflicts(&suggestions, &all_definitions),
                details_only,
                drawings_sent: drawings.len(),
                drawings_approved_now,
                drawings_flagged_now,
                drawings_not_ready,
                drawings_lines_missing,
                cleanup_check,
            });
        }
        let mut preview = PublishPreview {
            items,
            summary: String::new(),
        };
        preview.summary = publish_summary(&preview);
        Ok(preview)
    }
    /// Confirms the publish of `session_ids` (07A MC-10, MC-A10). `shown` is what the popover
    /// showed per session; a session without an entry is compared as nothing withheld and no
    /// conflicts. The confirming transaction recomputes both from the rows it reads and refuses
    /// the whole confirmation (`SuggestionsChanged`, nothing written) when either differs.
    pub fn confirm(
        &self,
        session_ids: &[i64],
        summary_text: &str,
        shown: &[ShownSuggestions],
    ) -> Result<i64> {
        // PT (UCi): the trust is read once and used for the preview and the recheck below.
        let trusted = self.trusted();
        // H4 (MC-H3.6): a remote item (archived or shop-only) is confirmed details-only.
        let preview = self.preview_with(session_ids, &trusted)?;
        // 10D MC-27 §Revisions: refused, naming the photos, while any of them needs re-framing.
        let mut flagged = Vec::new();
        for p in &preview.items {
            flagged.extend(self.needs_review(&p.main, &p.condition)?);
        }
        if !flagged.is_empty() {
            return Err(Error::NeedsReview { photos: flagged });
        }
        let mut totals = HashMap::new();
        for p in &preview.items {
            let mut total = 0;
            for id in p.main.iter().chain(&p.condition) {
                total += self.store.composition(*id)?.kind.slots().len() as i64;
            }
            totals.insert(p.session_id, total);
        }
        let condition_key = self.condition_key()?;
        // Changelog 45 (P65): the stock a new item is created with, frozen with the confirmation.
        let mut stocks = HashMap::new();
        for p in &preview.items {
            if !p.create_item {
                continue;
            }
            if let Some(item_id) = self.store.session(p.session_id)?.session.item_id
                && let Some(choice) = self.item_stock(item_id)?
            {
                stocks.insert(p.session_id, choice);
            }
        }
        // MG7 (R-MG8): the photographer chosen on this Mac now is frozen into every item.
        let frozen_worker = self.work.get().and_then(|work| work.frozen_worker());
        // ID4 (PB.3): the sendable drawings, frozen in guide view order. MC-DI13: the last thing
        // read before the transaction, so that what is frozen is the present plan.
        let mut drawings = HashMap::new();
        for p in &preview.items {
            drawings.insert(p.session_id, self.drawing_partition(p.session_id)?.0);
        }
        let at = self.clock.now_ms();
        let mut run_id = 0;
        let mut item_ids = Vec::new();
        let mut approvals = Vec::new();
        self.store.transaction(&mut |tx| {
            item_ids.clear();
            approvals.clear();
            run_id = tx.insert_publish_run("shopify", at, summary_text)?;
            for p in &preview.items {
                let session = tx.session(p.session_id)?;
                let item = tx.item(
                    session
                        .item_id
                        .ok_or_else(|| Error::InvalidValue("unassigned".into()))?,
                )?;
                // MC-A10: read inside the confirming transaction, compared with what was shown.
                let (suggestions, definitions) = partition_in(tx, item.id, &trusted)?;
                let expected = shown
                    .iter()
                    .find(|s| s.session_id == p.session_id)
                    .cloned()
                    .unwrap_or_default();
                let mut expected_keys = expected.conflict_keys.clone();
                expected_keys.sort();
                expected_keys.dedup();
                let keys: Vec<String> = suggestions.pending.keys().cloned().collect();
                if expected.n_withheld != suggestions.withheld.len() || expected_keys != keys {
                    return Err(Error::SuggestionsChanged);
                }
                let pending: BTreeMap<String, Json> = shown_conflicts(&suggestions, &definitions)
                    .into_iter()
                    .map(|c| {
                        let key = c.key.clone();
                        serde_json::to_value(c).map(|v| (key, v))
                    })
                    .collect::<std::result::Result<_, _>>()
                    .map_err(|e| Error::InvalidData(e.to_string()))?;
                let attrs = suggestions.frozen;
                let photos = tx.photos(p.session_id)?;
                let classes: Vec<_> = photos
                    .iter()
                    .map(|photo| {
                        (
                            photo.classification,
                            photo.position,
                            photo.captured_at,
                            photo.id,
                        )
                    })
                    .collect();
                let current_main = frozen_main(&classes);
                let mut current_condition: Vec<(i64, i64)> = photos
                    .iter()
                    .filter(|photo| photo.classification == Classification::Condition)
                    .map(|photo| (photo.position.unwrap_or(0), photo.id))
                    .collect();
                current_condition.sort();
                let excluded: HashSet<i64> = condition_key
                    .as_ref()
                    .and_then(|key| {
                        attrs
                            .get(key)
                            .and_then(|v| v.get("excluded"))
                            .and_then(|v| serde_json::from_value::<Vec<i64>>(v.clone()).ok())
                    })
                    .unwrap_or_default()
                    .into_iter()
                    .collect();
                let current_condition: Vec<i64> = current_condition
                    .into_iter()
                    .map(|(_, id)| id)
                    .filter(|id| !excluded.contains(id))
                    .collect();
                // MC-H3.6 (H4 projection r0, L4): a details-only item freezes no photos, while an
                // archived item's cleared rows keep their classification: not compared.
                if !p.details_only && (current_main != p.main || current_condition != p.condition) {
                    return Err(Error::InvalidValue(
                        "publish preview changed; review again".into(),
                    ));
                }
                let sent = drawings
                    .get(&p.session_id)
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let approved = tx.illustrations_approve_for_publish(sent, at)?;
                // A drawing replaced since it was read: never dropped from the shop's list
                // without a word.
                if approved.kept.len() != sent.len() {
                    return Err(Error::InvalidValue(
                        "publish preview changed; review again".into(),
                    ));
                }
                if !approved.approved_now.is_empty() {
                    approvals.push((
                        p.session_id,
                        approved.approved_now.len(),
                        approved.flagged_now,
                    ));
                }
                // PT (UCi): a trusted title suggestion is accepted here, before the title is
                // frozen, so `items.title` (what is sent) follows it; no undo step.
                let title = if crate::services::attributes::accept_trusted_title(
                    tx, item.id, &trusted, at,
                )? {
                    tx.item(item.id)?.title
                } else {
                    item.title
                };
                let row = PublishItem {
                    id: 0,
                    run_id,
                    session_id: p.session_id,
                    create_item: p.create_item,
                    title,
                    frozen_item_type: item.item_type,
                    frozen_main: p.main.clone(),
                    frozen_condition: p.condition.clone(),
                    frozen_attributes: attrs,
                    frozen_attribute_origin: suggestions.origin,
                    // MC-A10: an item with pending keys starts at `held` (no job queued).
                    step: if pending.is_empty() {
                        PublishStep::Prepare
                    } else {
                        PublishStep::Held
                    },
                    pending_conflicts: pending,
                    resolved_attributes: Default::default(),
                    released_at: None,
                    announced_removals: p.announced_removals.clone(),
                    confirmed_change_seq: session.change_seq,
                    failed_step: None,
                    uploaded: 0,
                    total: totals.get(&p.session_id).copied().unwrap_or(0),
                    error: None,
                    export_run_id: None,
                    details_only: p.details_only,
                    frozen_illustrations: approved.kept,
                    frozen_worker: frozen_worker.clone(),
                };
                let held = row.step == PublishStep::Held;
                item_ids.push((tx.insert_publish_item(&row)?, p.session_id, held));
                // NE6 (MC-ND9 §2, R-N2): every photo of the frozen main and condition lists is
                // pinned in the confirmation's transaction (no engine call).
                if !p.details_only {
                    for id in p.main.iter().chain(&p.condition) {
                        crate::services::develop::DevelopService::pin_for_confirmation(tx, *id)?;
                    }
                }
            }
            Ok(())
        })?;
        for (session_id, approved, flagged) in approvals {
            self.events
                .emit(AppEvent::IllustrationsChanged { session_id });
            tracing::info!(
                "publish.drawings_approved session={session_id} approved={approved} flagged={flagged}"
            );
        }
        for (id, session_id, held) in item_ids {
            if let Some(choice) = stocks.get(&session_id) {
                self.store.set_publish_item_stock(id, choice)?;
            }
            // MC-A10: only the enqueue of a held item waits for its last resolution.
            if !held {
                self.store.enqueue_publish_item(id, at)?;
            }
        }
        Ok(run_id)
    }
    pub fn retry(&self, item_id: i64) -> Result<()> {
        let item = self.store.publish_item(item_id)?;
        if item.step != PublishStep::Failed {
            return Err(Error::InvalidValue("publish item is not failed".into()));
        }
        let step = item
            .failed_step
            .ok_or_else(|| Error::InvalidData("missing failed step".into()))?;
        let now = self.clock.now_ms();
        self.with_live(item_id, |live| {
            live.started_at = now;
            live.text.clear();
            live.error = item.error.clone();
            live.retried = true;
            live.cancel = false;
            live.upload_ms = 0;
            live.shopify_ms = 0;
        });
        self.store
            .set_publish_step(item_id, step, None, None, self.clock.now_ms())?;
        self.store
            .enqueue_publish_item(item_id, self.clock.now_ms())
    }
    pub fn notifications(&self, session_id: Option<i64>) -> Result<Vec<Notification>> {
        self.store.notifications(session_id)
    }

    fn emit(&self, item: &PublishItem, step: PublishStep) {
        self.events.emit(AppEvent::PublishProgress {
            session_id: item.session_id,
            item_id: item.id,
            step,
            uploaded: item.uploaded,
            total: item.total,
        });
    }
    pub fn run_item(&self, item_id: i64) -> Result<()> {
        let item = self.store.publish_item(item_id)?;
        if !active(item.step) {
            return Ok(());
        }
        if self.cancel_requested(item.id) {
            return self.finish_cancel(&item);
        }
        match item.step {
            PublishStep::Prepare => self.set_text(item.id, "Preparing outputs"),
            PublishStep::Update => self.set_text(item.id, "Updating the product"),
            PublishStep::Describe => self.set_text(item.id, "Writing the description"),
            _ => self.with_live(item.id, |_| ()),
        }
        if item.step == PublishStep::Prepare {
            self.emit(&item, PublishStep::Prepare);
        }
        if item.step == PublishStep::Upload && !self.upload_staging_current(&item)? {
            // M35: a staging folder from an earlier attempt that no longer matches the photos'
            // current outputs is rendered again (prepare) before anything is uploaded.
            let now = self.clock.now_ms();
            self.store
                .set_publish_step(item.id, PublishStep::Prepare, None, None, now)?;
            self.store.enqueue_publish_item(item.id, now)?;
            return Ok(());
        }
        let token = ConfirmedRun::from_persisted(self.store.as_ref(), item.run_id)?;
        let step_started = self.clock.now_ms();
        let outcome = match item.step {
            PublishStep::Prepare => self.prepare(&item, &token),
            PublishStep::Upload => self.upload(&item, &token),
            PublishStep::Update => self.update(&item, &token),
            PublishStep::Describe => Ok(true),
            _ => Ok(true),
        };
        let step_ms = (self.clock.now_ms() - step_started).max(0);
        match item.step {
            PublishStep::Upload => self.with_live(item.id, |live| live.upload_ms += step_ms),
            PublishStep::Update | PublishStep::Describe => {
                self.with_live(item.id, |live| live.shopify_ms += step_ms)
            }
            _ => {}
        }
        let next_is_done = matches!(item.step, PublishStep::Update | PublishStep::Describe);
        if self.cancel_requested(item.id) && !(next_is_done && matches!(outcome, Ok(true))) {
            // The step stopped at a safe point (or finished one); a cancel ends the item here.
            return self.finish_cancel(&item);
        }
        match outcome {
            Ok(false) => Err(Error::Timeout),
            Ok(true) => {
                let next = match item.step {
                    PublishStep::Prepare => PublishStep::Upload,
                    PublishStep::Upload => PublishStep::Update,
                    PublishStep::Update => PublishStep::Done,
                    _ => PublishStep::Done,
                };
                if next == PublishStep::Done {
                    // The staging export is swapped only after the confirmed run reaches done.
                    if let Some(export_id) = item.export_run_id {
                        let local = self.store.item(
                            self.store
                                .session(item.session_id)?
                                .session
                                .item_id
                                .unwrap(),
                        )?;
                        let key = folder_key(&local.sku)?;
                        let staging = self.export.staging_folder(&key, export_id);
                        if staging.exists()
                            && let Err(error) = self.export.publish_swap(&staging, &key, export_id)
                        {
                            self.store.set_publish_step(
                                item.id,
                                PublishStep::Failed,
                                Some(item.step),
                                Some(&error.to_string()),
                                self.clock.now_ms(),
                            )?;
                            self.emit(&item, PublishStep::Failed);
                            return Ok(());
                        }
                    }
                    let local_item_id = self.store.session(item.session_id)?.session.item_id;
                    let mut text = String::from("Published");
                    if self.condition_key()?.is_none() && !item.frozen_condition.is_empty() {
                        text.push_str(&format!(
                            ". Condition photos not published: field {} not found in the shop",
                            self.commerce.condition_photos_key()
                        ));
                    }
                    if let Some(sentence) = self.drawings_not_published(&item)? {
                        text.push_str(&format!(
                            ". Dimension drawings were not published: {sentence}"
                        ));
                    }
                    // MG7 (MC-MG12 §1): the completion row, built by core, committed with
                    // the success or not at all.
                    let completion = match (self.work.get(), local_item_id) {
                        (Some(work), Some(local)) => crate::services::work::outbox::new_completion(
                            work.as_ref(),
                            item.frozen_worker.as_deref(),
                            item.session_id,
                            local,
                        )?,
                        _ => None,
                    };
                    self.store.complete_publish_item(
                        item.id,
                        self.clock.now_ms(),
                        &text,
                        completion.as_ref(),
                    )?;
                    self.log_timing(&item);
                    self.with_live(item.id, |live| {
                        live.error = None;
                        live.retried = false;
                        live.text.clear();
                    });
                    // MC-28 §Master: the session's masters are released once its publish
                    // completes and the session is not dirty.
                    if !self.store.session(item.session_id)?.dirty
                        && let Err(error) = self.export.release_masters(item.session_id)
                    {
                        tracing::warn!(%error, "masters not released after publish");
                    }
                } else {
                    self.store
                        .set_publish_step(item.id, next, None, None, self.clock.now_ms())?;
                    self.store
                        .enqueue_publish_item(item.id, self.clock.now_ms())?;
                }
                self.emit(&item, next);
                if item.step == PublishStep::Prepare {
                    // P69 (changelog 47): while this item uploads, Capture One renders the next
                    // item's masters (at most one item ahead).
                    self.start_next_in_batch(&item);
                }
                Ok(())
            }
            Err(error) => {
                let text = error.to_string();
                self.with_live(item.id, |live| live.error = Some(text.clone()));
                self.store.set_publish_step(
                    item.id,
                    PublishStep::Failed,
                    Some(item.step),
                    Some(&text),
                    self.clock.now_ms(),
                )?;
                self.emit(&item, PublishStep::Failed);
                Ok(())
            }
        }
    }
    /// Creates the platform item: with the frozen stock when the confirmation carried one
    /// (changelog 45), whose values then become the remembered default.
    fn create_item(
        &self,
        run: &ConfirmedRun,
        item: &PublishItem,
        local: &crate::domain::item::Item,
    ) -> Result<String> {
        let Some(stock) = self.store.publish_item_stock(item.id)? else {
            return self.commerce.item_create(
                run,
                &local.sku,
                local.barcode.as_deref(),
                &item.title,
                &item.frozen_item_type,
            );
        };
        let (remote, outcome) = self.commerce.item_create_stocked(
            run,
            &local.sku,
            local.barcode.as_deref(),
            &item.title,
            &item.frozen_item_type,
            &stock,
        )?;
        match &outcome {
            StockOutcome::Tracked { verified } => {
                tracing::info!(
                    location = stock.location_name,
                    quantity = stock.quantity,
                    verified,
                    "item created with stock"
                );
                // The values used become the default for the next new item.
                if let Some(defaults) = self.defaults()
                    && let Err(error) = defaults.remember(&stock)
                {
                    tracing::warn!(%error, "stock default not remembered");
                }
            }
            StockOutcome::Untracked { reason } => {
                tracing::warn!(reason, "item created without stock tracking")
            }
        }
        Ok(remote)
    }
    /// Whether the staging folder the upload step would read still holds the current outputs.
    fn upload_staging_current(&self, item: &PublishItem) -> Result<bool> {
        let Some(export_id) = item.export_run_id else {
            return Ok(true);
        };
        let session = self.store.session(item.session_id)?;
        let Some(item_id) = session.session.item_id else {
            return Ok(true);
        };
        let key = folder_key(&self.store.item(item_id)?.sku)?;
        let main = self.selected(item.session_id, &item.frozen_main)?;
        let condition = self.selected(item.session_id, &item.frozen_condition)?;
        self.staging_current(
            &self.export.staging_folder(&key, export_id),
            &key,
            &main,
            &condition,
        )
    }
    fn prepare(&self, item: &PublishItem, run: &ConfirmedRun) -> Result<bool> {
        // MC-H3.6: a details-only item stages no export and touches no link; it waits for no
        // other item's prepare either (it stages nothing; H4 projection r0, L21).
        if item.details_only {
            return Ok(true);
        }
        let local = self.store.item(
            self.store
                .session(item.session_id)?
                .session
                .item_id
                .unwrap(),
        )?;
        let main = self.selected(item.session_id, &item.frozen_main)?;
        let condition = self.selected(item.session_id, &item.frozen_condition)?;
        // 10D MC-27 §Revisions: a photo flagged after confirmation fails the item here, before
        // any remote write; Retry re-runs prepare.
        let flagged = self.needs_review(&main, &condition)?;
        if !flagged.is_empty() {
            return Err(Error::NeedsReview { photos: flagged });
        }
        // P69 (changelog 47): in a batch an item starts once the item before it has left its
        // prepare step (or started this one's export ahead): at most one item ahead.
        let started_ahead = self
            .exports
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .contains_key(&item.id);
        if !started_ahead && self.earlier_in_prepare(item)? {
            return Ok(false);
        }
        let shopify_started = self.clock.now_ms();
        if self.store.item_link(local.id, "shopify")?.is_none() {
            let matches = self.commerce.item_search(&local.sku)?;
            let remote = match matches.len() {
                0 => self.create_item(run, item, &local)?,
                1 => matches[0].external_id.clone(),
                _ => return Err(Error::SeveralProductsCarrySku { sku: local.sku }),
            };
            self.store
                .transaction(&mut |tx| tx.insert_item_link(local.id, "shopify", &remote, None))?;
            let shopify_ms = (self.clock.now_ms() - shopify_started).max(0);
            self.with_live(item.id, |live| live.shopify_ms += shopify_ms);
        }
        for id in main.iter().chain(&condition) {
            match IntegrityCheck::new(self.store.as_ref()).verify(*id)? {
                Integrity::Ok => {}
                Integrity::RawChanged => return Err(Error::RawChanged { photo_id: *id }),
                Integrity::RawMissing => return Err(Error::RawMissing { photo_id: *id }),
            }
        }
        let key = folder_key(&local.sku)?;
        let export_id = self.ensure_export(item, &key, &main, &condition)?;
        if self.store.job(export_id)?.status != "done" {
            return Ok(false);
        }
        let staging = self.export.staging_folder(&key, export_id);
        let manifest = read_manifest(&staging)
            .map(|(_, entries)| entries)
            .unwrap_or_default();
        let condition_role = format!("attribute:{}", self.condition_key()?.unwrap_or_default());
        let now = self.clock.now_ms();
        for (ids, role) in [(&main, "gallery"), (&condition, condition_role.as_str())] {
            for id in ids.iter() {
                // 10D MC-29 §Links: a slot the photo no longer has is retired (its id stays own).
                let slots = self.store.composition(*id)?.kind.slots();
                self.store
                    .retire_photo_links(local.id, *id, role, slots, now)?;
            }
        }
        for output in self.outputs(&key, &main, &condition)? {
            let role = match output.group {
                ExportGroup::Main => "gallery",
                ExportGroup::Condition => condition_role.as_str(),
            };
            let id = output.photo_id;
            let hash = sha256_file(&staging.join(&output.name))?;
            let composition_rev = manifest
                .get(&output.name)
                .map(|entry| entry.composition_rev)
                .ok_or(Error::UploadIncomplete)?;
            let export_gen = self.store.export_retouch_gen(export_id, id)?.unwrap_or(0);
            let mut link = self
                .store
                .photo_link(id, local.id, role, output.slot)?
                .unwrap_or(PhotoLink {
                    photo_id: id,
                    item_id: local.id,
                    role: role.to_string(),
                    slot: output.slot,
                    external_id: None,
                    upload_state: "none".into(),
                    export_sha256: None,
                    superseded_ids: Vec::new(),
                    revision: 0,
                    retouch_gen: export_gen,
                    composition_rev,
                });
            if link.upload_state == "retired" {
                // A slot the photo has again (Normal → Split → Normal) is uploaded anew under its
                // revision; the retired media id stays own as a superseded id, never adopted.
                if let Some(old_id) = link.external_id.take() {
                    link.superseded_ids.push(old_id);
                }
                link.upload_state = "none".into();
            }
            let replaced = replacement_candidates(
                &[link.clone()],
                &HashMap::from([(id, export_gen)]),
                &HashMap::from([(id, composition_rev)]),
            )
            .contains(&id)
                // A link whose remote media may already exist from an earlier staging (staged,
                // uploaded, attached) and whose recorded generation or revision is older than
                // the staged file's holds a stale rendering: replace it like a ready link, so
                // the stale media is never adopted and reconciliation removes it.
                || (matches!(link.upload_state.as_str(), "staged" | "uploaded" | "attached")
                    && (link.composition_rev < composition_rev || link.retouch_gen < export_gen));
            if replaced {
                if let Some(old_id) = link.external_id.take() {
                    link.superseded_ids.push(old_id);
                }
                link.revision += 1;
                link.upload_state = "none".into();
            }
            if link.upload_state != "ready" {
                // What this link will upload: the staged file's generation and revision.
                link.retouch_gen = export_gen;
                link.composition_rev = composition_rev;
            }
            link.export_sha256 = Some(hash);
            if link.upload_state == "none" && !replaced {
                link.upload_state = "exported".into();
            }
            self.store.upsert_photo_link(&link, now)?;
        }
        Ok(true)
    }
    /// The export of this attempt: the one still rendering, a staging folder that still holds
    /// the current outputs, or a new staged export (any earlier staging folder discarded).
    fn ensure_export(
        &self,
        item: &PublishItem,
        key: &str,
        main: &[i64],
        condition: &[i64],
    ) -> Result<i64> {
        let mut exports = self
            .exports
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        let known = exports.get(&item.id).copied();
        if let Some(id) = known.filter(|id| self.export.has_run(*id)) {
            // The export of this attempt is still rendering.
            return Ok(id);
        }
        if let Some(id) =
            known.filter(|id| self.store.job(*id).is_ok_and(|job| job.status == "failed"))
        {
            exports.remove(&item.id);
            let reason = self.store.job(id)?.error.unwrap_or_default();
            // Changelog 45 (P65): waited 10 minutes for Capture One: the sentence as is.
            if let Some(sentence) = reason.strip_prefix(EDITOR_WAIT_EXPIRED) {
                return Err(Error::EditorWaitExpired(sentence.to_string()));
            }
            // 10M MC-ND14 §4: Capture One stayed absent for the whole wait.
            if reason == Error::CaptureOneNeeded.code() {
                return Err(Error::CaptureOneNeeded);
            }
            return Err(Error::Provider(format!("export failed: {reason}")));
        }
        if let Some(id) = known.or(item.export_run_id).filter(|id| {
            self.staging_current(&self.export.staging_folder(key, *id), key, main, condition)
                .unwrap_or(false)
        }) {
            exports.insert(item.id, id);
            return Ok(id);
        }
        for old in known.into_iter().chain(item.export_run_id) {
            let _ = self
                .export
                .discard_staging(&self.export.staging_folder(key, old));
        }
        let id = self
            .export
            .run_staged(item.session_id, main, condition, &item.run_attributes())?
            .0;
        self.store.set_publish_export(item.id, id)?;
        exports.insert(item.id, id);
        Ok(id)
    }
    /// P69: whether an earlier item of the same confirmed run is still in its prepare step.
    fn earlier_in_prepare(&self, item: &PublishItem) -> Result<bool> {
        for id in self.store.active_publish_items()? {
            if id >= item.id {
                continue;
            }
            let other = self.store.publish_item(id)?;
            if other.run_id == item.run_id && other.step == PublishStep::Prepare {
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// P69 (changelog 47): the item after `item` in its batch, still in its prepare step, starts
    /// its export now, so Capture One renders its missing masters while `item` uploads. Nothing
    /// is started for a photo that needs re-framing or whose RAW changed; that item's own
    /// prepare step reports it.
    fn start_next_in_batch(&self, item: &PublishItem) {
        let next = match self.store.active_publish_items() {
            Ok(ids) => ids
                .into_iter()
                .filter(|id| *id > item.id)
                .filter_map(|id| self.store.publish_item(id).ok())
                .filter(|other| other.run_id == item.run_id && other.step == PublishStep::Prepare)
                .min_by_key(|other| other.id),
            Err(error) => {
                tracing::warn!(%error, "next batch item not read");
                return;
            }
        };
        let Some(next) = next else {
            return;
        };
        if self.cancel_requested(next.id) {
            return;
        }
        if let Err(error) = self.start_export_ahead(&next) {
            tracing::info!(%error, item = next.id, "next batch item's export not started ahead");
        }
    }
    fn start_export_ahead(&self, item: &PublishItem) -> Result<()> {
        let Some(item_id) = self.store.session(item.session_id)?.session.item_id else {
            return Ok(());
        };
        let local = self.store.item(item_id)?;
        let main = self.selected(item.session_id, &item.frozen_main)?;
        let condition = self.selected(item.session_id, &item.frozen_condition)?;
        if !self.needs_review(&main, &condition)?.is_empty() {
            return Ok(());
        }
        for id in main.iter().chain(&condition) {
            if IntegrityCheck::new(self.store.as_ref()).verify(*id)? != Integrity::Ok {
                return Ok(());
            }
        }
        let id = self.ensure_export(item, &folder_key(&local.sku)?, &main, &condition)?;
        tracing::info!(
            item = item.id,
            export = id,
            "next batch item's export started ahead"
        );
        Ok(())
    }
    /// P69 (changelog 47): one INFO line per published item with the time of each step.
    fn log_timing(&self, item: &PublishItem) {
        let live = self
            .live
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&item.id)
            .cloned()
            .unwrap_or_default();
        let sku = self
            .store
            .session(item.session_id)
            .ok()
            .and_then(|s| s.session.item_id)
            .and_then(|id| self.store.item(id).ok())
            .map(|local| local.sku)
            .unwrap_or_default();
        let photos = self
            .selected(item.session_id, &item.frozen_main)
            .map(|m| m.len())
            .unwrap_or(0)
            + self
                .selected(item.session_id, &item.frozen_condition)
                .map(|c| c.len())
                .unwrap_or(0);
        // A staging folder reused from an earlier attempt needed no master at all.
        let export = item
            .export_run_id
            .and_then(|id| self.export.timing(id))
            .unwrap_or(crate::services::export::ExportTiming {
                masters_ms: 0,
                outputs_ms: 0,
                masters_ready: photos,
                masters_total: photos,
            });
        let total_ms = if live.started_at > 0 {
            (self.clock.now_ms() - live.started_at).max(0)
        } else {
            0
        };
        tracing::info!(
            "publish.timing item={sku} masters_ms={} outputs_ms={} upload_ms={} shopify_ms={} total_ms={total_ms} masters_reused={}/{}",
            export.masters_ms,
            export.outputs_ms,
            live.upload_ms,
            live.shopify_ms,
            export.masters_ready,
            export.masters_total,
        );
    }
    /// 07A MC-11 upload (P64): per group (main, then condition), the links not yet `ready` are
    /// adopted when the platform already holds their file (by name), polled when attached, and
    /// otherwise reserved together, uploaded in waves of `PARALLEL_UPLOADS` in parallel, each
    /// wave registered in one request and polled to ready. Every remote effect is recorded before
    /// the next request; a cancel stops before the next upload or mutation (changelog 44).
    fn upload(&self, item: &PublishItem, run: &ConfirmedRun) -> Result<bool> {
        // MC-H3.6: no photo is uploaded for a details-only item (its total is 0); its dimension
        // drawings are (ID4, PB.4).
        if item.details_only {
            return self.upload_drawings(item, run);
        }
        let local = self.store.item(
            self.store
                .session(item.session_id)?
                .session
                .item_id
                .unwrap(),
        )?;
        let remote = self
            .store
            .item_link(local.id, "shopify")?
            .ok_or(Error::UploadIncomplete)?
            .external_id;
        let key = folder_key(&local.sku)?;
        let export_id = item.export_run_id.ok_or(Error::UploadIncomplete)?;
        let staging = self.export.staging_folder(&key, export_id);
        let main = self.selected(item.session_id, &item.frozen_main)?;
        let condition = self.selected(item.session_id, &item.frozen_condition)?;
        let outputs = self.outputs(&key, &main, &condition)?;
        let total = outputs.len() as i64;
        let condition_key = self.condition_key()?;
        let condition_role = format!("attribute:{}", condition_key.clone().unwrap_or_default());
        let mut uploaded = 0;
        // 10D MC-29: one upload per output, main then condition, a split's Left then Right;
        // retired links are not outputs, so they are never uploaded or counted.
        for group in [ExportGroup::Main, ExportGroup::Condition] {
            if group == ExportGroup::Condition && condition_key.is_none() {
                continue;
            }
            let (role, words) = match group {
                ExportGroup::Main => ("gallery", "main"),
                ExportGroup::Condition => (condition_role.as_str(), "condition"),
            };
            let group_outputs: Vec<&Output> = outputs.iter().filter(|o| o.group == group).collect();
            let group_total = group_outputs.len();
            let mut done = 0;
            let mut work: Vec<(&Output, PhotoLink, String)> = Vec::new();
            for output in group_outputs {
                // Safety recheck immediately before any remote write.
                let photo = self.store.photo(output.photo_id)?;
                if photo.session_id != item.session_id
                    || photo.classification == Classification::Deleted
                {
                    continue;
                }
                let link = self
                    .store
                    .photo_link(output.photo_id, local.id, role, output.slot)?
                    .ok_or(Error::UploadIncomplete)?;
                if link.upload_state == "ready" {
                    uploaded += 1;
                    done += 1;
                    continue;
                }
                let stem =
                    upload_name::stem(&local.folder_key, &photo.uid, output.slot, link.revision);
                work.push((output, link, stem));
            }
            if work.is_empty() {
                continue;
            }
            if self.cancel_requested(item.id) {
                return Ok(false);
            }
            // MC-11 adoption: a file the platform already holds under the link's upload name
            // (created before a crash recorded it) is adopted, never uploaded again.
            self.set_text(item.id, "Checking Shopify");
            let gallery = if group == ExportGroup::Main {
                let media = self.commerce.list_media(&remote)?;
                if media.iter().any(Self::unnamed_processing) {
                    return Ok(false);
                }
                media
            } else {
                Vec::new()
            };
            for (_, link, stem) in work.iter_mut() {
                if link.external_id.is_some() {
                    continue;
                }
                let files;
                let candidates = if group == ExportGroup::Main {
                    &gallery
                } else if matches!(link.upload_state.as_str(), "staged" | "uploaded") {
                    // P64: only a link whose upload reached the platform can have a file there;
                    // it is looked up by name (never by listing the shop's files).
                    files = self.commerce.list_files_by_name(stem)?;
                    if files.iter().any(Self::unnamed_processing) {
                        return Ok(false);
                    }
                    &files
                } else {
                    continue;
                };
                if let Some(found) = candidates.iter().find(|m| {
                    !link.superseded_ids.contains(&m.id)
                        && m.filename
                            .as_deref()
                            .is_some_and(|name| upload_name::matches(stem, name))
                }) {
                    link.external_id = Some(found.id.clone());
                    link.upload_state = "attached".into();
                    self.store.upsert_photo_link(link, self.clock.now_ms())?;
                }
            }
            let progress_text =
                |done: usize| format!("Uploading {words} photos {done} of {group_total}");
            // Attached before this attempt (or adopted above): poll to ready.
            for (_, link, _) in work.iter_mut() {
                if link.external_id.is_none() {
                    continue;
                }
                if self.cancel_requested(item.id) {
                    return Ok(false);
                }
                self.set_text(item.id, progress_text(done));
                self.mark_ready(item, link, group, &mut uploaded, total)?;
                done += 1;
            }
            let pending: Vec<usize> = (0..work.len())
                .filter(|&i| work[i].1.external_id.is_none())
                .collect();
            if pending.is_empty() {
                continue;
            }
            if self.cancel_requested(item.id) {
                return Ok(false);
            }
            self.set_text(item.id, progress_text(done));
            let mut files = Vec::with_capacity(pending.len());
            for &i in &pending {
                let size = std::fs::metadata(staging.join(&work[i].0.name))?.len();
                files.push((work[i].2.clone(), size));
            }
            let targets = self.commerce.staged_uploads_create_many(run, &files)?;
            if targets.len() != pending.len() {
                return Err(Error::Provider(format!(
                    "{} upload targets reserved for {} files",
                    targets.len(),
                    pending.len()
                )));
            }
            for &i in &pending {
                work[i].1.upload_state = "staged".into();
                self.store
                    .upsert_photo_link(&work[i].1, self.clock.now_ms())?;
            }
            for wave in upload_waves(pending.len()) {
                if self.cancel_requested(item.id) {
                    return Ok(false);
                }
                let results: Vec<Result<()>> = std::thread::scope(|scope| {
                    let handles: Vec<_> = wave
                        .clone()
                        .map(|k| {
                            let path = staging.join(&work[pending[k]].0.name);
                            let target = &targets[k];
                            let commerce = &self.commerce;
                            scope.spawn(move || -> Result<()> {
                                let bytes = std::fs::read(path)?;
                                commerce.upload(run, target, &bytes)
                            })
                        })
                        .collect();
                    handles
                        .into_iter()
                        .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                        .collect()
                });
                let mut sent = Vec::new();
                let mut failure = None;
                for (k, result) in wave.clone().zip(results) {
                    match result {
                        Ok(()) => {
                            let link = &mut work[pending[k]].1;
                            link.upload_state = "uploaded".into();
                            self.store.upsert_photo_link(link, self.clock.now_ms())?;
                            sent.push(k);
                        }
                        Err(error) => {
                            failure.get_or_insert(error);
                        }
                    }
                }
                // One registration request for the wave's uploaded files; none after a cancel
                // (the next publish uploads them again; nothing exists on the platform yet).
                if !sent.is_empty() && !self.cancel_requested(item.id) {
                    let ids = if group == ExportGroup::Main {
                        let urls: Vec<String> = sent
                            .iter()
                            .map(|&k| targets[k].resource_url.clone())
                            .collect();
                        self.commerce.product_create_media_many(
                            run,
                            &remote,
                            &urls,
                            &local.title,
                        )?
                    } else {
                        let files: Vec<(String, String)> = sent
                            .iter()
                            .map(|&k| {
                                (targets[k].resource_url.clone(), targets[k].filename.clone())
                            })
                            .collect();
                        self.commerce.file_create_many(run, &files)?
                    };
                    if ids.len() != sent.len() {
                        return Err(Error::Provider(format!(
                            "{} files registered for {} uploads",
                            ids.len(),
                            sent.len()
                        )));
                    }
                    for (&k, id) in sent.iter().zip(ids) {
                        let link = &mut work[pending[k]].1;
                        link.external_id = Some(id);
                        link.upload_state = "attached".into();
                        self.store.upsert_photo_link(link, self.clock.now_ms())?;
                    }
                }
                if let Some(error) = failure {
                    return Err(error);
                }
                for &k in &sent {
                    if self.cancel_requested(item.id) {
                        return Ok(false);
                    }
                    let link = &mut work[pending[k]].1;
                    self.mark_ready(item, link, group, &mut uploaded, total)?;
                    done += 1;
                    self.set_text(item.id, progress_text(done));
                }
            }
        }
        // ID4 (PB.4): the dimension drawings, after the condition photos.
        self.upload_drawings(item, run)
    }

    /// ID4 (PB.2): the health sentence when the item froze drawings but the shop has no file-list
    /// field for the key (the drawings were skipped); `None` otherwise.
    fn drawings_not_published(&self, item: &PublishItem) -> Result<Option<String>> {
        let Some(key) = self.drawings_key_set() else {
            return Ok(None);
        };
        if item.frozen_illustrations.is_empty() {
            return Ok(None);
        }
        let mut definitions = Vec::new();
        self.store.transaction(&mut |tx| {
            definitions = tx.attribute_definitions("shopify")?;
            Ok(())
        })?;
        Ok(match drawings_field_status(&definitions, &key) {
            DrawingsFieldStatus::Missing => Some(drawings_field_sentence(&key, false)),
            DrawingsFieldStatus::NotFileList => Some(drawings_field_sentence(&key, true)),
            DrawingsFieldStatus::Found | DrawingsFieldStatus::Unset => None,
        })
    }

    /// ID4 (PB.4): each frozen drawing without a `ready` link for its file is staged as
    /// `<stem>.<ending>` with its media type, both from the frozen format (MC-DI13: an item frozen
    /// without one sends WebP), uploaded, registered as a file and polled ready, one drawing after
    /// the other; a link already holding a file (or a file found under its name after a crash) is
    /// not uploaded again. Skipped while the key is not a file list in the shop.
    fn upload_drawings(&self, item: &PublishItem, run: &ConfirmedRun) -> Result<bool> {
        if item.frozen_illustrations.is_empty() {
            return Ok(true);
        }
        let (Some(key), Some(source)) = (self.drawings_key()?, self.drawings.get().cloned()) else {
            return Ok(true);
        };
        let local = self.store.item(
            self.store
                .session(item.session_id)?
                .session
                .item_id
                .ok_or(Error::UploadIncomplete)?,
        )?;
        let role = format!("attribute:{key}");
        let mut work: Vec<(IllustrationLink, String, PathBuf, UploadFormat)> = Vec::new();
        for (frozen, view_index) in self.frozen_drawings(item)? {
            let link = self
                .store
                .illustration_link(frozen.illustration_id, INTEGRATION, &frozen.webp_sha)?
                .unwrap_or_else(|| IllustrationLink {
                    illustration_id: frozen.illustration_id,
                    integration: INTEGRATION.into(),
                    item_id: local.id,
                    role: role.clone(),
                    webp_sha: frozen.webp_sha.clone(),
                    external_id: None,
                    upload_state: "pending".into(),
                });
            if link.upload_state == "ready" {
                continue;
            }
            let stem =
                upload_name::illustration_stem(&local.folder_key, view_index, &frozen.webp_sha);
            work.push((
                link,
                stem,
                source.delivered_path(&frozen.webp_sha, frozen.format),
                frozen.format.into(),
            ));
        }
        let total = work.len();
        for (done, (link, stem, path, format)) in work.iter_mut().enumerate() {
            let format = *format;
            if self.cancel_requested(item.id) {
                return Ok(false);
            }
            self.set_text(
                item.id,
                format!("Uploading dimension drawings {done} of {total}"),
            );
            if link.external_id.is_none()
                && matches!(link.upload_state.as_str(), "staged" | "uploaded")
            {
                // MC-11 adoption: a file created before a crash recorded it is not uploaded again.
                let files = self.commerce.list_files_by_name(stem)?;
                if files.iter().any(Self::unnamed_processing) {
                    return Ok(false);
                }
                if let Some(found) = files.iter().find(|m| {
                    m.filename
                        .as_deref()
                        .is_some_and(|name| upload_name::matches_as(stem, format, name))
                }) {
                    link.external_id = Some(found.id.clone());
                    link.upload_state = "attached".into();
                    self.store
                        .upsert_illustration_link(link, self.clock.now_ms())?;
                }
            }
            if link.external_id.is_none() {
                let bytes = std::fs::read(&*path)?;
                let targets = self.commerce.staged_uploads_create_as(
                    run,
                    &[(stem.clone(), bytes.len() as u64)],
                    format,
                )?;
                let [target] = targets.as_slice() else {
                    return Err(Error::Provider(format!(
                        "{} upload targets reserved for 1 file",
                        targets.len()
                    )));
                };
                link.upload_state = "staged".into();
                self.store
                    .upsert_illustration_link(link, self.clock.now_ms())?;
                self.commerce.upload(run, target, &bytes)?;
                link.upload_state = "uploaded".into();
                self.store
                    .upsert_illustration_link(link, self.clock.now_ms())?;
                if self.cancel_requested(item.id) {
                    return Ok(false);
                }
                let ids = self.commerce.file_create_many(
                    run,
                    &[(target.resource_url.clone(), target.filename.clone())],
                )?;
                let [id] = ids.as_slice() else {
                    return Err(Error::Provider(format!(
                        "{} files registered for 1 upload",
                        ids.len()
                    )));
                };
                link.external_id = Some(id.clone());
                link.upload_state = "attached".into();
                self.store
                    .upsert_illustration_link(link, self.clock.now_ms())?;
            }
            let external = link.external_id.as_deref().ok_or(Error::UploadIncomplete)?;
            self.commerce.poll_file(external)?;
            link.upload_state = "ready".into();
            self.store
                .upsert_illustration_link(link, self.clock.now_ms())?;
        }
        Ok(true)
    }
    /// A platform file still processing whose name is not readable yet (SV-2): wait for it.
    fn unnamed_processing(m: &crate::domain::publish::RemoteMedia) -> bool {
        m.filename.is_none()
            && matches!(
                m.status,
                crate::domain::publish::RemoteMediaStatus::Processing
                    | crate::domain::publish::RemoteMediaStatus::Uploaded
            )
    }
    /// Polls an attached link's media or file to ready, records it and the item's progress.
    fn mark_ready(
        &self,
        item: &PublishItem,
        link: &mut PhotoLink,
        group: ExportGroup,
        uploaded: &mut i64,
        total: i64,
    ) -> Result<()> {
        let external = link.external_id.as_deref().ok_or(Error::UploadIncomplete)?;
        if group == ExportGroup::Main {
            self.commerce.poll_media_ready(external)?;
        } else {
            self.commerce.poll_file(external)?;
        }
        link.upload_state = "ready".into();
        self.store.upsert_photo_link(link, self.clock.now_ms())?;
        *uploaded += 1;
        self.store.set_publish_progress(item.id, *uploaded, total)?;
        self.events.emit(AppEvent::PublishProgress {
            session_id: item.session_id,
            item_id: item.id,
            step: PublishStep::Upload,
            uploaded: *uploaded,
            total,
        });
        Ok(())
    }
    fn update(&self, item: &PublishItem, run: &ConfirmedRun) -> Result<bool> {
        let local = self.store.item(
            self.store
                .session(item.session_id)?
                .session
                .item_id
                .unwrap(),
        )?;
        let external = self
            .store
            .item_link(local.id, "shopify")?
            .ok_or(Error::UploadIncomplete)?
            .external_id;
        // MC-H3.6: a details-only item skips the whole gallery block (no reconcile, delete,
        // reorder or readback).
        if !item.details_only && !self.update_gallery(item, run, &local, &external)? {
            return Ok(false);
        }
        self.update_details(item, run, &local, &external)
    }

    /// MC-12 / 10D MC-29: the gallery reconciled, reordered and read back; `false` when a cancel
    /// stopped it at a safe point.
    fn update_gallery(
        &self,
        item: &PublishItem,
        run: &ConfirmedRun,
        local: &crate::domain::item::Item,
        external: &str,
    ) -> Result<bool> {
        let external = external.to_owned();
        // MC-12 `D`: one ready link per main output, in order (10D MC-29 §Gallery and cover).
        let mut desired = Vec::new();
        for id in self.selected(item.session_id, &item.frozen_main)? {
            for slot in self.store.composition(id)?.kind.slots() {
                let link = self
                    .store
                    .photo_link(id, local.id, "gallery", *slot)?
                    .ok_or(Error::UploadIncomplete)?;
                if link.upload_state != "ready" {
                    return Err(Error::UploadIncomplete);
                }
                desired.push(link.external_id.ok_or(Error::UploadIncomplete)?);
            }
        }
        let current_media = self.commerce.list_media(&external)?;
        let current: Vec<String> = current_media.iter().map(|m| m.id.clone()).collect();
        let mut own = HashSet::new();
        let mut stems = Vec::new();
        for link in self.store.photo_links_for_item(local.id)? {
            if link.role == "gallery" {
                // Retired links included: their media is own and is removed here.
                own.extend(link.external_id);
                own.extend(link.superseded_ids);
                let uid = self.store.photo(link.photo_id)?.uid;
                for revision in 0..=link.revision {
                    stems.push(upload_name::stem(
                        &local.folder_key,
                        &uid,
                        link.slot,
                        revision,
                    ));
                }
            }
        }
        for media in &current_media {
            if media
                .filename
                .as_deref()
                .is_some_and(|name| stems.iter().any(|stem| upload_name::matches(stem, name)))
            {
                own.insert(media.id.clone());
            }
        }
        let announced: HashSet<String> = item.announced_removals.iter().cloned().collect();
        let plan = reconcile::plan(&desired, &current, &own, &announced)
            .map_err(|reconcile::ReconcileError::Foreign(n)| Error::ForeignMediaAdded { n })?;
        if self.cancel_requested(item.id) {
            return Ok(false);
        }
        if !plan.deletes.is_empty() {
            self.commerce.product_delete_media(
                run,
                &external,
                &plan.deletes.into_iter().collect::<Vec<_>>(),
            )?;
        }
        if self.cancel_requested(item.id) {
            return Ok(false);
        }
        let job = self
            .commerce
            .product_reorder_media(run, &external, &desired)?;
        self.commerce.poll_job(&job)?;
        let readback: Vec<_> = self
            .commerce
            .list_media(&external)?
            .into_iter()
            .map(|m| m.id)
            .collect();
        if readback != desired {
            return Err(Error::GalleryVerification);
        }
        Ok(true)
    }

    /// MC-13 and the rest of the update step: attributes, type, title, tags, description, search
    /// texts. For a details-only item the condition-photos value is never written (MC-H3.6).
    fn update_details(
        &self,
        item: &PublishItem,
        run: &ConfirmedRun,
        local: &crate::domain::item::Item,
        external: &str,
    ) -> Result<bool> {
        let external = external.to_owned();
        // MC-13: compare typed values, write only confirmed differences, then verify the same keys.
        let mut definitions = Vec::new();
        self.store.transaction(&mut |tx| {
            definitions = tx.attribute_definitions("shopify")?;
            Ok(())
        })?;
        let links: HashMap<_, _> = self
            .store
            .definition_links("shopify")?
            .into_iter()
            .collect();
        let remote_values = self.commerce.attributes_read(&external)?;
        // MC-A10: the frozen list with each resolved key's value; "no value" keys are left out.
        let mut attributes = item.run_attributes();
        if item.details_only {
            // MC-H3.6: no media-list value (the condition photos) is part of a details-only write,
            // even when the frozen attributes hold its key.
            attributes.remove(self.commerce.condition_photos_key());
            attributes.retain(|key, _| {
                !definitions
                    .iter()
                    .any(|d| &d.key == key && d.core_type == CoreType::MediaList)
            });
        }
        // ID4 (PB.5): the drawings list is derived from the frozen drawings, never a form value.
        let drawings_key = self.drawings_key()?;
        if let Some(key) = &drawings_key {
            attributes.remove(key);
        }
        let mut changes = write_set(&attributes, &definitions, &remote_values);
        if let Some(key) = self.condition_key()?.filter(|_| !item.details_only) {
            let selected = self.selected(item.session_id, &item.frozen_condition)?;
            if !selected.is_empty() || attributes.contains_key(&key) {
                // 10D MC-29 §Damage report: the selected condition outputs in order.
                let mut ids = Vec::new();
                for photo_id in selected {
                    for slot in self.store.composition(photo_id)?.kind.slots() {
                        let link = self
                            .store
                            .photo_link(photo_id, local.id, &format!("attribute:{key}"), *slot)?
                            .ok_or(Error::UploadIncomplete)?;
                        if link.upload_state != "ready" {
                            return Err(Error::UploadIncomplete);
                        }
                        ids.push(link.external_id.ok_or(Error::UploadIncomplete)?);
                    }
                }
                let value = serde_json::json!(ids);
                if !remote_values.iter().any(|(k, v)| k == &key && v == &value) {
                    changes.push((key, value));
                }
            }
        }
        // ID4 (PB.5): beside the damage report, the frozen drawings' files in frozen order;
        // written only when the shop's list differs. An empty frozen list writes nothing.
        if let Some(key) = drawings_key.as_ref() {
            let mut ids = Vec::new();
            for (frozen, _) in self.frozen_drawings(item)? {
                let link = self
                    .store
                    .illustration_link(frozen.illustration_id, INTEGRATION, &frozen.webp_sha)?
                    .ok_or(Error::UploadIncomplete)?;
                if link.upload_state != "ready" {
                    return Err(Error::UploadIncomplete);
                }
                ids.push(link.external_id.ok_or(Error::UploadIncomplete)?);
            }
            if !ids.is_empty() {
                let value = serde_json::json!(ids);
                if self.commerce.file_list_readback(&external, key)? != Some(value.clone()) {
                    changes.push((key.clone(), value));
                }
            }
        }
        let writes: Vec<_> = changes
            .iter()
            .filter_map(|(key, value)| {
                links
                    .get(key)
                    .map(|link| crate::domain::publish::WriteValue {
                        key: key.clone(),
                        link: link.clone(),
                        value: value.clone(),
                    })
            })
            .collect();
        if self.cancel_requested(item.id) {
            return Ok(false);
        }
        for batch in writes.chunks(25) {
            self.commerce.attributes_write(run, &external, batch)?;
        }
        if !writes.is_empty() {
            let readback: HashMap<_, _> = self
                .commerce
                .attributes_read(&external)?
                .into_iter()
                .collect();
            let condition_readback = if writes.iter().any(|write| {
                Some(&write.key) != drawings_key.as_ref()
                    && definitions.iter().any(|definition| {
                        definition.key == write.key && definition.core_type == CoreType::MediaList
                    })
            }) {
                self.commerce.condition_photos_readback(&external)?
            } else {
                None
            };
            // ID4 (PB.5): the drawings list is verified through its own file-list readback.
            let drawings_readback = match drawings_key.as_ref() {
                Some(key) if writes.iter().any(|write| &write.key == key) => {
                    self.commerce.file_list_readback(&external, key)?
                }
                _ => None,
            };
            let failed: Vec<_> = writes
                .iter()
                .filter(|write| {
                    let actual = if Some(&write.key) == drawings_key.as_ref() {
                        drawings_readback.as_ref()
                    } else if definitions.iter().any(|definition| {
                        definition.key == write.key && definition.core_type == CoreType::MediaList
                    }) {
                        condition_readback.as_ref()
                    } else {
                        readback.get(&write.key)
                    };
                    let Some(actual) = actual else {
                        return true;
                    };
                    let Some(definition) = definitions.iter().find(|d| d.key == write.key) else {
                        return true;
                    };
                    if definition.core_type == CoreType::MediaList {
                        return actual != &write.value;
                    }
                    canonicalize(definition.core_type, definition, actual.clone()).ok()
                        != canonicalize(definition.core_type, definition, write.value.clone()).ok()
                })
                .map(|write| write.key.clone())
                .collect();
            if !failed.is_empty() {
                return Err(Error::AttributeVerification { keys: failed });
            }
        }
        let remote = self.commerce.item_get(&external)?;
        let type_base = self
            .store
            .item_link(local.id, "shopify")?
            .and_then(|link| link.item_type_base);
        let type_untouched = type_base
            .as_deref()
            .map_or(local.item_type.is_empty(), |base| base == local.item_type);
        let sync_remote_type = type_untouched
            && remote
                .item_type
                .as_deref()
                .is_some_and(|kind| kind != local.item_type);
        if sync_remote_type {
            let remote_type = remote.item_type.as_deref().unwrap();
            crate::services::items::ItemsService::new(self.store.as_ref(), self.clock.as_ref())
                .set_type(local.id, remote_type)?;
            self.store
                .set_item_type_base(local.id, "shopify", remote_type)?;
        }
        if self.cancel_requested(item.id) {
            return Ok(false);
        }
        if remote.title != item.title {
            self.commerce.update_title(run, &external, &item.title)?;
        }
        if !sync_remote_type
            && !item.frozen_item_type.is_empty()
            && remote.item_type.as_deref() != Some(item.frozen_item_type.as_str())
        {
            self.commerce
                .update_item_type(run, &external, &item.frozen_item_type)?;
            if self.commerce.item_get(&external)?.item_type.as_deref()
                != Some(item.frozen_item_type.as_str())
            {
                return Err(Error::InvalidData("item type read-back mismatch".into()));
            }
        }
        if !sync_remote_type && !item.frozen_item_type.is_empty() {
            self.store
                .set_item_type_base(local.id, "shopify", &item.frozen_item_type)?;
        }
        if remote.sku.as_deref() != Some(&local.sku)
            || local
                .barcode
                .as_ref()
                .is_some_and(|barcode| remote.barcode.as_ref() != Some(barcode))
        {
            let identity = self.commerce.item_set_identity(
                run,
                &external,
                &local.sku,
                local.barcode.as_deref(),
            )?;
            if identity.sku != local.sku
                || local
                    .barcode
                    .as_ref()
                    .is_some_and(|barcode| identity.barcode.as_ref() != Some(barcode))
            {
                return Err(Error::InvalidData("identity read-back mismatch".into()));
            }
        }
        let (remote_tags, remote_description) = self.commerce.product_fields(&external)?;
        if let Some(description) = attributes
            .get("product.description")
            .and_then(|v| v.as_str())
            && remote_description.as_deref()
                != Some(self.commerce.render_description(description).as_str())
        {
            self.set_text(item.id, "Writing the description");
            self.commerce
                .update_description(run, &external, description)?;
        }
        self.update_seo(item, run, &external, &attributes)?;
        let local_tags = attributes
            .get("product.tags")
            .and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok());
        if local_tags.is_some() {
            let link = self
                .store
                .item_link(local.id, "shopify")?
                .ok_or(Error::UploadIncomplete)?;
            let base: Vec<String> = link
                .tags_base
                .as_deref()
                .and_then(|text| serde_json::from_str(text).ok())
                .unwrap_or_default();
            let local_tags = local_tags.unwrap_or_default();
            if let Some(tags) = merge_tags(&base, &local_tags, &remote_tags) {
                self.commerce.update_tags(run, &external, &tags)?;
            }
            self.store
                .set_item_tags_base(local.id, "shopify", &local_tags)?;
        } else {
            let link = self
                .store
                .item_link(local.id, "shopify")?
                .ok_or(Error::UploadIncomplete)?;
            let base: Vec<String> = link
                .tags_base
                .as_deref()
                .and_then(|text| serde_json::from_str(text).ok())
                .unwrap_or_default();
            if !base.is_empty() {
                let local_tags = Vec::new();
                if let Some(tags) = merge_tags(&base, &local_tags, &remote_tags) {
                    self.commerce.update_tags(run, &external, &tags)?;
                }
                self.store
                    .set_item_tags_base(local.id, "shopify", &local_tags)?;
            }
        }
        Ok(true)
    }
}

impl PublishService {
    /// WC8.4–5: the search texts, after the description. Only frozen non-blank values are sent;
    /// a key without one keeps the remote value as read (never cleared, M20). The remote is read
    /// before writing, so a resumed step whose earlier write landed sends nothing again (M18).
    fn update_seo(
        &self,
        item: &PublishItem,
        run: &ConfirmedRun,
        external: &str,
        attributes: &BTreeMap<String, Json>,
    ) -> Result<()> {
        let frozen = |key: &str| {
            attributes
                .get(key)
                .and_then(Json::as_str)
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned)
        };
        let (title, description) = (frozen(PRODUCT_SEO_TITLE), frozen(PRODUCT_SEO_DESCRIPTION));
        if title.is_none() && description.is_none() {
            return Ok(());
        }
        let remote = self.commerce.product_seo(external)?;
        let same = |a: &Option<String>, b: &Option<String>| {
            a.as_deref().map(str::trim).filter(|t| !t.is_empty())
                == b.as_deref().map(str::trim).filter(|t| !t.is_empty())
        };
        let desired = Seo {
            title: title.or_else(|| remote.title.clone()),
            description: description.or_else(|| remote.description.clone()),
        };
        let title_changed = !same(&desired.title, &remote.title);
        let description_changed = !same(&desired.description, &remote.description);
        let written = title_changed || description_changed;
        if written {
            self.set_text(item.id, "Writing the search texts");
            self.commerce.update_seo(run, external, &desired)?;
            let back = self.commerce.product_seo(external)?;
            let mut failed = Vec::new();
            if title_changed && !same(&back.title, &desired.title) {
                failed.push(PRODUCT_SEO_TITLE.to_owned());
            }
            if description_changed && !same(&back.description, &desired.description) {
                failed.push(PRODUCT_SEO_DESCRIPTION.to_owned());
            }
            if !failed.is_empty() {
                tracing::info!("publish.seo item={} written=true verified=false", item.id);
                return Err(Error::AttributeVerification { keys: failed });
            }
        }
        tracing::info!("publish.seo item={} written={written}", item.id);
        Ok(())
    }
}

/// A stock choice names a location and a quantity of 0 or more.
fn validate_stock(choice: &StockChoice) -> Result<()> {
    if choice.location_id.trim().is_empty() || choice.quantity < 0 {
        return Err(Error::InvalidValue("stock".into()));
    }
    Ok(())
}
