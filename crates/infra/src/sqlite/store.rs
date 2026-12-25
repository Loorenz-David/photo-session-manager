use crate::paths::AppPaths;
use psm_core::services::composition::fitted;
use psm_core::{
    Error, Result,
    domain::{
        attribute::{
            AiConfidence, AiEvidence, AiPrior, AiStatus, AttributeGroup, CoreType, Definition,
            Preset, Provenance, Value as AttributeValue,
        },
        camera::{
            Association, DeliveryOutcome, DeliveryRow, DeliveryState, Exposure, ExposureInitiator,
            ExposureKind, ExposureStatus, HeldFramingRow, Link, NewDelivery, NewExposure,
            PendingUpdate, QuickPicture, QuickPictureState,
        },
        composition::{
            Composition, CompositionState, CompositionValues, EditorGeometry, Fingerprint, Frame,
            FrameSource, Origin, OutputSlot, Rect,
        },
        develop::DevelopSource,
        editing::Job,
        item::{Item, ItemOrigin, NewItem},
        live::PhonePairing,
        output::slot_name,
        photo::{Classification, Integrity, NewPhoto, Photo, PhotoSource},
        property_rule::{Condition, TestKind},
        publish::{DefinitionLink, Notification, PhotoLink, PublishItem},
        research::{Feedback, FeedbackAction},
        session::{
            LatestPublish, PublishStep, PublishedChanges, SESSION_CHANGE_DRAWING,
            SESSION_CHANGE_DRAWING_REDRAWN, Session, SessionDto, SessionListRecord,
        },
        storage::{ArchivedImage, ItemRetention, RetentionBlock},
        template::{
            AddedShot, CardRef, Container, FramePosition, PlaceRow, Presets, Rule, SessionRule,
            ShotBinding, ShotChange, ShotKey, Template, TemplateSummary,
        },
    },
    mechanisms::{
        canon::canon,
        composition::{
            SwitchOutcome, default_rect, fingerprint_compatible, orientation_of, review_reason,
            source_switch_outcome, turned_frame,
        },
        remote::RemoteInput,
    },
    ports::store::{
        ArrivalInserted, DeliveryAt, FrameCommit, LateMatch, PreviewCommit, RawPreviewState, Store,
        StoreTx,
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use rusqlite_migration::{M, Migrations};
use std::sync::Mutex;

pub struct SqliteStore {
    conn: Mutex<Connection>,
    default_shape: String,
    /// NE6 (MC-ND9 §1, projection L6): Settings' main look, stamped on every new photo row that
    /// is not a copy (`DevelopStore::set_new_photo_look`).
    new_photo_look: Mutex<Option<i64>>,
    /// NE12 (MC-ND14 §1): `development.source`, stamped on every new session and taken by each
    /// arrival into Unassigned (`DevelopStore::set_new_session_source`).
    new_session_source: Mutex<DevelopSource>,
}

/// DB2 (a): finished and failed jobs, and hook-log rows, are kept two weeks (inclusive).
pub const CLEAR_AFTER_MS: i64 = 14 * 86_400_000;
/// DB2 (d): rows examined per acquisition of the connection.
pub const CLEAR_BATCH: i64 = 500;

/// DB4 (c): the size line's counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DbSize {
    pub jobs: i64,
    pub photos: i64,
}

/// DB2 (d): what one clearing removed, and in how many acquisitions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cleared {
    pub jobs: u64,
    pub capture_events: u64,
    pub batches: u32,
}

/// DB2 (a)–(c): the jobs of one batch (`id` in `(?1, ?2]`) that are finished or failed, older
/// than `?3`, and kept by no rule. A session is settled when published and unchanged since.
/// K1 the export of a session not settled; K2 an export a publish names (`publish_export:<item>`);
/// K3 a step of a publish item not done or cancelled; K4 the newest row of its (kind, target) when
/// the target is the file of a photo of a session not settled.
const CLEAR_JOBS: &str = "DELETE FROM jobs WHERE id IN (SELECT j.id FROM jobs j \
     WHERE j.id>?1 AND j.id<=?2 AND j.status IN ('done','failed') AND j.updated_at<?3 \
     AND NOT (j.kind='render_export' AND substr(j.target,1,8)='session:' AND EXISTS(\
       SELECT 1 FROM sessions s WHERE s.id=CAST(substr(j.target,9) AS INTEGER) \
       AND NOT (s.published_at IS NOT NULL AND s.change_seq<=s.published_seq))) \
     AND NOT (j.kind='render_export' AND CAST(j.id AS TEXT) IN (\
       SELECT value FROM settings WHERE key LIKE 'publish_export:%')) \
     AND NOT (j.kind='publish_step' AND EXISTS(\
       SELECT 1 FROM publish_items pi WHERE pi.id=CAST(j.target AS INTEGER) \
       AND pi.step NOT IN ('done','cancelled'))) \
     AND NOT (NOT EXISTS(SELECT 1 FROM jobs n WHERE n.target=j.target AND n.kind=j.kind AND n.id>j.id) \
       AND EXISTS(SELECT 1 FROM photos p JOIN sessions s ON s.id=p.session_id \
       WHERE p.raw_path=j.target \
       AND NOT (s.published_at IS NOT NULL AND s.change_seq<=s.published_seq))))";

/// The `item_links.integration` of the item supplier (book 09D §5: an item picked from Manager).
pub const WORK_SUPPLIER_LINK: &str = "manager";

impl SqliteStore {
    /// NE6 (MC-ND9 §1): Settings' main look for new photo rows.
    pub(super) fn set_new_photo_look_value(&self, look: Option<i64>) {
        *self
            .new_photo_look
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = look;
    }
    fn new_photo_look(&self) -> Option<i64> {
        *self
            .new_photo_look
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    /// NE12 (MC-ND14 §1): `development.source` for new sessions and Unassigned arrivals.
    pub(super) fn set_new_session_source_value(&self, source: DevelopSource) {
        *self
            .new_session_source
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = source;
    }
    pub(super) fn new_session_source(&self) -> DevelopSource {
        *self
            .new_session_source
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    pub fn open(paths: &AppPaths) -> rusqlite_migration::Result<Self> {
        Self::open_with_default_shape(paths, "1:1")
    }
    pub fn open_with_default_shape(
        paths: &AppPaths,
        shape: &str,
    ) -> rusqlite_migration::Result<Self> {
        let mut conn = Connection::open(paths.db())?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        // DB4 (a): SQLite's usual setting for WAL (the file stays intact if the app stops).
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Migrations::new(Self::migrations()).to_latest(&mut conn)?;
        super::ensure::ensure_research_columns(&conn)?;
        super::ensure::ensure_live_columns(&conn)?;
        super::ensure::ensure_template_columns(&conn)?;
        super::ensure::ensure_template_rule_tables(&conn)?;
        super::ensure::ensure_retention_columns(&conn)?;
        // MG3 (book 09D): the shop-pictures fact (backfilled once) and `work_items`.
        super::ensure::ensure_work_tables(&conn)?;
        super::ensure::ensure_quick_pictures(&conn)?;
        super::ensure::ensure_held_framings(&conn)?;
        super::ensure::ensure_illustrator_tables(&conn)?;
        super::ensure::ensure_guide_set_tables(&conn)?;
        super::ensure::ensure_drawn_at_columns(&conn)?;
        // DS5 (MC-DI13): each delivered drawing's file format and sheet key.
        super::ensure::ensure_delivered_format_columns(&conn)?;
        super::ensure::ensure_view_setup_tables(&conn)?;
        // LA6 (CR36): once ever, parts totals become sum lines.
        super::ensure::ensure_lines_across_and_sums(&conn)?;
        super::ensure::ensure_tape_columns(&conn)?;
        super::ensure::ensure_develop_tables(&conn)?;
        // SC1 (master plan §4.4): sets, plates, arms; the ledger's `plate` values.
        super::ensure::ensure_studio_tables(&conn)?;
        // DB4 (a): SQLite's advice for a connection that lives long (`0x10002` needs ≥ 3.46).
        if rusqlite::version_number() >= 3_046_000 {
            conn.execute_batch("PRAGMA analysis_limit=1000; PRAGMA optimize=0x10002;")?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
            default_shape: shape.to_string(),
            new_photo_look: Mutex::new(None),
            new_session_source: Mutex::new(DevelopSource::CaptureOne),
        })
    }

    /// The schema migrations in order (001…007); public so a test can stop at an earlier version
    /// and check a later migration over existing rows.
    pub fn migrations() -> Vec<M<'static>> {
        vec![
            M::up(include_str!("migrations/001_init.sql")),
            M::up(include_str!("migrations/002_domain.sql")),
            M::up(include_str!("migrations/003_retire_shape_on_arrival.sql")),
            M::up(include_str!("migrations/004_compositions.sql")),
            M::up(include_str!("migrations/005_photo_link_slots.sql")),
            M::up(include_str!("migrations/006_camera_ledger.sql")),
            M::up(include_str!("migrations/007_style_applied.sql")),
            M::up(include_str!("migrations/008_settings_fingerprint.sql")),
            M::up(include_str!("migrations/009_publish_item_type.sql")),
            M::up(include_str!("migrations/010_retention.sql")),
            M::up(include_str!("migrations/011_item_stock.sql")),
            M::up(include_str!("migrations/012_photo_denials.sql")),
            M::up(include_str!("migrations/013_form_values.sql")),
            M::up(include_str!("migrations/014_shooting_templates.sql")),
            M::up(include_str!("migrations/015_photo_places.sql")),
            M::up(include_str!("migrations/016_container_labels.sql")),
            M::up(include_str!("migrations/017_session_changes.sql")),
            M::up(include_str!("migrations/018_saved_pages.sql")),
            M::up(include_str!("migrations/019_conversations.sql")),
            M::up(include_str!("migrations/020_remote_items.sql")),
            M::up(include_str!("migrations/021_publish_details_only.sql")),
            M::up(include_str!("migrations/022_labels_access.sql")),
            M::up(include_str!("migrations/023_query_indexes.sql")),
        ]
    }

    pub fn event_rows(&self) -> Result<Vec<(String, String, String)>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT source, hook, payload FROM capture_events ORDER BY id")
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| Error::InvalidData(e.to_string()))
    }

    /// DB2: removes the finished and failed jobs no one needs any more, then the old hook-log
    /// rows, walking each table by id in batches of `CLEAR_BATCH` rows examined, one acquisition
    /// (one transaction) each; `keep_going` is asked before every batch (`false` ends the walk).
    pub fn clear_finished(&self, now_ms: i64, keep_going: impl Fn() -> bool) -> Result<Cleared> {
        let before = now_ms - CLEAR_AFTER_MS;
        let mut cleared = Cleared::default();
        for table in ["jobs", "capture_events"] {
            let mut last = i64::MIN;
            loop {
                if !keep_going() {
                    return Ok(cleared);
                }
                let mut conn = self.locked()?;
                let tx = conn.transaction().map_err(db)?;
                let (high, examined): (Option<i64>, i64) = tx
                    .query_row(
                        if table == "jobs" {
                            "SELECT MAX(id),COUNT(*) FROM (SELECT id FROM jobs WHERE id>?1 ORDER BY id LIMIT ?2)"
                        } else {
                            "SELECT MAX(id),COUNT(*) FROM (SELECT id FROM capture_events WHERE id>?1 ORDER BY id LIMIT ?2)"
                        },
                        params![last, CLEAR_BATCH],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(db)?;
                let Some(high) = high else {
                    break;
                };
                let removed = if table == "jobs" {
                    tx.execute(CLEAR_JOBS, params![last, high, before])
                } else {
                    tx.execute(
                        "DELETE FROM capture_events WHERE id>?1 AND id<=?2 AND received_at<?3",
                        params![last, high, before],
                    )
                }
                .map_err(db)? as u64;
                tx.commit().map_err(db)?;
                drop(conn);
                cleared.batches += 1;
                if table == "jobs" {
                    cleared.jobs += removed;
                } else {
                    cleared.capture_events += removed;
                }
                last = high;
                if examined < CLEAR_BATCH {
                    break;
                }
            }
        }
        Ok(cleared)
    }

    /// The job claim's one acquisition (`Store::job_due`, DB1 (c)): the due job of the form
    /// asked becomes `running` in the same transaction.
    fn claim(
        &self,
        now_ms: i64,
        only_kind: Option<&str>,
        excluded_kinds: &[&str],
    ) -> Result<Option<Job>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let id: Option<i64> = if let Some(kind) = only_kind {
            tx.query_row(
                "SELECT id FROM jobs WHERE kind=?2 AND status='queued' AND next_attempt_at<=?1 ORDER BY next_attempt_at,id LIMIT 1",
                params![now_ms, kind],
                |r| r.get(0),
            ).optional().map_err(db)?
        } else {
            let excluded = serde_json::to_string(excluded_kinds)
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            tx.query_row(
                "SELECT id FROM jobs WHERE status='queued' AND next_attempt_at<=?1 AND kind NOT IN (SELECT value FROM json_each(?2)) ORDER BY next_attempt_at,id LIMIT 1",
                params![now_ms, excluded],
                |r| r.get(0),
            ).optional().map_err(db)?
        };
        let job = if let Some(id) = id {
            tx.execute(
                "UPDATE jobs SET status='running',updated_at=?1 WHERE id=?2",
                params![now_ms, id],
            )
            .map_err(db)?;
            Some(job(&tx, id)?)
        } else {
            None
        };
        tx.commit().map_err(db)?;
        Ok(job)
    }

    /// DB4 (c): the rows of the jobs and photos tables (the housekeeping pass's `db.size`).
    pub fn db_size(&self) -> Result<DbSize> {
        self.locked()?
            .query_row(
                "SELECT (SELECT COUNT(*) FROM jobs),(SELECT COUNT(*) FROM photos)",
                [],
                |r| {
                    Ok(DbSize {
                        jobs: r.get(0)?,
                        photos: r.get(1)?,
                    })
                },
            )
            .map_err(db)
    }

    /// DB4 (c): `PRAGMA optimize` (SQLite refreshes what it knows about the tables it needs to).
    pub fn optimize(&self) -> Result<()> {
        self.locked()?.execute_batch("PRAGMA optimize").map_err(db)
    }

    /// DB4 (a): the connection's `PRAGMA synchronous` (1 = NORMAL).
    pub fn synchronous(&self) -> Result<i64> {
        self.locked()?
            .query_row("PRAGMA synchronous", [], |r| r.get(0))
            .map_err(db)
    }

    pub fn migration_version(&self) -> Result<i64> {
        self.locked()?
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| Error::InvalidData(e.to_string()))
    }

    /// One commit contains both app-store writes and research SQL writes.
    pub fn research_transaction<T>(
        &self,
        op: impl FnOnce(&mut SqliteTx<'_>) -> Result<T>,
    ) -> Result<T> {
        let (value, after) = {
            let mut conn = self.locked()?;
            let tx = conn.transaction().map_err(db)?;
            let mut store_tx = SqliteTx {
                tx,
                default_shape: self.default_shape.clone(),
                new_session_source: self.new_session_source(),
                after_commit: Vec::new(),
            };
            let value = op(&mut store_tx)?;
            let after = std::mem::take(&mut store_tx.after_commit);
            store_tx.tx.commit().map_err(db)?;
            (value, after)
        };
        for run in after {
            run();
        }
        Ok(value)
    }
}

/// Replaces the item's remote pictures (`archived_images`) with `images` inside `tx`.
fn replace_archived_images(tx: &Transaction, item_id: i64, images: &[ArchivedImage]) -> Result<()> {
    tx.execute("DELETE FROM archived_images WHERE item_id=?1", [item_id])
        .map_err(db)?;
    for image in images {
        tx.execute(
            "INSERT INTO archived_images(item_id,role,position,media_id,url,bytes) VALUES (?1,?2,?3,?4,?5,?6)",
            params![item_id, image.role, image.position, image.media_id, image.url, image.bytes],
        )
        .map_err(db)?;
    }
    Ok(())
}

fn db(error: rusqlite::Error) -> Error {
    Error::InvalidData(error.to_string())
}

fn template_read(conn: &Connection, id: i64) -> Result<Template> {
    let item_type: String = conn
        .query_row(
            "SELECT item_type FROM shooting_templates WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?
        .ok_or_else(|| Error::NotFound("template".into()))?;
    let mut stmt = conn
        .prepare(
            "SELECT id, final_no, shoot_no, example_file, split, shape, zoom, name, description, frame_x, frame_y, look_id, cleanup
         FROM template_containers WHERE template_id=?1 ORDER BY final_no",
        )
        .map_err(db)?;
    let containers = stmt
        .query_map([id], |r| {
            let shape: Option<String> = r.get(5)?;
            let shape = shape.map(parse_enum).transpose()?;
            Ok(Container {
                id: r.get(0)?,
                final_no: r.get(1)?,
                shoot_no: r.get(2)?,
                example_file: r.get(3)?,
                example_path: None,
                presets: Presets {
                    split: r.get::<_, i64>(4)? != 0,
                    shape,
                    zoom: r.get(6)?,
                    // CR7 FP1: NULL (a container from before CR7 or an older build) is centred.
                    frame_position: FramePosition {
                        x: r.get::<_, Option<u8>>(9)?
                            .unwrap_or(FramePosition::CENTRE.x),
                        y: r.get::<_, Option<u8>>(10)?
                            .unwrap_or(FramePosition::CENTRE.y),
                    },
                    look: r.get(11)?,
                    cleanup: cleanup_of(r, 12)?,
                },
                name: r.get(7)?,
                description: r.get(8)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(Template {
        id,
        item_type,
        containers,
        rule: None,
    })
}

/// SC3: a stored shot clean-up (`cleanup` column, JSON `CleanupPreset`; NULL = none stored).
fn cleanup_of(
    r: &rusqlite::Row<'_>,
    column: usize,
) -> rusqlite::Result<Option<psm_core::domain::studio::CleanupPreset>> {
    Ok(cleanup_change_of(r, column)?.flatten())
}

/// SC3: a set's change of a type shot's clean-up: NULL = the type shot's (`None`), JSON `null` =
/// all on (`Some(None)`), else that preset.
fn cleanup_change_of(
    r: &rusqlite::Row<'_>,
    column: usize,
) -> rusqlite::Result<Option<Option<psm_core::domain::studio::CleanupPreset>>> {
    let text: Option<String> = r.get(column)?;
    text.map(|t| {
        serde_json::from_str(&t).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                column,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })
    })
    .transpose()
}

/// SC3: the stored text of a clean-up (`None` → NULL).
fn cleanup_text<T: serde::Serialize>(value: Option<&T>) -> Result<Option<String>> {
    value
        .map(|v| serde_json::to_string(v).map_err(|e| Error::InvalidData(e.to_string())))
        .transpose()
}

/// NE6 (MC-ND9 §1): a rule change's stored look: NULL = the type shot's look, `0` = no look (no
/// look id is 0), else that look.
fn look_change_of(stored: Option<i64>) -> Option<Option<i64>> {
    stored.map(|id| (id != 0).then_some(id))
}

fn look_change_stored(change: Option<Option<i64>>) -> Option<i64> {
    change.map(|look| look.unwrap_or(0))
}

fn frame_of(x: Option<u8>, y: Option<u8>) -> Option<FramePosition> {
    match (x, y) {
        (Some(x), Some(y)) => Some(FramePosition { x, y }),
        _ => None,
    }
}

/// CR8 ET1: the template's rules in list order with their conditions, changes and added shots.
fn template_rules_read(conn: &Connection, template_id: i64) -> Result<Vec<Rule>> {
    let mut stmt = conn
        .prepare("SELECT id, position, name, auto_name, final_order, shoot_order FROM template_rules WHERE template_id=?1 ORDER BY position, id")
        .map_err(db)?;
    let heads = stmt
        .query_map([template_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    let mut rules = Vec::with_capacity(heads.len());
    for (id, position, name, auto_name, final_order, shoot_order) in heads {
        rules.push(Rule {
            id,
            template_id,
            position,
            name,
            auto_name,
            conditions: rule_conditions_read(conn, id)?,
            changes: rule_changes_read(conn, id)?,
            added: rule_shots_read(conn, id)?,
            final_order: order_read(final_order)?,
            shoot_order: order_read(shoot_order)?,
        });
    }
    Ok(rules)
}

/// CR10 ET6: a stored own order (`NULL` → `None`, else its JSON array of shot ids).
fn order_read(text: Option<String>) -> Result<Option<Vec<i64>>> {
    text.map(|t| serde_json::from_str(&t).map_err(|e| Error::InvalidData(e.to_string())))
        .transpose()
}

/// CR10 ET6: an own order as stored.
fn order_text(order: Option<&Vec<i64>>) -> Result<Option<String>> {
    order
        .map(|o| serde_json::to_string(o).map_err(|e| Error::InvalidData(e.to_string())))
        .transpose()
}

fn rule_conditions_read(conn: &Connection, rule_id: i64) -> Result<Vec<Condition>> {
    let mut stmt = conn
        .prepare("SELECT integration, key, kind, test, rule_values, unit, test_exact FROM template_rule_conditions WHERE rule_id=?1 ORDER BY position, id")
        .map_err(db)?;
    let rows = stmt
        .query_map([rule_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    rows.into_iter()
        .map(|(integration, key, kind, test, values, unit, exact)| {
            // NC8 (CR19): `test_exact` when present and known, else `test`.
            let test = exact
                .as_deref()
                .and_then(TestKind::parse)
                .or_else(|| TestKind::parse(&test))
                .ok_or_else(|| Error::InvalidData(format!("rule condition test {test}")))?;
            Ok(Condition {
                integration,
                key,
                kind: CoreType::parse(&kind)
                    .ok_or_else(|| Error::InvalidData(format!("rule condition kind {kind}")))?,
                test,
                values: serde_json::from_str(&values)
                    .map_err(|e| Error::InvalidData(e.to_string()))?,
                unit,
            })
        })
        .collect()
}

fn rule_changes_read(conn: &Connection, rule_id: i64) -> Result<Vec<ShotChange>> {
    let mut stmt = conn
        .prepare("SELECT container_id, left_out, split, shape, zoom, frame_x, frame_y, example_file, name, description, look_id, cleanup FROM template_rule_changes WHERE rule_id=?1 ORDER BY container_id")
        .map_err(db)?;
    stmt.query_map([rule_id], |r| {
        let shape: Option<String> = r.get(3)?;
        let shape = match shape {
            None => None,
            Some(text) if text == "none" => Some(None),
            Some(text) => Some(Some(parse_enum(text)?)),
        };
        Ok(ShotChange {
            container_id: r.get(0)?,
            left_out: r.get::<_, i64>(1)? != 0,
            split: r.get::<_, Option<i64>>(2)?.map(|v| v != 0),
            shape,
            zoom: r.get(4)?,
            frame_position: frame_of(r.get(5)?, r.get(6)?),
            example_file: r.get(7)?,
            name: r.get(8)?,
            description: r.get(9)?,
            look: look_change_of(r.get(10)?),
            cleanup: cleanup_change_of(r, 11)?,
        })
    })
    .map_err(db)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(db)
}

fn rule_shots_read(conn: &Connection, rule_id: i64) -> Result<Vec<AddedShot>> {
    let mut stmt = conn
        .prepare("SELECT id, example_file, name, description, split, shape, zoom, frame_x, frame_y, final_after, final_rank, shoot_after, shoot_rank, look_id, cleanup FROM template_rule_shots WHERE rule_id=?1 ORDER BY id")
        .map_err(db)?;
    stmt.query_map([rule_id], |r| {
        let shape: Option<String> = r.get(5)?;
        Ok(AddedShot {
            id: r.get(0)?,
            example_file: r.get(1)?,
            example_path: None,
            name: r.get(2)?,
            description: r.get(3)?,
            presets: Presets {
                split: r.get::<_, i64>(4)? != 0,
                shape: shape.map(parse_enum).transpose()?,
                zoom: r.get(6)?,
                frame_position: frame_of(r.get(7)?, r.get(8)?).unwrap_or(FramePosition::CENTRE),
                look: r.get(13)?,
                cleanup: cleanup_of(r, 14)?,
            },
            final_after: r.get(9)?,
            final_rank: r.get(10)?,
            shoot_after: r.get(11)?,
            shoot_rank: r.get(12)?,
        })
    })
    .map_err(db)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(db)
}

/// CR8: the rule's rows (conditions, changes, added shots) and the rule itself.
fn template_rule_rows_delete(conn: &Connection, rule_id: i64) -> Result<()> {
    super::guide::set_delete(conn, rule_id)?;
    for sql in [
        "DELETE FROM template_rule_conditions WHERE rule_id=?1",
        "DELETE FROM template_rule_changes WHERE rule_id=?1",
        "DELETE FROM template_rule_shots WHERE rule_id=?1",
        "DELETE FROM template_rules WHERE id=?1",
        // CR11 CP3: the comparisons naming the set, on either side (0 is the Original, never a rule id).
        "DELETE FROM template_comparisons WHERE rule_id=?1 OR other_rule_id=?1",
    ] {
        conn.execute(sql, [rule_id]).map_err(db)?;
    }
    Ok(())
}

/// CR8 ET4: a type container is removed: its change rows go, and each added shot anchored to it
/// (per order) is anchored to its predecessor in that order (`None` when it was first), after
/// the added shots already anchored there. CR10 ET4 (amended): its id also leaves every own
/// order of the template's rules (container rowids are reused, so a later container must not
/// take its place there).
fn template_rules_forget_container(
    conn: &Connection,
    old: &Template,
    container_id: i64,
) -> Result<Vec<String>> {
    // OP4 (CR20): the sets' own example files of the removed shot (removed after commit).
    let files: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT example_file FROM template_rule_changes WHERE container_id=?1 AND example_file IS NOT NULL AND rule_id IN (SELECT id FROM template_rules WHERE template_id=?2)")
            .map_err(db)?;
        stmt.query_map(params![container_id, old.id], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?
    };
    conn.execute(
        "DELETE FROM template_rule_changes WHERE container_id=?1 AND rule_id IN (SELECT id FROM template_rules WHERE template_id=?2)",
        params![container_id, old.id],
    )
    .map_err(db)?;
    // CR11 CP3: the comparisons naming the removed shot, on either side, in this transaction
    // (container rowids are reused, so a later container must not inherit them).
    conn.execute(
        "DELETE FROM template_comparisons WHERE (template_id=?2 AND container_id=?1) OR (other_template_id=?2 AND other_container_id=?1)",
        params![container_id, old.id],
    )
    .map_err(db)?;
    for column in ["final_order", "shoot_order"] {
        let lists = {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT id, {column} FROM template_rules WHERE template_id=?1 AND {column} IS NOT NULL"
                ))
                .map_err(db)?;
            stmt.query_map([old.id], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?
        };
        for (rule_id, text) in lists {
            let Some(mut list) = order_read(Some(text))? else {
                continue;
            };
            if !list.contains(&container_id) {
                continue;
            }
            list.retain(|id| *id != container_id);
            conn.execute(
                &format!("UPDATE template_rules SET {column}=?2 WHERE id=?1"),
                params![rule_id, order_text(Some(&list))?],
            )
            .map_err(db)?;
        }
    }
    for (after, rank, by_shoot) in [
        ("final_after", "final_rank", false),
        ("shoot_after", "shoot_rank", true),
    ] {
        let mut order: Vec<&Container> = old.containers.iter().collect();
        order.sort_by_key(|c| if by_shoot { c.shoot_no } else { c.final_no });
        let Some(at) = order.iter().position(|c| c.id == container_id) else {
            continue;
        };
        let predecessor = at.checked_sub(1).map(|i| order[i].id);
        let rules = {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT DISTINCT s.rule_id FROM template_rule_shots s JOIN template_rules r ON r.id=s.rule_id WHERE r.template_id=?1 AND s.{after}=?2"
                ))
                .map_err(db)?;
            stmt.query_map(params![old.id, container_id], |r| r.get::<_, i64>(0))
                .map_err(db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db)?
        };
        for rule_id in rules {
            // Behind the shots already anchored at the predecessor, in their own rank order.
            let offset: i64 = conn
                .query_row(
                    &format!(
                        "SELECT COALESCE(MAX({rank}), -1) + 1 FROM template_rule_shots WHERE rule_id=?1 AND {after} IS ?2"
                    ),
                    params![rule_id, predecessor],
                    |r| r.get(0),
                )
                .map_err(db)?;
            conn.execute(
                &format!(
                    "UPDATE template_rule_shots SET {rank}={rank}+?3, {after}=?4 WHERE rule_id=?1 AND {after}=?2"
                ),
                params![rule_id, container_id, offset, predecessor],
            )
            .map_err(db)?;
        }
    }
    Ok(files)
}

fn session_rule_read(conn: &Connection, session_id: i64) -> Result<Option<SessionRule>> {
    let row: Option<(Option<i64>, String)> = conn
        .query_row(
            "SELECT rule_id, slots FROM session_template_rules WHERE session_id=?1",
            [session_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db)?;
    row.map(|(rule_id, slots)| {
        Ok(SessionRule {
            session_id,
            rule_id,
            slots: serde_json::from_str(&slots).map_err(|e| Error::InvalidData(e.to_string()))?,
        })
    })
    .transpose()
}

const PLACE_COLUMNS: &str = "pp.photo_id,pp.slot,pp.place_by_hand,pp.frame_by_hand,pp.released,pp.key_at,pp.key_name,pp.pending_zoom,pp.shot_bound,pp.shot_container_id,pp.pending_frame_x,pp.pending_frame_y";

fn place_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PlaceRow> {
    Ok(PlaceRow {
        photo_id: r.get(0)?,
        slot: r.get(1)?,
        place_by_hand: r.get::<_, i64>(2)? != 0,
        frame_by_hand: r.get::<_, i64>(3)? != 0,
        released: r.get::<_, i64>(4)? != 0,
        key_at: r.get(5)?,
        key_name: r.get(6)?,
        pending_zoom: r.get(7)?,
        // CR7 FP3: only beside a pending zoom (an older build clears that, not these columns).
        pending_frame_position: match (
            r.get::<_, Option<u8>>(7)?,
            r.get::<_, Option<u8>>(10)?,
            r.get::<_, Option<u8>>(11)?,
        ) {
            (Some(_), Some(x), Some(y)) => Some(FramePosition { x, y }),
            _ => None,
        },
        shot: (r.get::<_, i64>(8)? != 0).then_some(ShotBinding {
            container_id: r.get(9)?,
        }),
    })
}

fn photo_place_read(conn: &Connection, photo_id: i64) -> Result<Option<PlaceRow>> {
    conn.query_row(
        &format!("SELECT {PLACE_COLUMNS} FROM photo_places pp WHERE pp.photo_id=?1"),
        [photo_id],
        place_row,
    )
    .optional()
    .map_err(db)
}

fn template_owner(conn: &Connection, container_id: i64) -> Result<i64> {
    conn.query_row(
        "SELECT template_id FROM template_containers WHERE id=?1",
        [container_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(db)?
    .ok_or_else(|| Error::NotFound("container".into()))
}

fn template_touch(conn: &Connection, id: i64, at: i64) -> Result<()> {
    conn.execute(
        "UPDATE shooting_templates SET updated_at=?2 WHERE id=?1",
        params![id, at],
    )
    .map_err(db)?;
    Ok(())
}

fn template_tx<T>(
    store: &SqliteStore,
    op: impl FnOnce(&Transaction<'_>) -> Result<T>,
) -> Result<T> {
    let mut conn = store.locked()?;
    let tx = conn.transaction().map_err(db)?;
    let result = op(&tx)?;
    tx.commit().map_err(db)?;
    Ok(result)
}

const STYLE_ELIGIBLE_PENDING: i64 = i64::MIN;

fn insert_default_composition(conn: &Connection, id: i64, shape: &str, at: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO compositions(photo_id,kind,shape,updated_at) VALUES (?1,'normal',?2,?3)",
        params![id, shape, at],
    )
    .map_err(db)?;
    Ok(())
}

fn parse_enum<T: serde::de::DeserializeOwned>(value: String) -> rusqlite::Result<T> {
    serde_json::from_value(serde_json::Value::String(value)).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}
fn composition_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Composition> {
    let x: Option<f64> = r.get(7)?;
    let fw: Option<i64> = r.get(11)?;
    let geometry: Option<String> = r.get(14)?;
    Ok(Composition {
        photo_id: r.get(0)?,
        allowance: Default::default(),
        kind: parse_enum(r.get(1)?)?,
        shape: parse_enum(r.get(2)?)?,
        orientation: parse_enum(r.get(3)?)?,
        quarter_turns: r.get(4)?,
        flip: parse_enum(r.get(5)?)?,
        straighten: r.get(6)?,
        rect: x
            .map(|x| -> rusqlite::Result<Rect> {
                Ok(Rect {
                    x,
                    y: r.get(8)?,
                    w: r.get(9)?,
                    h: r.get(10)?,
                })
            })
            .transpose()?,
        // NE16: the canonical nine-number array (MC-ND13 §2, `Perspective::canonical`).
        perspective: r
            .get::<_, Option<String>>(20)?
            .map(|text| {
                psm_core::domain::composition::Perspective::from_canonical(&text).ok_or_else(|| {
                    rusqlite::Error::FromSqlConversionFailure(
                        20,
                        rusqlite::types::Type::Text,
                        format!("perspective {text}").into(),
                    )
                })
            })
            .transpose()?,
        fingerprint: fw
            .map(|w| -> rusqlite::Result<Fingerprint> {
                let source: FrameSource = parse_enum(r.get(13)?)?;
                let invalid = |e: serde_json::Error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        14,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                };
                let text = geometry.as_deref().unwrap_or("{}");
                // NE12 (projection L11): a native frame's `geometry` holds its native members.
                let (geometry, native) = if source == FrameSource::Native {
                    (
                        EditorGeometry::default(),
                        Some(serde_json::from_str(text).map_err(invalid)?),
                    )
                } else {
                    (serde_json::from_str(text).map_err(invalid)?, None)
                };
                Ok(Fingerprint {
                    frame: Frame { w, h: r.get(12)? },
                    source,
                    geometry,
                    native,
                })
            })
            .transpose()?,
        origin: parse_enum(r.get(15)?)?,
        revision: r.get(16)?,
        state: parse_enum(r.get(17)?)?,
        review_reason: r
            .get::<_, Option<String>>(18)?
            .map(parse_enum)
            .transpose()?,
        updated_at: r.get(19)?,
    })
}
const COMPOSITION_SELECT: &str = "c.photo_id,c.kind,c.shape,c.orientation,c.quarter_turns,c.flip,c.straighten,c.x,c.y,c.w,c.h,c.frame_w,c.frame_h,c.frame_source,c.geometry,c.origin,c.revision,c.state,c.review_reason,c.updated_at,c.perspective FROM compositions c";
fn composition(conn: &Connection, photo_id: i64) -> Result<Composition> {
    conn.query_row(
        &format!("SELECT {COMPOSITION_SELECT} WHERE c.photo_id=?1"),
        [photo_id],
        composition_row,
    )
    .optional()
    .map_err(db)?
    .ok_or_else(|| Error::NotFound(format!("composition {photo_id}")))
}
fn save_composition_in(
    conn: &Connection,
    photo_id: i64,
    values: &CompositionValues,
    origin: Origin,
    now_ms: i64,
) -> Result<(Composition, bool)> {
    let current = composition(conn, photo_id)?;
    if current.values().as_ref() == Some(values)
        && current.state == CompositionState::Ok
        && current.origin == origin
    {
        return Ok((current, false));
    }
    conn.execute("UPDATE compositions SET kind=?1,shape=?2,orientation=?3,quarter_turns=?4,flip=?5,straighten=?6,x=?7,y=?8,w=?9,h=?10,origin=?11,revision=revision+1,state='ok',review_reason=NULL,updated_at=?12 WHERE photo_id=?13", params![values.kind.as_str(),values.shape.as_str(),values.orientation.as_str(),values.quarter_turns,values.flip.as_str(),values.straighten,values.rect.x,values.rect.y,values.rect.w,values.rect.h,origin.as_str(),now_ms,photo_id]).map_err(db)?;
    conn.execute("UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=(SELECT session_id FROM photos WHERE id=?2 AND classification!='deleted')", params![now_ms,photo_id]).map_err(db)?;
    // A10: a crop by hand is an edit in the app; one the app set itself is not.
    let kind = if origin == Origin::User {
        "app"
    } else {
        "auto"
    };
    conn.execute("INSERT INTO session_changes(session_id,seq,kind,raw_path,at) SELECT s.id,s.change_seq,?1,NULL,?2 FROM sessions s WHERE s.id=(SELECT session_id FROM photos WHERE id=?3 AND classification!='deleted')", params![kind,now_ms,photo_id]).map_err(db)?;
    Ok((composition(conn, photo_id)?, true))
}
/// The composition's values with `rect`.
fn with_rect(c: &Composition, rect: Rect) -> CompositionValues {
    CompositionValues {
        kind: c.kind,
        shape: c.shape,
        orientation: c.orientation,
        quarter_turns: c.quarter_turns,
        flip: c.flip,
        straighten: c.straighten,
        rect,
    }
}
/// The composition's `geometry` column for an observed fingerprint: Capture One's geometry, or
/// for a native frame its native members (NE12 projection L11).
fn fingerprint_geometry_json(observed: &Fingerprint) -> Result<String> {
    let text = match (&observed.native, observed.source) {
        (Some(native), FrameSource::Native) => serde_json::to_string(native),
        _ => serde_json::to_string(&observed.geometry),
    };
    text.map_err(|e| Error::InvalidData(e.to_string()))
}

/// NE12 (book `10M` MC-ND13 §7 rows 2–3; projection L10, L12): a photo whose stored frame is one
/// source's meets the other source's first frame. `capture_one` is Capture One's geometry (the
/// stored one when switching to native, the observed one when switching back).
#[allow(clippy::too_many_arguments)]
fn adopt_switched_frame(
    conn: &Connection,
    id: i64,
    session_id: i64,
    current: &Composition,
    capture_one: &EditorGeometry,
    old_frame: Frame,
    observed: &Fingerprint,
    geometry: &str,
    needs_review: &mut Vec<(i64, i64)>,
) -> Result<()> {
    let outcome = source_switch_outcome(current.origin, capture_one, old_frame, observed.frame);
    match outcome {
        SwitchOutcome::Carried => {
            conn.execute("UPDATE compositions SET frame_w=?1,frame_h=?2,frame_source=?3,geometry=?4 WHERE photo_id=?5", params![observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
        }
        SwitchOutcome::DefaultRemade => {
            let rect = default_rect(
                current.kind,
                current.shape,
                current.orientation,
                turned_frame(observed.frame, current.quarter_turns),
            );
            conn.execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,frame_w=?5,frame_h=?6,frame_source=?7,geometry=?8,state='ok',review_reason=NULL WHERE photo_id=?9", params![rect.x,rect.y,rect.w,rect.h,observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
        }
        SwitchOutcome::NeedsReview => {
            conn.execute("UPDATE compositions SET frame_w=?1,frame_h=?2,frame_source=?3,geometry=?4,state='needs_review',review_reason='geometry' WHERE photo_id=?5", params![observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
            needs_review.push((id, session_id));
        }
    }
    Ok(())
}

fn adopt_frame_tx(conn: &Connection, raw: &str, observed: &Fingerprint) -> Result<FrameCommit> {
    // NE12 (projection L1): Capture One's frame is adopted by its Capture One-sourced photos
    // only; the camera's provisional frame by every photo of the RAW.
    let mut stmt = conn
        .prepare("SELECT p.id,p.session_id FROM photos p WHERE p.raw_path=?1 AND (?2 OR NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native')) ORDER BY p.id")
        .map_err(db)?;
    let rows: Vec<(i64, i64)> = stmt
        .query_map(params![raw, observed.source == FrameSource::Camera], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    drop(stmt);
    let geometry = fingerprint_geometry_json(observed)?;
    let mut needs_review = Vec::new();
    let mut changed = Vec::new();
    for &(id, session_id) in &rows {
        let current = composition(conn, id)?;
        adopt_frame_one(
            conn,
            id,
            session_id,
            &current,
            observed,
            &geometry,
            &mut needs_review,
        )?;
        // FM5 (CR25): a photo whose stored frame size or rect this observation changed, and that
        // did not become `needs_review`, is announced by the callers that do not announce already.
        let after = composition(conn, id)?;
        if !needs_review.contains(&(id, session_id))
            && (after.frame() != current.frame() || after.rect != current.rect)
        {
            changed.push((id, session_id));
        }
    }
    Ok(FrameCommit {
        needs_review,
        changed,
    })
}

fn adopt_frame_one(
    conn: &Connection,
    id: i64,
    session_id: i64,
    current: &Composition,
    observed: &Fingerprint,
    geometry: &str,
    needs_review: &mut Vec<(i64, i64)>,
) -> Result<()> {
    {
        if current.fingerprint.is_none() {
            let pending = photo_place_read(conn, id)?;
            let pending_zoom = pending.as_ref().and_then(|r| r.pending_zoom);
            let pending_position = pending
                .and_then(|r| r.pending_frame_position)
                .unwrap_or(FramePosition::CENTRE);
            // QF2 (CR16): the same completion as the start of a framing on a quick picture.
            let rect = match current.rect {
                None => psm_core::mechanisms::template::first_rect(
                    current.kind,
                    current.shape,
                    current.orientation,
                    current.quarter_turns,
                    observed.frame,
                    pending_zoom,
                    pending_position,
                ),
                Some(rect) => pending_zoom.map_or(rect, |zoom| {
                    psm_core::mechanisms::template::zoomed(rect, zoom, pending_position)
                }),
            };
            // FR2 (CR20): a rect made before this frame (a carried framing) is fitted to it.
            let rect = fitted(id, &with_rect(current, rect), None, observed.frame).rect;
            conn.execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,frame_w=?5,frame_h=?6,frame_source=?7,geometry=?8 WHERE photo_id=?9", params![rect.x,rect.y,rect.w,rect.h,observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
            if pending_zoom.is_some() {
                conn.execute(
                    "UPDATE photo_places SET pending_zoom=NULL, pending_frame_x=NULL, pending_frame_y=NULL WHERE photo_id=?1",
                    [id],
                )
                .map_err(db)?;
            }
        } else if let Some(stored) = &current.fingerprint {
            if observed.source == FrameSource::Camera {
                // P58: the camera preview only stands in until Capture One has measured the frame.
                return Ok(());
            }
            // NE12 (MC-ND13 §7 rows 2–3): a source switch, Capture One → native (projection L10)
            // or native → Capture One (L12).
            if stored.source.is_capture_one() && observed.source == FrameSource::Native {
                return adopt_switched_frame(
                    conn,
                    id,
                    session_id,
                    current,
                    &stored.geometry,
                    stored.frame,
                    observed,
                    geometry,
                    needs_review,
                );
            }
            if stored.source == FrameSource::Native && observed.source.is_capture_one() {
                return adopt_switched_frame(
                    conn,
                    id,
                    session_id,
                    current,
                    &observed.geometry,
                    stored.frame,
                    observed,
                    geometry,
                    needs_review,
                );
            }
            let provisional = stored.source == FrameSource::Camera;
            if provisional && orientation_of(stored.frame) == orientation_of(observed.frame) {
                // P58: Capture One's frame replaces the camera preview's. The composition is
                // fractions (MC-27), so it stays; it is re-fitted only if it would now leave the
                // image. Later Capture One geometry changes are compared against this render.
                let rect = current
                    .values()
                    .map(|values| fitted(id, &values, Some(stored.frame), observed.frame).rect)
                    .or(current.rect)
                    .unwrap_or_else(|| {
                        default_rect(
                            current.kind,
                            current.shape,
                            current.orientation,
                            turned_frame(observed.frame, current.quarter_turns),
                        )
                    });
                conn.execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,frame_w=?5,frame_h=?6,frame_source=?7,geometry=?8 WHERE photo_id=?9", params![rect.x,rect.y,rect.w,rect.h,observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
            } else if provisional && current.origin == Origin::Default {
                // Capture One shows the photo the other way up from the camera preview and nobody
                // framed it yet: the default composition is made again on Capture One's frame.
                let rect = default_rect(
                    current.kind,
                    current.shape,
                    current.orientation,
                    turned_frame(observed.frame, current.quarter_turns),
                );
                conn.execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,frame_w=?5,frame_h=?6,frame_source=?7,geometry=?8 WHERE photo_id=?9", params![rect.x,rect.y,rect.w,rect.h,observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,id]).map_err(db)?;
            } else if !fingerprint_compatible(stored, observed) {
                let reason = review_reason(stored, observed);
                conn.execute("UPDATE compositions SET frame_w=?1,frame_h=?2,frame_source=?3,geometry=?4,state='needs_review',review_reason=?5 WHERE photo_id=?6", params![observed.frame.w,observed.frame.h,observed.source.as_str(),geometry,reason.as_str(),id]).map_err(db)?;
                needs_review.push((id, session_id));
            } else if observed.source == FrameSource::Master {
                // A compatible master replaces the fingerprint: its size becomes the frame. FR2
                // (CR20): the rect is fitted to it (fractions of a 3:2 preview are off a locked
                // ratio on the master by more than a pixel); a rect valid there is kept as is.
                let rect = current
                    .values()
                    .map(|values| fitted(id, &values, Some(stored.frame), observed.frame).rect);
                conn.execute("UPDATE compositions SET frame_w=?1,frame_h=?2,frame_source='master',geometry=?3 WHERE photo_id=?4", params![observed.frame.w,observed.frame.h,geometry,id]).map_err(db)?;
                if let Some(rect) = rect {
                    conn.execute(
                        "UPDATE compositions SET x=?1,y=?2,w=?3,h=?4 WHERE photo_id=?5",
                        params![rect.x, rect.y, rect.w, rect.h, id],
                    )
                    .map_err(db)?;
                }
            }
        }
    }
    Ok(())
}

fn item_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
    let origin: String = r.get(6)?;
    Ok(Item {
        id: r.get(0)?,
        sku: r.get(1)?,
        folder_key: r.get(2)?,
        barcode: r.get(3)?,
        item_type: r.get(4)?,
        title: r.get(5)?,
        origin: if origin == "linked" {
            ItemOrigin::Linked
        } else {
            ItemOrigin::Local
        },
        external_id: None,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}

fn item(conn: &Connection, id: i64) -> Result<Item> {
    conn.query_row("SELECT id,sku,folder_key,barcode,item_type,title,origin,created_at,updated_at FROM items WHERE id=?1", [id], item_row)
        .optional().map_err(db)?.ok_or_else(|| Error::NotFound(format!("item {id}")))
}

fn session_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SessionDto> {
    let published_at: Option<i64> = r.get(2)?;
    let published_seq: i64 = r.get(3)?;
    let change_seq: i64 = r.get(4)?;
    Ok(SessionDto {
        session: Session {
            id: r.get(0)?,
            item_id: r.get(1)?,
            published_at,
            published_seq,
            change_seq,
            last_activity_at: r.get(5)?,
            created_at: r.get(6)?,
            undo_slot: r.get(7)?,
            arranged_at: r.get(12)?,
        },
        dirty: published_at.is_some() && change_seq > published_seq,
        changes: None,
        photo_count: r.get(8)?,
        unreviewed_count: r.get(9)?,
        main_count: r.get(10)?,
        condition_count: r.get(11)?,
    })
}

fn session(conn: &Connection, id: i64) -> Result<SessionDto> {
    let mut dto = conn.query_row("SELECT s.id,s.item_id,s.published_at,s.published_seq,s.change_seq,s.last_activity_at,s.created_at,s.undo_slot,COUNT(p.id),COALESCE(SUM(p.classification='unreviewed'),0),COALESCE(SUM(p.classification='main'),0),COALESCE(SUM(p.classification='condition'),0),s.arranged_at FROM sessions s LEFT JOIN photos p ON p.session_id=s.id WHERE s.id=?1 GROUP BY s.id", [id], session_row)
        .optional().map_err(db)?.ok_or_else(|| Error::NotFound(format!("session {id}")))?;
    if dto.dirty {
        dto.changes = Some(published_changes(conn, &dto.session)?);
    }
    Ok(dto)
}

/// A10: why a published session is open again (`session_changes` rows past the publish; new
/// photos by creation time, which also covers changes made before that table existed).
fn published_changes(conn: &Connection, s: &Session) -> Result<PublishedChanges> {
    let published_at = s.published_at.unwrap_or(i64::MAX);
    let new_photos: i64 = conn.query_row("SELECT COUNT(*) FROM photos WHERE session_id=?1 AND classification<>'deleted' AND created_at>?2", params![s.id, published_at], |r| r.get(0)).map_err(db)?;
    let editor_edits: i64 = conn.query_row("SELECT COUNT(DISTINCT c.raw_path) FROM session_changes c WHERE c.session_id=?1 AND c.kind='editor' AND c.seq>?2 AND EXISTS(SELECT 1 FROM photos p WHERE p.session_id=?1 AND p.raw_path=c.raw_path AND p.classification IN ('main','condition'))", params![s.id, s.published_seq], |r| r.get(0)).map_err(db)?;
    let app_edits: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM session_changes WHERE session_id=?1 AND kind='app' AND seq>?2)", params![s.id, s.published_seq], |r| r.get(0)).map_err(db)?;
    // PD3: the dimension drawings delivered and redrawn since the publish.
    let new_drawings: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM session_changes WHERE session_id=?1 AND kind=?3 AND seq>?2",
            params![s.id, s.published_seq, SESSION_CHANGE_DRAWING],
            |r| r.get(0),
        )
        .map_err(db)?;
    let drawings_redrawn: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM session_changes WHERE session_id=?1 AND kind=?3 AND seq>?2)",
            params![s.id, s.published_seq, SESSION_CHANGE_DRAWING_REDRAWN],
            |r| r.get(0),
        )
        .map_err(db)?;
    let recorded: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM session_changes WHERE session_id=?1 AND seq>?2)",
            params![s.id, s.published_seq],
            |r| r.get(0),
        )
        .map_err(db)?;
    Ok(PublishedChanges {
        new_photos,
        editor_edits,
        new_drawings,
        drawings_redrawn,
        app_edits,
        // Changes counted before this version kept no reason.
        unrecorded: new_photos == 0 && !recorded,
    })
}

/// A10: one `session_changes` row for the change just counted on `session_id`.
fn record_change(
    conn: &Connection,
    session_id: i64,
    kind: &str,
    raw: Option<&str>,
    at: i64,
) -> Result<()> {
    conn.execute("INSERT INTO session_changes(session_id,seq,kind,raw_path,at) SELECT id,change_seq,?2,?3,?4 FROM sessions WHERE id=?1", params![session_id, kind, raw, at]).map_err(db)?;
    Ok(())
}

/// NE12 (projection L2): the photo read model. A native photo's Adjusted preview and thumbnail
/// are its develop row's native files; `photos.adjusted_preview_path` / `thumbnail_path` stay
/// Capture One's files only.
const PHOTO_COLUMNS: &str = "id,uid,session_id,raw_path,raw_hash,integrity,provider_ref,original_preview_path,CASE WHEN EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=photos.id AND d.source='native') THEN (SELECT d.preview_path FROM photo_develop d WHERE d.photo_id=photos.id) ELSE photos.adjusted_preview_path END,orientation,classification,position,captured_at,source,created_at,CASE WHEN EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=photos.id AND d.source='native') THEN (SELECT d.thumbnail_path FROM photo_develop d WHERE d.photo_id=photos.id) ELSE photos.thumbnail_path END";
/// NE12 (projection L2): a photo's Adjusted preview as the read model serves it.
const ADJUSTED_PREVIEW: &str = "CASE WHEN EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=photos.id AND d.source='native') THEN (SELECT d.preview_path FROM photo_develop d WHERE d.photo_id=photos.id) ELSE photos.adjusted_preview_path END";

fn photo_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Photo> {
    let integrity: String = r.get(5)?;
    let classification: String = r.get(10)?;
    let source: String = r.get(13)?;
    Ok(Photo {
        id: r.get(0)?,
        uid: r.get(1)?,
        session_id: r.get(2)?,
        raw_path: r.get(3)?,
        raw_hash: r.get(4)?,
        integrity: match integrity.as_str() {
            "raw_changed" => Integrity::RawChanged,
            "raw_missing" => Integrity::RawMissing,
            _ => Integrity::Ok,
        },
        provider_ref: r.get(6)?,
        original_preview_path: r.get(7)?,
        adjusted_preview_path: r.get(8)?,
        thumbnail_path: r.get(15)?,
        orientation: r.get(9)?,
        classification: match classification.as_str() {
            "main" => Classification::Main,
            "condition" => Classification::Condition,
            "deleted" => Classification::Deleted,
            _ => Classification::Unreviewed,
        },
        position: r.get(11)?,
        captured_at: r.get(12)?,
        source: if source == "import" {
            PhotoSource::Import
        } else {
            PhotoSource::Capture
        },
        created_at: r.get(14)?,
    })
}

fn photo(conn: &Connection, id: i64) -> Result<Photo> {
    conn.query_row(
        &format!("SELECT {PHOTO_COLUMNS} FROM photos WHERE id=?1"),
        [id],
        photo_row,
    )
    .optional()
    .map_err(db)?
    .ok_or_else(|| Error::NotFound(format!("photo {id}")))
}

fn raw_preview_state(conn: &Connection, raw: &str) -> Result<Option<RawPreviewState>> {
    // NE12 (projection L1): only a RAW's Capture One-sourced photos have a Capture One preview.
    conn.query_row("SELECT r.raw_path,r.adjusted_gen,r.rendered_gen,r.retouch_gen,r.last_own_write_at,(SELECT p.adjusted_preview_path FROM photos p WHERE p.raw_path=r.raw_path AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.id LIMIT 1),r.settings_fingerprint FROM raw_state r WHERE r.raw_path=?1 AND EXISTS(SELECT 1 FROM photos p WHERE p.raw_path=r.raw_path AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native'))", [raw], |r| Ok(RawPreviewState { raw_path:r.get(0)?, adjusted_gen:r.get(1)?, rendered_gen:r.get(2)?, retouch_gen:r.get(3)?, last_own_write_at:r.get(4)?, adjusted_preview_path:r.get(5)?, settings_fingerprint:r.get(6)? })).optional().map_err(db)
}

/// A16: which RAWs a preview-state read covers.
#[derive(Clone, Copy)]
enum PreviewScope {
    /// Every RAW with a photo (startup, focus and Capture One reopen checks; masters).
    All,
    /// The RAWs the recurring work looks at: a photo that is not deleted, in a session that is
    /// neither published (and unchanged since) nor cleared (owner 2026-11-18).
    Live,
    /// One session's photos that are not deleted (a session switch).
    Session(i64),
}

/// A16: one query for every RAW's preview state (it was one query per RAW, so each recurring
/// read grew with the library), in the same order as before: the active session's photos first
/// (main, condition, unreviewed, then by position), then the rest by capture time.
fn preview_states_where(conn: &Connection, scope: PreviewScope) -> Result<Vec<RawPreviewState>> {
    let active: Option<i64> = conn
        .query_row(
            "SELECT value FROM settings WHERE key='active_session_id'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(db)?
        .and_then(|v| v.parse().ok());
    let (filter, session) = match scope {
        PreviewScope::All => ("1=1", None),
        // NE12 (projection L1): the recurring work and a session switch look only at Capture
        // One-sourced photos.
        PreviewScope::Live => (
            "p.classification<>'deleted' AND NOT (s.published_at IS NOT NULL AND s.change_seq<=s.published_seq) AND NOT EXISTS (SELECT 1 FROM item_retention ir WHERE ir.item_id=s.item_id AND ir.cleared_at IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native')",
            None,
        ),
        PreviewScope::Session(id) => (
            "p.classification<>'deleted' AND p.session_id=?2 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native')",
            Some(id),
        ),
    };
    let sql = format!(
        "SELECT r.raw_path,r.adjusted_gen,r.rendered_gen,r.retouch_gen,r.last_own_write_at,(SELECT c.adjusted_preview_path FROM photos c WHERE c.raw_path=r.raw_path AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=c.id AND d.source='native') ORDER BY c.id LIMIT 1),r.settings_fingerprint FROM raw_state r JOIN photos p ON p.raw_path=r.raw_path JOIN sessions s ON s.id=p.session_id WHERE {filter} GROUP BY r.raw_path ORDER BY MIN(CASE WHEN p.session_id=?1 THEN 0 ELSE 1 END), MIN(CASE WHEN p.session_id=?1 THEN CASE p.classification WHEN 'main' THEN 0 WHEN 'condition' THEN 1 WHEN 'unreviewed' THEN 2 ELSE 3 END ELSE 4 END), MIN(CASE WHEN p.session_id=?1 THEN COALESCE(p.position,9223372036854775807) ELSE 9223372036854775807 END), MIN(p.captured_at), MIN(p.id)"
    );
    let mut stmt = conn.prepare(&sql).map_err(db)?;
    let row = |r: &rusqlite::Row<'_>| {
        Ok(RawPreviewState {
            raw_path: r.get(0)?,
            adjusted_gen: r.get(1)?,
            rendered_gen: r.get(2)?,
            retouch_gen: r.get(3)?,
            last_own_write_at: r.get(4)?,
            adjusted_preview_path: r.get(5)?,
            settings_fingerprint: r.get(6)?,
        })
    };
    let rows = match session {
        Some(id) => stmt.query_map(params![active, id], row),
        None => stmt.query_map(params![active], row),
    }
    .map_err(db)?;
    rows.collect::<rusqlite::Result<_>>().map_err(db)
}

fn job(conn: &Connection, id: i64) -> Result<Job> {
    conn.query_row(
        "SELECT id,kind,target,payload,status,attempts,next_attempt_at,error FROM jobs WHERE id=?1",
        [id],
        |r| {
            Ok(Job {
                id: r.get(0)?,
                kind: r.get(1)?,
                target: r.get(2)?,
                payload: r.get(3)?,
                status: r.get(4)?,
                attempts: r.get(5)?,
                next_attempt_at: r.get(6)?,
                error: r.get(7)?,
            })
        },
    )
    .optional()
    .map_err(db)?
    .ok_or_else(|| Error::NotFound(format!("job {id}")))
}

fn parse_step(step: &str) -> Result<PublishStep> {
    match step {
        "held" => Ok(PublishStep::Held),
        "prepare" => Ok(PublishStep::Prepare),
        "upload" => Ok(PublishStep::Upload),
        "update" => Ok(PublishStep::Update),
        "describe" => Ok(PublishStep::Describe),
        "done" => Ok(PublishStep::Done),
        "failed" => Ok(PublishStep::Failed),
        "cancelled" => Ok(PublishStep::Cancelled),
        _ => Err(Error::InvalidData(format!("invalid publish step: {step}"))),
    }
}

fn latest_publish(conn: &Connection, session_id: i64) -> Result<Option<LatestPublish>> {
    type PublishRow = (i64, String, Option<String>, Option<String>, i64, i64);
    let raw: Option<PublishRow> = conn.query_row(
        "SELECT pi.id,pi.step,pi.failed_step,pi.error,pi.uploaded,pi.total FROM publish_items pi JOIN publish_runs pr ON pr.id=pi.run_id WHERE pi.session_id=?1 AND pr.confirmed_at IS NOT NULL ORDER BY pr.confirmed_at DESC,pr.id DESC,pi.id DESC LIMIT 1",
        [session_id],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)),
    ).optional().map_err(db)?;
    raw.map(|(item_id, step, failed_step, error, uploaded, total)| {
        Ok(LatestPublish {
            item_id,
            step: parse_step(&step)?,
            failed_step: failed_step.map(|s| parse_step(&s)).transpose()?,
            error,
            uploaded,
            total,
        })
    })
    .transpose()
}

fn step_name(step: PublishStep) -> &'static str {
    match step {
        PublishStep::Held => "held",
        PublishStep::Prepare => "prepare",
        PublishStep::Upload => "upload",
        PublishStep::Update => "update",
        PublishStep::Describe => "describe",
        PublishStep::Done => "done",
        PublishStep::Failed => "failed",
        PublishStep::Cancelled => "cancelled",
    }
}

type PublishItemRow = (
    i64,
    i64,
    i64,
    bool,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    String,
    Option<String>,
    i64,
    i64,
    Option<String>,
    Option<i64>,
    String,
);
fn publish_item(conn: &Connection, id: i64) -> Result<PublishItem> {
    let row: PublishItemRow = conn.query_row(
        "SELECT id,run_id,session_id,create_item,title,frozen_main,frozen_condition,frozen_attributes,announced_removals,confirmed_change_seq,step,failed_step,uploaded,total,error,(SELECT CAST(value AS INTEGER) FROM settings WHERE key='publish_export:'||publish_items.id),frozen_item_type FROM publish_items WHERE id=?1", [id],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?,r.get(9)?,r.get(10)?,r.get(11)?,r.get(12)?,r.get(13)?,r.get(14)?,r.get(15)?,r.get(16)?))
    ).optional().map_err(db)?.ok_or_else(|| Error::NotFound(format!("publish item {id}")))?;
    let (origin, pending, resolved, released, details_only): (Option<String>, Option<String>, Option<String>, Option<i64>, bool) = conn.query_row(
        "SELECT frozen_attribute_origin,pending_conflicts,resolved_attributes,released_at,details_only FROM publish_items WHERE id=?1", [id],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
    ).map_err(db)?;
    // ID4 (PB.3): absent on items confirmed before the column existed.
    let (frozen_illustrations, frozen_worker): (Option<String>, Option<String>) = conn
        .query_row(
            "SELECT frozen_illustrations, frozen_worker FROM publish_items WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(db)?;
    Ok(PublishItem {
        id: row.0,
        run_id: row.1,
        session_id: row.2,
        create_item: row.3,
        title: row.4.unwrap_or_default(),
        frozen_item_type: row.16,
        frozen_main: from_json(row.5.as_deref().unwrap_or("[]"))?,
        frozen_condition: from_json(row.6.as_deref().unwrap_or("[]"))?,
        frozen_attributes: from_json(row.7.as_deref().unwrap_or("{}"))?,
        frozen_attribute_origin: from_json(origin.as_deref().unwrap_or("{}"))?,
        pending_conflicts: from_json(pending.as_deref().unwrap_or("{}"))?,
        resolved_attributes: from_json(resolved.as_deref().unwrap_or("{}"))?,
        released_at: released,
        announced_removals: from_json(row.8.as_deref().unwrap_or("[]"))?,
        confirmed_change_seq: row.9.unwrap_or_default(),
        step: parse_step(&row.10)?,
        failed_step: row.11.as_deref().map(parse_step).transpose()?,
        uploaded: row.12,
        total: row.13,
        error: row.14,
        export_run_id: row.15,
        details_only,
        frozen_illustrations: from_json(frozen_illustrations.as_deref().unwrap_or("[]"))?,
        frozen_worker,
    })
}

/// MG7: the columns `completion_row` reads, in order.
const COMPLETION_COLUMNS: &str = "id, session_id, item_id, session_ref, worker_id, item_ref, \
     work_ref, untracked, state, attempts, next_at, held_reason, result, final_at, created_at";

type CompletionRow = (psm_core::domain::work::Completion, String, String);

/// One `work_completions` row (its item reference and state still text).
fn completion_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<CompletionRow> {
    Ok((
        psm_core::domain::work::Completion {
            id: r.get(0)?,
            session_id: r.get(1)?,
            item_id: r.get(2)?,
            session_ref: r.get(3)?,
            worker_id: r.get(4)?,
            item: psm_core::domain::work::ItemRef {
                supplier_id: None,
                barcode: None,
                sku: None,
            },
            work_ref: r.get(6)?,
            untracked: r.get(7)?,
            state: psm_core::domain::work::CompletionState::Pending,
            attempts: r.get(9)?,
            next_at: r.get(10)?,
            held_reason: r.get(11)?,
            result: r.get(12)?,
            final_at: r.get(13)?,
            created_at: r.get(14)?,
        },
        r.get(5)?,
        r.get(8)?,
    ))
}

fn map_completion(
    (mut row, item_ref, state): CompletionRow,
) -> Result<psm_core::domain::work::Completion> {
    row.item = from_json(&item_ref)?;
    row.state = psm_core::domain::work::CompletionState::parse(&state)
        .ok_or_else(|| Error::InvalidData(format!("completion state {state}")))?;
    Ok(row)
}

/// The columns `photo_link_row` reads, in order.
const PHOTO_LINK_COLUMNS: &str = "photo_id,item_id,role,external_id,upload_state,export_sha256,superseded_ids,revision,retouch_gen,slot,composition_rev";
type PhotoLinkRow = (
    i64,
    i64,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    i64,
    i64,
    String,
    i64,
);
fn photo_link_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PhotoLinkRow> {
    Ok((
        r.get(0)?,
        r.get(1)?,
        r.get(2)?,
        r.get(3)?,
        r.get(4)?,
        r.get(5)?,
        r.get(6)?,
        r.get(7)?,
        r.get(8)?,
        r.get(9)?,
        r.get(10)?,
    ))
}
fn map_photo_link(row: PhotoLinkRow) -> Result<PhotoLink> {
    Ok(PhotoLink {
        photo_id: row.0,
        item_id: row.1,
        role: row.2,
        slot: parse_slot(&row.9)?,
        external_id: row.3,
        upload_state: row.4,
        export_sha256: row.5,
        superseded_ids: from_json(row.6.as_deref().unwrap_or("[]"))?,
        revision: row.7,
        retouch_gen: row.8,
        composition_rev: row.10,
    })
}
fn parse_slot(text: &str) -> Result<OutputSlot> {
    serde_json::from_value(serde_json::Value::String(text.into()))
        .map_err(|_| Error::InvalidData(format!("unknown output slot {text}")))
}

fn enqueue_mirror_tag(conn: &Connection, raw_path: &str, photo_id: i64, now_ms: i64) -> Result<()> {
    // NE12 (MC-ND14 §3, 10K MC-ND4; projection L5): a native photo never sets a colour tag in
    // Capture One (arrival, placement, review, undo and keep-published all queue it here).
    if super::develop::is_native(conn, photo_id)? {
        return Ok(());
    }
    let payload = serde_json::json!({"photo_id": photo_id}).to_string();
    let queued: Option<i64> = conn.query_row("SELECT id FROM jobs WHERE kind='mirror_tag' AND target=?1 AND status='queued' ORDER BY id DESC LIMIT 1", [raw_path], |r| r.get(0)).optional().map_err(db)?;
    if let Some(id) = queued {
        conn.execute(
            "UPDATE jobs SET payload=?1,next_attempt_at=?2,error=NULL,updated_at=?2 WHERE id=?3",
            params![payload, now_ms, id],
        )
        .map_err(db)?;
    } else {
        conn.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('mirror_tag',?1,?2,'queued',0,?3,?3,?3)",params![raw_path,payload,now_ms]).map_err(db)?;
    }
    Ok(())
}

const QUICK_COLUMNS: &str = "q.exposure_id,q.file,q.width,q.height,q.seq,q.age_ms,q.created_at";

fn quick_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<QuickPicture> {
    Ok(QuickPicture {
        exposure_id: r.get(0)?,
        file: r.get(1)?,
        width: r.get(2)?,
        height: r.get(3)?,
        seq: r.get(4)?,
        age_ms: r.get(5)?,
        created_at: r.get(6)?,
    })
}

/// QP3 (CR14): the quick picture of an exposure.
fn quick_of_exposure(conn: &Connection, exposure_id: i64) -> Result<Option<QuickPicture>> {
    conn.query_row(
        &format!("SELECT {QUICK_COLUMNS} FROM quick_pictures q WHERE q.exposure_id=?1"),
        [exposure_id],
        quick_row,
    )
    .optional()
    .map_err(db)
}

/// QF1 (CR16): the held framing of an exposure.
fn held_framing_of(conn: &Connection, exposure_id: i64) -> Result<Option<HeldFramingRow>> {
    let row = conn
        .query_row(
            "SELECT exposure_id,values_json,revision,photo_id,photo_revision,updated_at FROM \
             held_framings WHERE exposure_id=?1",
            [exposure_id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()
        .map_err(db)?;
    row.map(
        |(exposure_id, values, revision, photo_id, photo_revision, updated_at)| {
            Ok(HeldFramingRow {
                exposure_id,
                values: serde_json::from_str(&values)
                    .map_err(|e| Error::InvalidData(e.to_string()))?,
                revision,
                photo_id,
                photo_revision,
                updated_at,
            })
        },
    )
    .transpose()
}

/// QP4 (CR14): the quick picture of a photo: the exposure of the latest filed, non-duplicate
/// delivery whose `final_path` is the photo's RAW (CS2's join).
fn quick_of_photo(conn: &Connection, photo_id: i64) -> Result<Option<QuickPicture>> {
    conn.query_row(
        &format!(
            "SELECT {QUICK_COLUMNS} FROM photos p JOIN camera_deliveries d ON d.final_path=p.raw_path \
             AND d.state='done' AND d.outcome!='duplicate' JOIN quick_pictures q ON \
             q.exposure_id=d.exposure_id WHERE p.id=?1 ORDER BY d.id DESC LIMIT 1"
        ),
        [photo_id],
        quick_row,
    )
    .optional()
    .map_err(db)
}

pub struct SqliteTx<'a> {
    tx: Transaction<'a>,
    default_shape: String,
    /// NE12: the store's `development.source` when the transaction began (MC-ND14 §1).
    new_session_source: DevelopSource,
    /// CR10 RU5: closures to run after the commit (`StoreTx::after_commit`).
    after_commit: Vec<Box<dyn FnOnce() + Send>>,
}

impl SqliteTx<'_> {
    pub fn conn(&self) -> &Connection {
        &self.tx
    }
}

/// The `research_feedback` rows matching `filter` (a `WHERE` clause over `params`), oldest first.
fn feedback_rows(
    conn: &rusqlite::Connection,
    filter: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<Feedback>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT id,item_id,key,suggested_value,confidence,final_value,action,at,step_token FROM research_feedback {filter} ORDER BY id"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map(params, |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, Option<String>>(8)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    rows.into_iter()
        .map(
            |(
                id,
                item_id,
                key,
                suggested_value,
                confidence,
                final_value,
                action,
                at,
                step_token,
            )| {
                Ok(Feedback {
                    id,
                    item_id,
                    key,
                    suggested_value,
                    confidence: AiConfidence::parse(&confidence)
                        .ok_or_else(|| Error::InvalidData("feedback confidence".into()))?,
                    final_value,
                    action: FeedbackAction::parse(&action)
                        .ok_or_else(|| Error::InvalidData("feedback action".into()))?,
                    at,
                    step_token,
                })
            },
        )
        .collect()
}

impl StoreTx for SqliteTx<'_> {
    fn template_by_id(&self, id: i64) -> Result<Template> {
        template_read(&self.tx, id)
    }
    fn template_rules(&self, template_id: i64) -> Result<Vec<Rule>> {
        template_rules_read(&self.tx, template_id)
    }
    fn template_rule_owner(&self, rule_id: i64) -> Result<Option<i64>> {
        self.tx
            .query_row(
                "SELECT template_id FROM template_rules WHERE id=?1",
                [rule_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
    }
    fn template_rule_shot_owner(&self, shot_id: i64) -> Result<Option<i64>> {
        self.tx
            .query_row(
                "SELECT rule_id FROM template_rule_shots WHERE id=?1",
                [shot_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
    }
    fn template_rule_insert(&mut self, template_id: i64, at: i64) -> Result<i64> {
        self.tx
            .execute(
                "INSERT INTO template_rules(template_id, position, name, auto_name, created_at, updated_at) \
                 VALUES (?1, (SELECT COALESCE(MAX(position), 0) + 1 FROM template_rules WHERE template_id=?1), NULL, 'New set', ?2, ?2)",
                params![template_id, at],
            )
            .map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn template_rule_save(&mut self, rule: &Rule, at: i64) -> Result<()> {
        let tx = &self.tx;
        tx.execute(
            "UPDATE template_rules SET position=?2, name=?3, auto_name=?4, updated_at=?5, final_order=?6, shoot_order=?7 WHERE id=?1",
            params![
                rule.id,
                rule.position,
                rule.name,
                rule.auto_name,
                at,
                order_text(rule.final_order.as_ref())?,
                order_text(rule.shoot_order.as_ref())?
            ],
        )
        .map_err(db)?;
        tx.execute(
            "DELETE FROM template_rule_conditions WHERE rule_id=?1",
            [rule.id],
        )
        .map_err(db)?;
        for (n, c) in rule.conditions.iter().enumerate() {
            let values =
                serde_json::to_string(&c.values).map_err(|e| Error::InvalidData(e.to_string()))?;
            // NC8 (CR19): `test` only ever holds a name an older build reads (CR17's seven); the
            // two newer tests are stored as their nearest stand-in with the exact test beside it.
            let (test, exact) = match c.test {
                TestKind::GreaterThan => (TestKind::AtLeast, Some(c.test.as_str())),
                TestKind::LessThan => (TestKind::AtMost, Some(c.test.as_str())),
                other => (other, None),
            };
            tx.execute(
                "INSERT INTO template_rule_conditions(rule_id, position, integration, key, kind, test, rule_values, unit, test_exact) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![rule.id, n as i64 + 1, c.integration, c.key, c.kind.as_str(), test.as_str(), values, c.unit, exact],
            )
            .map_err(db)?;
        }
        tx.execute(
            "DELETE FROM template_rule_changes WHERE rule_id=?1",
            [rule.id],
        )
        .map_err(db)?;
        for ch in &rule.changes {
            let shape = ch
                .shape
                .map(|shape| shape.map_or("none", |s| s.as_str()).to_owned());
            tx.execute(
                "INSERT INTO template_rule_changes(rule_id, container_id, left_out, split, shape, zoom, frame_x, frame_y, example_file, name, description, look_id, cleanup) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    rule.id,
                    ch.container_id,
                    i64::from(ch.left_out),
                    ch.split.map(i64::from),
                    shape,
                    ch.zoom,
                    ch.frame_position.map(|p| p.x),
                    ch.frame_position.map(|p| p.y),
                    ch.example_file,
                    ch.name,
                    ch.description,
                    look_change_stored(ch.look),
                    cleanup_text(ch.cleanup.as_ref())?
                ],
            )
            .map_err(db)?;
        }
        let kept = serde_json::to_string(&rule.added.iter().map(|a| a.id).collect::<Vec<_>>())
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        // CR11 CP3: the comparisons naming an added shot this save drops (added-shot ids are
        // never reused and never a type container's).
        tx.execute(
            "DELETE FROM template_comparisons WHERE container_id IN (SELECT id FROM template_rule_shots WHERE rule_id=?1 AND id NOT IN (SELECT value FROM json_each(?2))) \
             OR other_container_id IN (SELECT id FROM template_rule_shots WHERE rule_id=?1 AND id NOT IN (SELECT value FROM json_each(?2)))",
            params![rule.id, kept],
        )
        .map_err(db)?;
        tx.execute(
            "DELETE FROM template_rule_shots WHERE rule_id=?1 AND id NOT IN (SELECT value FROM json_each(?2))",
            params![rule.id, kept],
        )
        .map_err(db)?;
        for a in &rule.added {
            tx.execute(
                "UPDATE template_rule_shots SET example_file=?3, name=?4, description=?5, split=?6, shape=?7, zoom=?8, frame_x=?9, frame_y=?10, final_after=?11, final_rank=?12, shoot_after=?13, shoot_rank=?14, look_id=?15, cleanup=?16 WHERE id=?1 AND rule_id=?2",
                params![
                    a.id,
                    rule.id,
                    a.example_file,
                    a.name,
                    a.description,
                    i64::from(a.presets.split),
                    a.presets.shape.map(|s| s.as_str()),
                    a.presets.zoom,
                    a.presets.frame_position.x,
                    a.presets.frame_position.y,
                    a.final_after,
                    a.final_rank,
                    a.shoot_after,
                    a.shoot_rank,
                    a.presets.look,
                    cleanup_text(a.presets.cleanup.as_ref())?
                ],
            )
            .map_err(db)?;
        }
        Ok(())
    }
    fn template_rule_shot_insert(&mut self, rule_id: i64) -> Result<i64> {
        self.tx
            .execute(
                "INSERT INTO template_rule_shots(rule_id) VALUES (?1)",
                [rule_id],
            )
            .map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn template_rule_delete(&mut self, rule_id: i64) -> Result<()> {
        template_rule_rows_delete(&self.tx, rule_id)
    }
    fn template_comparisons(&self, template_id: i64) -> Result<Vec<(CardRef, CardRef)>> {
        let rule = |id: i64| (id != 0).then_some(id);
        let mut stmt = self
            .tx
            .prepare(
                "SELECT rule_id, container_id, other_template_id, other_rule_id, other_container_id \
                 FROM template_comparisons WHERE template_id=?1 ORDER BY rule_id, container_id",
            )
            .map_err(db)?;
        stmt.query_map([template_id], |r| {
            Ok((
                CardRef {
                    template_id,
                    rule_id: rule(r.get(0)?),
                    container_id: r.get(1)?,
                },
                CardRef {
                    template_id: r.get(2)?,
                    rule_id: rule(r.get(3)?),
                    container_id: r.get(4)?,
                },
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn template_comparison_put(&mut self, card: &CardRef, other: &CardRef, at: i64) -> Result<()> {
        self.tx
            .execute(
                "INSERT INTO template_comparisons(template_id, rule_id, container_id, other_template_id, other_rule_id, other_container_id, created_at) \
                 VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(template_id, rule_id, container_id) DO UPDATE SET \
                 other_template_id=excluded.other_template_id, other_rule_id=excluded.other_rule_id, \
                 other_container_id=excluded.other_container_id, created_at=excluded.created_at",
                params![
                    card.template_id,
                    card.rule_id.unwrap_or(0),
                    card.container_id,
                    other.template_id,
                    other.rule_id.unwrap_or(0),
                    other.container_id,
                    at
                ],
            )
            .map_err(db)?;
        Ok(())
    }
    fn template_comparison_delete(&mut self, card: &CardRef) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM template_comparisons WHERE template_id=?1 AND rule_id=?2 AND container_id=?3",
                params![card.template_id, card.rule_id.unwrap_or(0), card.container_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn session_rule(&self, session_id: i64) -> Result<Option<SessionRule>> {
        session_rule_read(&self.tx, session_id)
    }
    fn session_rule_put(&mut self, row: &SessionRule) -> Result<()> {
        let slots =
            serde_json::to_string(&row.slots).map_err(|e| Error::InvalidData(e.to_string()))?;
        self.tx
            .execute(
                "INSERT INTO session_template_rules(session_id, rule_id, slots) VALUES (?1,?2,?3) \
                 ON CONFLICT(session_id) DO UPDATE SET rule_id=excluded.rule_id, slots=excluded.slots",
                params![row.session_id, row.rule_id, slots],
            )
            .map_err(db)?;
        Ok(())
    }
    fn after_commit(&mut self, run: Box<dyn FnOnce() + Send>) {
        self.after_commit.push(run);
    }
    fn template_for_session(&self, session_id: i64) -> Result<Option<Template>> {
        let Some(item_id) = session(&self.tx, session_id)?.session.item_id else {
            return Ok(None);
        };
        let key = psm_core::mechanisms::template::type_key(&item(&self.tx, item_id)?.item_type);
        let id: Option<i64> = self
            .tx
            .query_row(
                "SELECT id FROM shooting_templates WHERE type_key=?1",
                [key],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        id.map(|id| template_read(&self.tx, id)).transpose()
    }
    fn template_cleanup_write(
        &mut self,
        container_id: i64,
        cleanup: Option<&psm_core::domain::studio::CleanupPreset>,
        at: i64,
    ) -> Result<Template> {
        let owner = template_owner(&self.tx, container_id)?;
        let text = cleanup_text(cleanup)?;
        self.tx
            .execute(
                "UPDATE template_containers SET cleanup=?2 WHERE id=?1",
                params![container_id, text],
            )
            .map_err(db)?;
        template_touch(&self.tx, owner, at)?;
        template_read(&self.tx, owner)
    }
    fn photos_bound_to_container(&self, container_id: i64) -> Result<Vec<i64>> {
        let mut stmt = self.tx.prepare("SELECT photo_id FROM photo_places WHERE shot_bound=1 AND shot_container_id=?1 ORDER BY photo_id").map_err(db)?;
        stmt.query_map([container_id], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)
    }
    fn shot_keys(&self, session_id: i64) -> Result<Vec<ShotKey>> {
        let mut stmt = self.tx.prepare("SELECT p.id,COALESCE(pp.key_at,p.captured_at,p.created_at),COALESCE(pp.key_name,(SELECT d.file_key FROM camera_deliveries d WHERE d.final_path=p.raw_path AND d.state='done' AND d.outcome!='duplicate' ORDER BY d.id DESC LIMIT 1)),COALESCE(pp.released,0),(SELECT d.exposure_id FROM camera_deliveries d WHERE d.final_path=p.raw_path AND d.state='done' AND d.outcome!='duplicate' ORDER BY d.id DESC LIMIT 1) FROM photos p LEFT JOIN photo_places pp ON pp.photo_id=p.id WHERE p.session_id=?1 ORDER BY p.id").map_err(db)?;
        stmt.query_map([session_id], |r| {
            Ok(ShotKey {
                photo_id: r.get(0)?,
                at: r.get(1)?,
                name: r.get(2)?,
                released: r.get::<_, i64>(3)? != 0,
                exposure_id: r.get(4)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn hold_times(&self, session_id: i64, now_ms: i64) -> Result<Vec<(i64, i64)>> {
        let mut stmt = self.tx.prepare("SELECT e.exposed_at,e.id FROM camera_exposures e WHERE e.session_id=?1 AND ?2-e.exposed_at<=?3 AND e.kind IS NULL AND NOT EXISTS(SELECT 1 FROM camera_deliveries d JOIN photos p ON p.session_id=e.session_id AND p.raw_path=d.final_path WHERE d.exposure_id=e.id AND d.outcome!='duplicate') ORDER BY e.exposed_at,e.id").map_err(db)?;
        stmt.query_map(
            params![session_id, now_ms, psm_core::domain::camera::FIFO_WINDOW_MS],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn exposure_shot(&self, exposure_id: i64) -> Result<Option<ShotBinding>> {
        self.tx
            .query_row(
                "SELECT shot_bound,shot_container_id FROM camera_exposures WHERE id=?1",
                [exposure_id],
                |r| {
                    Ok((r.get::<_, i64>(0)? != 0).then_some(ShotBinding {
                        container_id: r.get(1)?,
                    }))
                },
            )
            .optional()
            .map(Option::flatten)
            .map_err(db)
    }
    fn quick_picture(&self, exposure_id: i64) -> Result<Option<QuickPicture>> {
        quick_of_exposure(&self.tx, exposure_id)
    }
    fn quick_picture_for_photo(&self, photo_id: i64) -> Result<Option<QuickPicture>> {
        quick_of_photo(&self.tx, photo_id)
    }
    fn held_framing(&self, exposure_id: i64) -> Result<Option<HeldFramingRow>> {
        held_framing_of(&self.tx, exposure_id)
    }
    fn put_held_framing(&mut self, row: &HeldFramingRow) -> Result<()> {
        let values =
            serde_json::to_string(&row.values).map_err(|e| Error::InvalidData(e.to_string()))?;
        self.tx
            .execute(
                "INSERT OR REPLACE INTO held_framings(exposure_id,values_json,revision,photo_id,\
                 photo_revision,updated_at) VALUES (?1,?2,?3,?4,?5,?6)",
                params![
                    row.exposure_id,
                    values,
                    row.revision,
                    row.photo_id,
                    row.photo_revision,
                    row.updated_at
                ],
            )
            .map_err(db)?;
        Ok(())
    }
    fn exposure_in_session(&self, exposure_id: i64, session_id: i64) -> Result<bool> {
        self.tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM camera_exposures WHERE id=?1 AND session_id=?2)",
                params![exposure_id, session_id],
                |r| r.get(0),
            )
            .map_err(db)
    }
    fn session_photo_exposures(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, i64>> {
        let mut stmt = self
            .tx
            .prepare(
                "SELECT p.id,(SELECT d.exposure_id FROM camera_deliveries d WHERE \
                 d.final_path=p.raw_path AND d.state='done' AND d.outcome!='duplicate' ORDER BY \
                 d.id DESC LIMIT 1) FROM photos p WHERE p.session_id=?1",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([session_id], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        Ok(rows
            .into_iter()
            .filter_map(|(photo, exposure)| exposure.map(|e| (photo, e)))
            .collect())
    }
    fn session_quick_pictures(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, QuickPicture>> {
        // `quick_of_photo` for every photo of the session in one query (SA4).
        let mut stmt = self
            .tx
            .prepare(&format!(
                "SELECT {QUICK_COLUMNS},p.id FROM photos p JOIN camera_deliveries d ON \
                 d.final_path=p.raw_path AND d.state='done' AND d.outcome!='duplicate' JOIN \
                 quick_pictures q ON q.exposure_id=d.exposure_id WHERE p.session_id=?1 \
                 ORDER BY p.id,d.id DESC"
            ))
            .map_err(db)?;
        let rows = stmt
            .query_map([session_id], |r| Ok((r.get::<_, i64>(7)?, quick_row(r)?)))
            .map_err(db)?;
        let mut out = std::collections::HashMap::new();
        for row in rows {
            let (photo_id, quick) = row.map_err(db)?;
            out.entry(photo_id).or_insert(quick);
        }
        Ok(out)
    }
    fn session_place_rows(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, PlaceRow>> {
        let mut stmt = self
            .tx
            .prepare(&format!(
                "SELECT {PLACE_COLUMNS} FROM photo_places pp JOIN photos p ON p.id=pp.photo_id \
                 WHERE p.session_id=?1"
            ))
            .map_err(db)?;
        let rows = stmt.query_map([session_id], place_row).map_err(db)?;
        rows.map(|r| r.map(|row| (row.photo_id, row)).map_err(db))
            .collect()
    }
    fn session_compositions(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, Composition>> {
        let mut stmt = self
            .tx
            .prepare(&format!(
                "SELECT {COMPOSITION_SELECT} JOIN photos p ON p.id=c.photo_id WHERE p.session_id=?1"
            ))
            .map_err(db)?;
        let rows = stmt.query_map([session_id], composition_row).map_err(db)?;
        rows.map(|r| r.map(|c| (c.photo_id, c)).map_err(db))
            .collect()
    }
    fn insert_exposure(&mut self, e: &NewExposure) -> Result<i64> {
        insert_exposure_row(&self.tx, e)
    }
    fn match_late_exposure(
        &mut self,
        exposure_id: i64,
        session_id: Option<i64>,
        from: i64,
        to: i64,
    ) -> Result<Option<LateMatch>> {
        // LR1: same session (NULL-safe), filed within `from..=to`; never writes the exposure's session.
        let row: Option<(i64, i64, Option<i64>, String)> = self
            .tx
            .query_row(
                "SELECT d.id,d.completed_at,(SELECT p.id FROM photos p WHERE p.raw_path=d.final_path ORDER BY p.id LIMIT 1),d.outcome FROM camera_deliveries d WHERE d.exposure_id IS NULL AND d.state='done' AND d.outcome!='duplicate' AND d.session_id IS ?3 AND d.completed_at BETWEEN ?1 AND ?2 ORDER BY d.completed_at,d.id LIMIT 1",
                params![from, to, session_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(db)?;
        let Some((delivery_id, completed_at, photo_id, outcome)) = row else {
            return Ok(None);
        };
        // SC1 (projection L1): the wide plate's file has no photo and gives no binding.
        let plate = outcome == DeliveryOutcome::Plate.as_str();
        self.tx
            .execute(
                "UPDATE camera_deliveries SET exposure_id=?1, association='fifo' WHERE id=?2",
                params![exposure_id, delivery_id],
            )
            .map_err(db)?;
        self.tx
            .execute(
                "UPDATE camera_exposures SET status='received' WHERE id=?1",
                params![exposure_id],
            )
            .map_err(db)?;
        let binding = match photo_id {
            Some(id) => photo_place_read(&self.tx, id)?.and_then(|row| row.shot),
            None => None,
        };
        if let Some(shot) = binding {
            self.tx
                .execute(
                    "UPDATE camera_exposures SET shot_bound=1,shot_container_id=?2 WHERE id=?1",
                    params![exposure_id, shot.container_id],
                )
                .map_err(db)?;
        }
        Ok(Some(LateMatch {
            delivery_id,
            completed_at,
            binding: binding.filter(|_| !plate),
            plate,
        }))
    }
    fn open_plate_arm(&self) -> Result<Option<psm_core::domain::studio::PlateArm>> {
        super::studio::open_arm(&self.tx)
    }
    fn end_plate_arm(
        &mut self,
        id: i64,
        by: psm_core::domain::studio::ArmEnd,
        at: i64,
    ) -> Result<()> {
        super::studio::end_arm(&self.tx, id, by, at)
    }
    fn set_exposure_plate(&mut self, exposure_id: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE camera_exposures SET kind='plate',shot_bound=0,shot_container_id=NULL WHERE id=?1",
                [exposure_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn active_wide_plate(&self) -> Result<Option<psm_core::domain::studio::Plate>> {
        super::studio::active_wide_plate(&self.tx)
    }
    fn photo_place_row(&self, photo_id: i64) -> Result<Option<PlaceRow>> {
        photo_place_read(&self.tx, photo_id)
    }
    fn photo_place_put(&mut self, row: &PlaceRow) -> Result<()> {
        self.tx.execute("INSERT INTO photo_places(photo_id,slot,place_by_hand,frame_by_hand,released,key_at,key_name,pending_zoom,shot_bound,shot_container_id,pending_frame_x,pending_frame_y) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(photo_id) DO UPDATE SET slot=excluded.slot,place_by_hand=excluded.place_by_hand,frame_by_hand=excluded.frame_by_hand,released=excluded.released,key_at=excluded.key_at,key_name=excluded.key_name,pending_zoom=excluded.pending_zoom,shot_bound=excluded.shot_bound,shot_container_id=excluded.shot_container_id,pending_frame_x=excluded.pending_frame_x,pending_frame_y=excluded.pending_frame_y", params![row.photo_id,row.slot,row.place_by_hand as i64,row.frame_by_hand as i64,row.released as i64,row.key_at,row.key_name,row.pending_zoom,row.shot.is_some() as i64,row.shot.and_then(|b| b.container_id),row.pending_frame_position.map(|p| p.x),row.pending_frame_position.map(|p| p.y)]).map_err(db)?;
        Ok(())
    }
    fn photo_place_mark(
        &mut self,
        photo_id: i64,
        place: bool,
        frame: bool,
        slot: Option<i64>,
    ) -> Result<()> {
        let photo = photo(&self.tx, photo_id)?;
        if self
            .template_for_session(photo.session_id)?
            .is_none_or(|t| t.containers.is_empty())
        {
            return Ok(());
        }
        let mut row = photo_place_read(&self.tx, photo_id)?.unwrap_or(PlaceRow {
            photo_id,
            ..PlaceRow::default()
        });
        if place {
            row.place_by_hand = true;
            // The slot is the container the photo was last in: a classification or a Deny keeps
            // it (undo brings the photo back to it); only a Main photo is given a new one.
            if slot.is_some() && photo.classification == Classification::Main {
                row.slot = slot;
            }
        }
        if frame {
            row.frame_by_hand = true;
            row.pending_zoom = None;
            row.pending_frame_position = None;
        }
        self.photo_place_put(&row)
    }
    fn photo_place_delete(&mut self, photo_id: i64) -> Result<()> {
        self.tx
            .execute("DELETE FROM photo_places WHERE photo_id=?1", [photo_id])
            .map_err(db)?;
        Ok(())
    }
    fn template_frame_unknown(
        &mut self,
        photo_id: i64,
        kind: psm_core::domain::composition::CompositionKind,
        shape: psm_core::domain::composition::Shape,
        origin: Origin,
        zoom: Option<u8>,
        position: Option<FramePosition>,
        at: i64,
    ) -> Result<()> {
        self.tx.execute("UPDATE compositions SET kind=?2,shape=?3,orientation='named',x=NULL,y=NULL,w=NULL,h=NULL,origin=?4,revision=revision+1,state='ok',review_reason=NULL,updated_at=?5 WHERE photo_id=?1",params![photo_id,kind.as_str(),shape.as_str(),origin.as_str(),at]).map_err(db)?;
        self.tx
            .execute(
                "UPDATE photo_places SET pending_zoom=?2, pending_frame_x=?3, pending_frame_y=?4 WHERE photo_id=?1",
                params![photo_id, zoom, position.map(|p| p.x), position.map(|p| p.y)],
            )
            .map_err(db)?;
        Ok(())
    }
    fn default_shape(&self) -> psm_core::domain::composition::Shape {
        psm_core::domain::composition::Shape::parse(&self.default_shape)
            .unwrap_or(psm_core::domain::composition::Shape::Square)
    }
    fn enqueue_mirror_tag(&mut self, raw_path: &str, photo_id: i64, now_ms: i64) -> Result<()> {
        enqueue_mirror_tag(&self.tx, raw_path, photo_id, now_ms)
    }
    fn set_photo_denied(&mut self, id: i64, at: i64) -> Result<()> {
        self.tx
            .execute(
                "INSERT INTO photo_denials(photo_id,denied_at,files_deleted_at) VALUES (?1,?2,NULL) ON CONFLICT(photo_id) DO UPDATE SET denied_at=excluded.denied_at WHERE files_deleted_at IS NULL",
                params![id, at],
            )
            .map_err(db)?;
        Ok(())
    }
    fn photo_denied_at(&self, id: i64) -> Result<Option<i64>> {
        self.tx
            .query_row(
                "SELECT denied_at FROM photo_denials WHERE photo_id=?1 AND files_deleted_at IS NULL",
                [id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
    }
    fn session(&self, id: i64) -> Result<Session> {
        Ok(session(&self.tx, id)?.session)
    }
    fn session_dto(&self, id: i64) -> Result<SessionDto> {
        session(&self.tx, id)
    }
    fn active_session_id(&self) -> Result<Option<i64>> {
        self.tx
            .query_row(
                "SELECT value FROM settings WHERE key='active_session_id'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(db)?
            .map(|s| {
                s.parse::<i64>()
                    .map_err(|e| Error::InvalidData(e.to_string()))
            })
            .transpose()
    }
    fn latest_publish(&self, session_id: i64) -> Result<Option<LatestPublish>> {
        latest_publish(&self.tx, session_id)
    }
    fn remote_input(&self, session_id: i64) -> Result<RemoteInput> {
        remote_input_from(&self.tx, session_id)
    }
    fn photo_link(
        &self,
        photo_id: i64,
        item_id: i64,
        role: &str,
        slot: OutputSlot,
    ) -> Result<Option<PhotoLink>> {
        photo_link_from(&self.tx, photo_id, item_id, role, slot)
    }
    fn photo(&self, id: i64) -> Result<Photo> {
        photo(&self.tx, id)
    }
    fn photos(&self, session_id: i64) -> Result<Vec<Photo>> {
        let mut stmt = self.tx.prepare(&format!("SELECT {PHOTO_COLUMNS} FROM photos WHERE session_id=?1 ORDER BY CASE classification WHEN 'main' THEN 0 WHEN 'condition' THEN 1 WHEN 'unreviewed' THEN 2 ELSE 3 END,position,captured_at,id")).map_err(db)?;
        let rows = stmt.query_map([session_id], photo_row).map_err(db)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db)
    }
    fn set_photo_review(
        &mut self,
        id: i64,
        session_id: i64,
        classification: Classification,
        position: Option<i64>,
    ) -> Result<()> {
        self.tx
            .execute(
                "UPDATE photos SET session_id=?1,classification=?2,position=?3 WHERE id=?4",
                params![session_id, classification.as_str(), position, id],
            )
            .map_err(db)?;
        if classification != Classification::Deleted {
            // P66: a restored photo is no longer denied (unless its files are already gone).
            self.tx
                .execute(
                    "DELETE FROM photo_denials WHERE photo_id=?1 AND files_deleted_at IS NULL",
                    [id],
                )
                .map_err(db)?;
        }
        Ok(())
    }
    fn set_positions(&mut self, positions: &[(i64, i64)]) -> Result<()> {
        for (id, position) in positions {
            self.tx
                .execute(
                    "UPDATE photos SET position=?1 WHERE id=?2",
                    params![position, id],
                )
                .map_err(db)?;
        }
        Ok(())
    }
    fn copy_photo(
        &mut self,
        photo: &Photo,
        target_session: i64,
        position: Option<i64>,
    ) -> Result<i64> {
        let uid = uuid::Uuid::new_v4().to_string();
        // NE12 (projection L2): the copy takes the original's Capture One files (the stored
        // columns), never the native ones the read model serves.
        self.tx.execute("INSERT INTO photos(uid,session_id,raw_path,raw_hash,integrity,provider_ref,original_preview_path,adjusted_preview_path,orientation,classification,position,captured_at,source,created_at,thumbnail_path) SELECT ?1,?2,?3,?4,?5,?6,?7,o.adjusted_preview_path,?8,?9,?10,?11,?12,?13,o.thumbnail_path FROM photos o WHERE o.id=?14", params![uid,target_session,photo.raw_path,photo.raw_hash,photo.integrity.as_str(),photo.provider_ref,photo.original_preview_path,photo.orientation,photo.classification.as_str(),position,photo.captured_at,photo.source.as_str(),photo.created_at,photo.id]).map_err(db)?;
        let id = self.tx.last_insert_rowid();
        self.tx.execute("INSERT INTO compositions SELECT ?1,kind,shape,orientation,quarter_turns,flip,straighten,x,y,w,h,frame_w,frame_h,frame_source,geometry,origin,revision,state,review_reason,updated_at,perspective FROM compositions WHERE photo_id=?2", params![id,photo.id]).map_err(db)?;
        // NE4 (PC-1, projection L10): the copy's develop row: the original's source, following,
        // generations 0 (NE6 copies the photo layer, look and by-hand mark, MC-ND9 §2).
        super::develop::insert_photo_develop(
            &self.tx,
            id,
            Some(photo.id),
            None,
            self.new_session_source,
            photo.created_at,
        )?;
        // NE12 (projection L14): a copy of a native photo develops its own preview.
        if super::develop::is_native(&self.tx, id)? {
            super::develop::queue_native_develop(&self.tx, id, photo.created_at)?;
        }
        // SC6 (L19): the copy's clean-up row from the original's inputs, not its pins.
        super::studio::copy_cleanup_row(&self.tx, photo.id, id, photo.created_at)?;
        Ok(id)
    }
    fn delete_photo_row(&mut self, id: i64) -> Result<()> {
        self.tx
            .execute("DELETE FROM compositions WHERE photo_id=?1", [id])
            .map_err(db)?;
        self.tx
            .execute("DELETE FROM photo_places WHERE photo_id=?1", [id])
            .map_err(db)?;
        self.tx
            .execute("DELETE FROM photo_denials WHERE photo_id=?1", [id])
            .map_err(db)?;
        self.tx
            .execute("DELETE FROM photos WHERE id=?1", [id])
            .map_err(db)?;
        Ok(())
    }
    fn publish_confirmed_since(&self, session_id: i64, seq: i64) -> Result<bool> {
        self.tx.query_row("SELECT EXISTS(SELECT 1 FROM publish_items WHERE session_id=?1 AND confirmed_change_seq IS NOT NULL AND confirmed_change_seq>=?2)", params![session_id, seq], |r| r.get(0)).map_err(db)
    }
    fn touch_session(&mut self, session_id: i64, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=?2",
                params![at, session_id],
            )
            .map_err(db)?;
        record_change(&self.tx, session_id, "app", None, at)?;
        Ok(())
    }
    fn touch_session_on_arrival(&mut self, session_id: i64, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=?2",
                params![at, session_id],
            )
            .map_err(db)?;
        record_change(&self.tx, session_id, "arrival", None, at)?;
        Ok(())
    }
    fn set_published_seq(&mut self, session_id: i64, seq: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE sessions SET published_seq=?1 WHERE id=?2",
                params![seq, session_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn items(&self) -> Result<Vec<Item>> {
        let mut stmt = self.tx.prepare("SELECT id,sku,folder_key,barcode,item_type,title,origin,created_at,updated_at FROM items ORDER BY id").map_err(db)?;
        let rows = stmt.query_map([], item_row).map_err(db)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db)
    }
    fn items_by_sku_range(&self, from: &str, to: &str) -> Result<Vec<Item>> {
        let mut stmt = self.tx.prepare("SELECT id,sku,folder_key,barcode,item_type,title,origin,created_at,updated_at FROM items WHERE sku>=?1 AND sku<?2 ORDER BY id").map_err(db)?;
        let rows = stmt.query_map([from, to], item_row).map_err(db)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db)
    }
    fn items_colliding(
        &self,
        sku: &str,
        key: &str,
        lower_from: &str,
        lower_to: &str,
    ) -> Result<Vec<Item>> {
        let mut stmt = self.tx.prepare("SELECT id,sku,folder_key,barcode,item_type,title,origin,created_at,updated_at FROM items WHERE sku=?1 OR folder_key_ci=?2 OR (lower(sku)>=?3 AND lower(sku)<?4) ORDER BY id").map_err(db)?;
        let rows = stmt
            .query_map(
                params![sku, key.to_ascii_lowercase(), lower_from, lower_to],
                item_row,
            )
            .map_err(db)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db)
    }
    fn item(&self, id: i64) -> Result<Item> {
        item(&self.tx, id)
    }
    fn insert_item(&mut self, item: NewItem<'_>) -> Result<i64> {
        self.tx.execute("INSERT INTO items(sku,folder_key,folder_key_ci,barcode,item_type,title,origin,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?8)", params![item.sku,item.folder_key,item.folder_key.to_ascii_lowercase(),item.barcode,item.item_type,item.title,item.origin,item.at]).map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn update_item_identity(
        &mut self,
        id: i64,
        sku: &str,
        folder_key: &str,
        barcode: Option<&str>,
        at: i64,
    ) -> Result<()> {
        self.tx.execute("UPDATE items SET sku=?1,folder_key=?2,folder_key_ci=?3,barcode=?4,updated_at=?5 WHERE id=?6", params![sku,folder_key,folder_key.to_ascii_lowercase(),barcode,at,id]).map_err(db)?;
        Ok(())
    }
    fn update_item_title(&mut self, id: i64, title: &str, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE items SET title=?1,updated_at=?2 WHERE id=?3",
                params![title, at, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn update_item_type(&mut self, id: i64, item_type: &str, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE items SET item_type=?1,updated_at=?2 WHERE id=?3",
                params![item_type, at, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn item_has_photos(&self, item_id: i64) -> Result<bool> {
        self.tx.query_row("SELECT EXISTS(SELECT 1 FROM photos JOIN sessions ON sessions.id=photos.session_id WHERE sessions.item_id=?1)", [item_id], |r| r.get(0)).map_err(db)
    }
    fn insert_session(&mut self, item_id: i64, at: i64) -> Result<i64> {
        // NE12 (MC-ND14 §1, projection L4): stamped from `development.source` in this write.
        self.tx
            .execute(
                "INSERT INTO sessions(item_id,last_activity_at,created_at,development_source) VALUES (?1,?2,?2,?3)",
                params![item_id, at, self.new_session_source.as_str()],
            )
            .map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn insert_item_link(
        &mut self,
        item_id: i64,
        integration: &str,
        external_id: &str,
        external_url: Option<&str>,
    ) -> Result<()> {
        self.tx.execute("INSERT INTO item_links(item_id,integration,external_id,external_url,create_pending) VALUES (?1,?2,?3,?4,0) ON CONFLICT(item_id,integration) DO UPDATE SET external_id=excluded.external_id,external_url=excluded.external_url,create_pending=0", params![item_id,integration,external_id,external_url]).map_err(db)?;
        Ok(())
    }
    fn replace_attribute_definition_links(
        &mut self,
        integration: &str,
        links: &[(String, DefinitionLink)],
    ) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM attribute_definition_links WHERE integration=?1",
                [integration],
            )
            .map_err(db)?;
        for (key, link) in links {
            self.tx.execute("INSERT INTO attribute_definition_links(integration,key,platform_type,platform_meta) VALUES (?1,?2,?3,?4)",params![integration,key,link.platform_type,to_json(&link.platform_meta)?]).map_err(db)?;
        }
        Ok(())
    }
    fn insert_publish_run(&mut self, integration: &str, at: i64, summary: &str) -> Result<i64> {
        self.tx.execute("INSERT INTO publish_runs(integration,created_at,confirmed_at,confirmed_summary) VALUES (?1,?2,?2,?3)",params![integration,at,summary]).map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn insert_publish_item(&mut self, item: &PublishItem) -> Result<i64> {
        self.tx.execute("INSERT INTO publish_items(run_id,session_id,create_item,title,frozen_main,frozen_condition,frozen_attributes,announced_removals,confirmed_change_seq,step,uploaded,total,frozen_item_type,frozen_attribute_origin,pending_conflicts,resolved_attributes,released_at,details_only,frozen_illustrations,frozen_worker) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,0,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
            params![item.run_id,item.session_id,item.create_item,item.title,to_json(&item.frozen_main)?,to_json(&item.frozen_condition)?,to_json(&item.frozen_attributes)?,to_json(&item.announced_removals)?,item.confirmed_change_seq,step_name(item.step),item.total,item.frozen_item_type,to_json(&item.frozen_attribute_origin)?,to_json(&item.pending_conflicts)?,to_json(&item.resolved_attributes)?,item.released_at,item.details_only,to_json(&item.frozen_illustrations)?,item.frozen_worker]).map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn illustrations_approve_for_publish(
        &mut self,
        sent: &[psm_core::domain::publish::FrozenIllustration],
        at: i64,
    ) -> Result<psm_core::domain::publish::PublishApprovals> {
        use psm_core::domain::publish::PublishApprovals;
        let mut result = PublishApprovals::default();
        for drawing in sent {
            let row: Option<(String, bool, Option<String>)> = self
                .tx
                .query_row(
                    "SELECT state,approved,webp_sha FROM illustrations WHERE id=?1",
                    [drawing.illustration_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .map_err(db)?;
            let Some((state, approved, sha)) = row else {
                continue;
            };
            if !matches!(state.as_str(), "to_check" | "needs_check")
                || sha.as_deref() != Some(drawing.webp_sha.as_str())
            {
                continue;
            }
            if !approved {
                self.tx.execute(
                    "UPDATE illustrations SET approved=1,approved_by='publish',changed_at=?2 WHERE id=?1",
                    params![drawing.illustration_id, at],
                ).map_err(db)?;
                result.approved_now.push(drawing.illustration_id);
                if state == "needs_check" {
                    result.flagged_now += 1;
                }
            }
            result.kept.push(drawing.clone());
        }
        Ok(result)
    }
    fn attribute_definitions(&self, integration: &str) -> Result<Vec<Definition>> {
        let mut stmt = self.tx.prepare("SELECT integration,key,label,core_type,choices,validations,grp,description,writable FROM attribute_definitions WHERE integration=?1 ORDER BY rowid").map_err(db)?;
        let rows = stmt
            .query_map([integration], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, bool>(8)?,
                ))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        rows.into_iter()
            .map(
                |(
                    integration,
                    key,
                    label,
                    core_type,
                    choices,
                    validations,
                    grp,
                    description,
                    writable,
                )| {
                    Ok(Definition {
                        integration,
                        core_type: CoreType::parse(&core_type).ok_or_else(|| {
                            Error::InvalidData(format!("core type {core_type} of {key}"))
                        })?,
                        group: AttributeGroup::parse(&grp)
                            .ok_or_else(|| Error::InvalidData(format!("group {grp} of {key}")))?,
                        key,
                        label,
                        choices: choices
                            .map(|c| from_json(&c))
                            .transpose()?
                            .unwrap_or_default(),
                        validations: validations
                            .map(|v| from_json(&v))
                            .transpose()?
                            .unwrap_or_else(|| serde_json::json!({})),
                        description,
                        writable,
                    })
                },
            )
            .collect()
    }
    fn replace_attribute_definitions(
        &mut self,
        integration: &str,
        definitions: &[Definition],
    ) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM attribute_definitions WHERE integration=?1",
                [integration],
            )
            .map_err(db)?;
        for d in definitions {
            self.tx.execute("INSERT INTO attribute_definitions(integration,key,label,core_type,choices,validations,grp,description,writable) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)", params![integration,d.key,d.label,d.core_type.as_str(),to_json(&d.choices)?,to_json(&d.validations)?,d.group.as_str(),d.description,d.writable]).map_err(db)?;
        }
        Ok(())
    }
    fn attribute_values(&self, item_id: i64) -> Result<Vec<AttributeValue>> {
        let mut stmt = self.tx.prepare("SELECT item_id,key,value,valid,provenance,ai_confidence,ai_status,ai_reason,ai_sources,updated_at,ai_prior,ai_evidence FROM attribute_values WHERE item_id=?1 ORDER BY key").map_err(db)?;
        let rows = stmt
            .query_map([item_id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, bool>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, i64>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, Option<String>>(11)?,
                ))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        rows.into_iter()
            .map(
                |(
                    item_id,
                    key,
                    value,
                    valid,
                    provenance,
                    confidence,
                    status,
                    reason,
                    sources,
                    updated_at,
                    prior,
                    evidence,
                )| {
                    let bad = |what: &str| Error::InvalidData(format!("{what} of value {key}"));
                    Ok(AttributeValue {
                        item_id,
                        provenance: Provenance::parse(&provenance)
                            .ok_or_else(|| bad("provenance"))?,
                        ai_confidence: confidence
                            .map(|c| AiConfidence::parse(&c).ok_or_else(|| bad("confidence")))
                            .transpose()?,
                        ai_status: status
                            .map(|s| AiStatus::parse(&s).ok_or_else(|| bad("ai status")))
                            .transpose()?,
                        ai_reason: reason,
                        ai_sources: sources.map(|s| from_json(&s)).transpose()?,
                        ai_prior: prior.map(|s| from_json::<AiPrior>(&s)).transpose()?,
                        ai_evidence: evidence.as_deref().and_then(AiEvidence::from_json_text),
                        key,
                        value,
                        valid,
                        updated_at,
                    })
                },
            )
            .collect()
    }
    fn held_publish_item_for_item(&self, item_id: i64) -> Result<Option<PublishItem>> {
        let sessions: Vec<i64> = self
            .tx
            .prepare("SELECT id FROM sessions WHERE item_id=?1 ORDER BY id")
            .map_err(db)?
            .query_map([item_id], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        let mut held = None;
        for session_id in sessions {
            if let Some(latest) = latest_publish(&self.tx, session_id)?
                && latest.step == PublishStep::Held
                && held.is_none_or(|id| latest.item_id > id)
            {
                held = Some(latest.item_id);
            }
        }
        held.map(|id| publish_item(&self.tx, id)).transpose()
    }
    fn publish_item_in_tx(&self, id: i64) -> Result<PublishItem> {
        publish_item(&self.tx, id)
    }
    fn set_publish_resolved(
        &mut self,
        id: i64,
        resolved: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<()> {
        self.tx
            .execute(
                "UPDATE publish_items SET resolved_attributes=?1 WHERE id=?2",
                params![to_json(resolved)?, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn release_publish_item(&mut self, id: i64, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE publish_items SET step='prepare',released_at=?1 WHERE id=?2 AND step='held'",
                params![at, id],
            )
            .map_err(db)?;
        let queued: bool = self.tx.query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE kind='publish_step' AND target=?1 AND status='queued')", [id.to_string()], |r| r.get(0)).map_err(db)?;
        if !queued {
            self.tx.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('publish_step',?1,'{}','queued',0,?2,?2,?2)", params![id.to_string(), at]).map_err(db)?;
        }
        Ok(())
    }
    fn cancel_held_publish_item(&mut self, id: i64) -> Result<bool> {
        let n = self
            .tx
            .execute(
                "UPDATE publish_items SET step='cancelled' WHERE id=?1 AND step='held'",
                [id],
            )
            .map_err(db)?;
        Ok(n == 1)
    }
    fn feedback_by_key(&self, item_id: i64, key: &str) -> Result<Vec<Feedback>> {
        feedback_rows(
            &self.tx,
            "WHERE item_id=?1 AND key=?2",
            params![item_id, key],
        )
    }
    fn feedback_by_step(&self, step_token: &str) -> Result<Vec<Feedback>> {
        feedback_rows(&self.tx, "WHERE step_token=?1", params![step_token])
    }
    fn update_feedback_final_value(&mut self, id: i64, final_value: Option<&str>) -> Result<()> {
        self.tx
            .execute(
                "UPDATE research_feedback SET final_value=?1 WHERE id=?2",
                params![final_value, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn insert_feedback(&mut self, feedback: &Feedback) -> Result<i64> {
        self.tx.execute("INSERT INTO research_feedback(item_id,key,suggested_value,confidence,final_value,action,at,step_token) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)", params![feedback.item_id,feedback.key,feedback.suggested_value,feedback.confidence.as_str(),feedback.final_value,feedback.action.as_str(),feedback.at,feedback.step_token]).map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn delete_feedback_by_step(&mut self, step_token: &str) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM research_feedback WHERE step_token=?1",
                [step_token],
            )
            .map_err(db)?;
        Ok(())
    }
    fn reinsert_feedback(&mut self, feedback: &Feedback) -> Result<()> {
        self.tx.execute("INSERT INTO research_feedback(id,item_id,key,suggested_value,confidence,final_value,action,at,step_token) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)", params![feedback.id,feedback.item_id,feedback.key,feedback.suggested_value,feedback.confidence.as_str(),feedback.final_value,feedback.action.as_str(),feedback.at,feedback.step_token]).map_err(db)?;
        Ok(())
    }
    fn delete_attribute_value(&mut self, item_id: i64, key: &str) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
                params![item_id, key],
            )
            .map_err(db)?;
        Ok(())
    }
    fn composition(&self, photo_id: i64) -> Result<Composition> {
        composition(&self.tx, photo_id)
    }
    fn plate_coverage(
        &self,
        photo_id: i64,
        set_id: Option<i64>,
    ) -> Result<psm_core::domain::composition::Allowance> {
        use psm_core::{
            domain::studio::{PlateRegistration, RegistrationExtents, RegistrationOutcome},
            mechanisms::studio_cleanup::registration_coverage,
        };
        let plate_id: Option<i64> = self.tx.query_row(
            "SELECT id FROM plates WHERE set_id=COALESCE(?1,(SELECT id FROM studio_sets WHERE active=1 LIMIT 1)) AND kind='wide' AND superseded_by IS NULL ORDER BY captured_at DESC,id DESC LIMIT 1",
            [set_id], |r| r.get(0)).optional().map_err(db)?;
        let Some(plate_id) = plate_id else {
            return Ok(Default::default());
        };
        /// `h`, `rms` and the four analysis extents of one registration row.
        type RegistrationRow = (
            Option<String>,
            Option<f64>,
            Option<u32>,
            Option<u32>,
            Option<u32>,
            Option<u32>,
        );
        let row: Option<RegistrationRow> = self.tx.query_row(
            "SELECT h,rms,plate_w,plate_h,photo_w,photo_h FROM plate_registrations WHERE photo_id=?1 AND plate_id=?2 AND outcome='registered'",
            params![photo_id,plate_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))
        ).optional().map_err(db)?;
        let Some((Some(h), rms, Some(plate_w), Some(plate_h), Some(photo_w), Some(photo_h))) = row
        else {
            return Ok(Default::default());
        };
        let h = serde_json::from_str(&h).map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(registration_coverage(&PlateRegistration {
            photo_id,
            plate_id,
            key: String::new(),
            outcome: RegistrationOutcome::Registered {
                h,
                rms: rms.unwrap_or_default(),
            },
            inliers: 0,
            matches: 0,
            at: 0,
            extents: Some(RegistrationExtents {
                plate_w,
                plate_h,
                photo_w,
                photo_h,
            }),
        }))
    }
    fn mark_frame_review(&mut self, photo_id: i64) -> Result<Option<(i64, i64)>> {
        let session_id: i64 = self
            .tx
            .query_row(
                "SELECT session_id FROM photos WHERE id=?1",
                [photo_id],
                |r| r.get(0),
            )
            .map_err(db)?;
        let changed = self.tx.execute("UPDATE compositions SET state='needs_review',review_reason='frame' WHERE photo_id=?1 AND (state!='needs_review' OR review_reason IS NOT 'frame')",[photo_id]).map_err(db)?;
        Ok((changed > 0).then_some((photo_id, session_id)))
    }
    fn plate_registration_write(
        &mut self,
        row: &psm_core::domain::studio::PlateRegistration,
    ) -> Result<()> {
        super::studio::put_registration_in(&self.tx, row)
    }
    fn save_composition(
        &mut self,
        photo_id: i64,
        values: &CompositionValues,
        origin: Origin,
        now_ms: i64,
    ) -> Result<(Composition, bool)> {
        save_composition_in(&self.tx, photo_id, values, origin, now_ms)
    }
    fn put_attribute_value(&mut self, v: &AttributeValue) -> Result<()> {
        let sources = v.ai_sources.as_ref().map(to_json).transpose()?;
        let prior = v.ai_prior.as_ref().map(to_json).transpose()?;
        let evidence = v.ai_evidence.as_ref().map(AiEvidence::to_json_text);
        self.tx.execute("INSERT INTO attribute_values(item_id,key,value,valid,provenance,ai_confidence,ai_status,ai_reason,ai_sources,updated_at,ai_prior,ai_evidence) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(item_id,key) DO UPDATE SET value=excluded.value,valid=excluded.valid,provenance=excluded.provenance,ai_confidence=excluded.ai_confidence,ai_status=excluded.ai_status,ai_reason=excluded.ai_reason,ai_sources=excluded.ai_sources,updated_at=excluded.updated_at,ai_prior=excluded.ai_prior,ai_evidence=excluded.ai_evidence", params![v.item_id,v.key,v.value,v.valid,v.provenance.as_str(),v.ai_confidence.map(AiConfidence::as_str),v.ai_status.map(AiStatus::as_str),v.ai_reason,sources,v.updated_at,prior,evidence]).map_err(db)?;
        Ok(())
    }
    fn set_item_activity(&mut self, item_id: i64, at: i64) -> Result<()> {
        self.tx
            .execute(
                "UPDATE sessions SET last_activity_at=?1 WHERE item_id=?2",
                params![at, item_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn attribute_preset(&self, item_type: &str, group: AttributeGroup) -> Result<Option<Preset>> {
        let layout: Option<String> = self
            .tx
            .query_row(
                "SELECT layout FROM attribute_presets WHERE item_type=?1 AND grp=?2",
                params![item_type, group.as_str()],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        layout
            .map(|layout| {
                Ok(Preset {
                    item_type: item_type.to_owned(),
                    group,
                    layout: from_json(&layout)?,
                })
            })
            .transpose()
    }
    fn put_attribute_preset(&mut self, preset: &Preset) -> Result<()> {
        self.tx.execute("INSERT INTO attribute_presets(item_type,grp,layout) VALUES (?1,?2,?3) ON CONFLICT(item_type,grp) DO UPDATE SET layout=excluded.layout", params![preset.item_type,preset.group.as_str(),to_json(&preset.layout)?]).map_err(db)?;
        Ok(())
    }
    fn saved_attribute_values(&self, item_type: &str, key: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .tx
            .prepare("SELECT value FROM attribute_saved_values WHERE item_type=?1 AND key=?2 ORDER BY saved_at DESC, rowid DESC")
            .map_err(db)?;
        let rows = stmt
            .query_map(params![item_type, key], |r| r.get(0))
            .map_err(db)?;
        rows.collect::<rusqlite::Result<Vec<String>>>().map_err(db)
    }
    fn measured_units(&self, item_type: &str, key: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .tx
            .prepare("SELECT v.value FROM attribute_values v JOIN items i ON i.id=v.item_id WHERE i.item_type=?1 AND v.key=?2 AND v.valid=1 AND (v.ai_status IS NULL OR v.ai_status<>'cleared') ORDER BY v.item_id")
            .map_err(db)?;
        let rows = stmt
            .query_map(params![item_type, key], |r| r.get::<_, String>(0))
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<String>>>()
            .map_err(db)?;
        Ok(rows
            .iter()
            .filter_map(|text| serde_json::from_str::<serde_json::Value>(text).ok())
            .filter_map(|value| value.get("unit")?.as_str().map(str::to_owned))
            .collect())
    }
    fn put_saved_attribute_value(
        &mut self,
        item_type: &str,
        key: &str,
        value: &str,
        at: i64,
    ) -> Result<()> {
        self.tx.execute("INSERT INTO attribute_saved_values(item_type,key,value,saved_at) VALUES (?1,?2,?3,?4) ON CONFLICT(item_type,key,value) DO UPDATE SET saved_at=excluded.saved_at", params![item_type,key,value,at]).map_err(db)?;
        Ok(())
    }
    fn delete_saved_attribute_value(
        &mut self,
        item_type: &str,
        key: &str,
        value: &str,
    ) -> Result<()> {
        self.tx
            .execute(
                "DELETE FROM attribute_saved_values WHERE item_type=?1 AND key=?2 AND value=?3",
                params![item_type, key, value],
            )
            .map_err(db)?;
        Ok(())
    }
    fn item_title_base(&self, item_id: i64, integration: &str) -> Result<Option<String>> {
        self.tx
            .query_row(
                "SELECT title FROM item_remote_titles WHERE item_id=?1 AND integration=?2",
                params![item_id, integration],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
    }
    fn set_item_title_base(&mut self, item_id: i64, integration: &str, title: &str) -> Result<()> {
        self.tx.execute("INSERT INTO item_remote_titles(item_id,integration,title) VALUES (?1,?2,?3) ON CONFLICT(item_id,integration) DO UPDATE SET title=excluded.title", params![item_id,integration,title]).map_err(db)?;
        Ok(())
    }
    fn item_folder_key_frozen(&self, item_id: i64) -> Result<bool> {
        item_folder_key_frozen(&self.tx, item_id)
    }
    fn insert_delivery(&mut self, d: &NewDelivery) -> Result<i64> {
        self.tx
            .execute(
                "INSERT INTO camera_deliveries(exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,'pending',?13)",
                params![
                    d.exposure_id,
                    d.camera_filename,
                    d.file_key,
                    d.sha256,
                    d.size as i64,
                    d.via.label(),
                    d.completed_at,
                    d.association.as_str(),
                    d.outcome.as_str(),
                    d.session_id,
                    d.written_path,
                    d.final_path,
                    d.created_at
                ],
            )
            .map_err(db)?;
        Ok(self.tx.last_insert_rowid())
    }
    fn update_pending_delivery(&mut self, id: i64, u: &PendingUpdate) -> Result<()> {
        self.tx
            .execute(
                "UPDATE camera_deliveries SET sha256=?2,size=?3,completed_at=?4,final_path=?5,outcome=?6,association=?7,exposure_id=?8,session_id=?9 WHERE id=?1 AND state='pending'",
                params![
                    id,
                    u.sha256,
                    u.size as i64,
                    u.completed_at,
                    u.final_path,
                    u.outcome.as_str(),
                    u.association.as_str(),
                    u.exposure_id,
                    u.session_id
                ],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_exposure_status(&mut self, id: i64, status: ExposureStatus) -> Result<()> {
        self.tx
            .execute(
                "UPDATE camera_exposures SET status=?2 WHERE id=?1",
                params![id, status.as_str()],
            )
            .map_err(db)?;
        Ok(())
    }
    fn photo_develop(
        &self,
        photo_id: i64,
    ) -> Result<Option<psm_core::domain::develop::PhotoDevelop>> {
        super::develop::photo_develop_read(&self.tx, photo_id)
    }
    /// NE16 (MC-ND13 §7–§8): the composition as `target` says (rect, frame, fingerprint,
    /// perspective, origin, state), revision + 1, and its session's change counted as a framing
    /// change is (10D MC-29: dirty when published).
    fn save_perspective_composition(
        &mut self,
        target: &Composition,
        at: i64,
    ) -> Result<Composition> {
        let frame = target.frame().ok_or(Error::FrameUnknown)?;
        let rect = target.rect.ok_or(Error::FrameUnknown)?;
        let fingerprint = target.fingerprint.as_ref().ok_or(Error::FrameUnknown)?;
        let geometry = fingerprint_geometry_json(fingerprint)?;
        let perspective = target.perspective.as_ref().map(|p| p.canonical());
        self.tx.execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,frame_w=?5,frame_h=?6,frame_source=?7,geometry=?8,perspective=?9,origin=?10,revision=revision+1,state=?11,review_reason=?12,updated_at=?13 WHERE photo_id=?14", params![rect.x, rect.y, rect.w, rect.h, frame.w, frame.h, fingerprint.source.as_str(), geometry, perspective, target.origin.as_str(), target.state.as_str(), target.review_reason.map(|r| r.as_str()), at, target.photo_id]).map_err(db)?;
        self.tx.execute("UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=(SELECT session_id FROM photos WHERE id=?2 AND classification!='deleted')", params![at, target.photo_id]).map_err(db)?;
        self.tx.execute("INSERT INTO session_changes(session_id,seq,kind,raw_path,at) SELECT s.id,s.change_seq,'app',NULL,?1 FROM sessions s WHERE s.id=(SELECT session_id FROM photos WHERE id=?2 AND classification!='deleted')", params![at, target.photo_id]).map_err(db)?;
        composition(&self.tx, target.photo_id)
    }
    fn set_photo_look(&mut self, photo_id: i64, look_id: Option<i64>) -> Result<()> {
        super::develop::set_look(&self.tx, photo_id, look_id)
    }
    fn pin_photo_develop(
        &mut self,
        photo_id: i64,
        pins: &psm_core::domain::develop::Pins,
    ) -> Result<()> {
        super::develop::pin(&self.tx, photo_id, pins)
    }
    fn restore_photo_develop(
        &mut self,
        photo_id: i64,
        state: &psm_core::domain::develop::DevelopState,
    ) -> Result<()> {
        super::develop::restore(&self.tx, photo_id, state)
    }
    fn photo_cleanup(
        &self,
        photo_id: i64,
    ) -> Result<Option<psm_core::domain::studio::PhotoCleanup>> {
        super::studio::photo_cleanup_of(&self.tx, photo_id)
    }
    fn put_cleanup_inputs(
        &mut self,
        photo_id: i64,
        inputs: &psm_core::domain::studio::CleanupInputs,
        at: i64,
    ) -> Result<()> {
        super::studio::put_cleanup_inputs(&self.tx, photo_id, inputs, at)
    }
    fn queue_studio_cleanup(&mut self, photo_id: i64, cause: &str, at: i64) -> Result<bool> {
        super::studio::queue_cleanup_job(&self.tx, photo_id, cause, at)
    }
    fn pin_photo_cleanup(&mut self, photo_id: i64, at: i64) -> Result<()> {
        super::studio::pin_cleanup(&self.tx, photo_id, at)
    }
    fn cleanup_decision_keys(&self) -> Result<Vec<(String, String)>> {
        super::studio::decision_keys(&self.tx)
    }
    fn bump_photo_develop(
        &mut self,
        photo_id: i64,
        bumps: psm_core::mechanisms::develop::Bumps,
        queue_native: bool,
        at: i64,
    ) -> Result<()> {
        super::develop::bump(&self.tx, photo_id, bumps, queue_native, at)
    }
    fn set_photo_develop_raw_info(
        &mut self,
        photo_id: i64,
        info: &psm_core::domain::develop::RawInfo,
    ) -> Result<()> {
        super::develop::set_raw_info(&self.tx, photo_id, info)
    }
    fn develop_look(
        &self,
        look_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<psm_core::domain::develop::Look>> {
        super::develop::look_read(&self.tx, look_id, rev)
    }
    fn develop_baseline(
        &self,
        camera_key: &str,
        rev: Option<i64>,
    ) -> Result<Option<psm_core::domain::develop::CameraBaseline>> {
        super::develop::baseline_read(&self.tx, camera_key, rev)
    }
    fn develop_session_layer(
        &self,
        session_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<psm_core::domain::develop::SessionDevelop>> {
        super::develop::session_layer_read(&self.tx, session_id, rev)
    }
    fn set_photo_develop_source(
        &mut self,
        photo_id: i64,
        source: DevelopSource,
        at: i64,
    ) -> Result<()> {
        super::develop::set_source(&self.tx, photo_id, source, at)?;
        // SC6 (projection L19): a photo that becomes native later gets its clean-up row (the
        // active set) and a job; one that already has a row keeps it.
        if source == DevelopSource::Native {
            super::studio::cleanup_row_for_native(&self.tx, photo_id, at)?;
            super::studio::queue_cleanup_job(&self.tx, photo_id, "became_native", at)?;
        }
        Ok(())
    }
    fn set_session_development_source(
        &mut self,
        session_id: i64,
        source: DevelopSource,
    ) -> Result<()> {
        self.tx
            .execute(
                "UPDATE sessions SET development_source=?2 WHERE id=?1",
                params![session_id, source.as_str()],
            )
            .map_err(db)?;
        Ok(())
    }
    fn session_development_source(&self, session_id: i64) -> Result<DevelopSource> {
        super::develop::session_source_in(&self.tx, session_id)
    }
    fn enqueue_render_preview(&mut self, raw: &str, at: i64) -> Result<()> {
        let waiting: bool = self
            .tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM jobs WHERE target=?1 AND kind='render_preview' AND status IN ('queued','running'))",
                [raw],
                |r| r.get(0),
            )
            .map_err(db)?;
        if !waiting {
            self.tx.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('render_preview',?1,'{}','queued',0,?2,?2,?2)", params![raw, at]).map_err(db)?;
        }
        Ok(())
    }
}

const DELIVERY_COLUMNS: &str = "id,exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at";

fn bad_enum(column: usize, text: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column,
        rusqlite::types::Type::Text,
        format!("unknown value {text}").into(),
    )
}

fn delivery_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DeliveryRow> {
    let via: String = r.get(6)?;
    let association: String = r.get(8)?;
    let outcome: String = r.get(9)?;
    let state: String = r.get(13)?;
    Ok(DeliveryRow {
        id: r.get(0)?,
        exposure_id: r.get(1)?,
        camera_filename: r.get(2)?,
        file_key: r.get(3)?,
        sha256: r.get(4)?,
        size: r.get::<_, i64>(5)? as u64,
        via: Link::parse(&via).ok_or_else(|| bad_enum(6, &via))?,
        completed_at: r.get(7)?,
        association: Association::parse(&association).ok_or_else(|| bad_enum(8, &association))?,
        outcome: DeliveryOutcome::parse(&outcome).ok_or_else(|| bad_enum(9, &outcome))?,
        session_id: r.get(10)?,
        written_path: r.get(11)?,
        final_path: r.get(12)?,
        state: DeliveryState::parse(&state).ok_or_else(|| bad_enum(13, &state))?,
        created_at: r.get(14)?,
    })
}

fn phone_pairing_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PhonePairing> {
    Ok(PhonePairing {
        id: r.get(0)?,
        name: r.get(1)?,
        created_at: r.get(2)?,
        last_seen_at: r.get(3)?,
        revoked_at: r.get(4)?,
    })
}

/// One `camera_exposures` row, `expecting`, with its binding (CS5; `shot_bound = 0` without one).
/// SC1 (book `10M` MC-SR7 §2, §4; projection L6), inside the arrival's transaction: the set a
/// captured RAW at `path` is the wide plate of, if it is one. A path with a delivery row is a plate
/// iff its newest delivery's outcome is `plate` (the set of the arm its exposure or delivery
/// consumed). A path with none (the Capture One tether) is the plate while an arm is armed at
/// `now`; that arm is consumed here.
fn plate_set_of_arrival(conn: &Connection, path: &str, now: i64) -> Result<Option<i64>> {
    use psm_core::{
        domain::studio::ArmEnd,
        mechanisms::studio_cleanup::{ArmState, arm_state},
    };
    let outcome: Option<String> = conn
        .query_row(
            "SELECT outcome FROM camera_deliveries WHERE final_path=?1 ORDER BY id DESC LIMIT 1",
            [path],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    if let Some(outcome) = outcome {
        if outcome != DeliveryOutcome::Plate.as_str() {
            return Ok(None);
        }
        let consumed: Option<i64> = conn
            .query_row(
                "SELECT set_id FROM plate_arms WHERE id=(SELECT MAX(id) FROM plate_arms WHERE ended_by='exposure')",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        return Ok(Some(match consumed {
            Some(set_id) => set_id,
            None => super::studio::active_set_or_create(conn, now)?.id,
        }));
    }
    let active: Option<i64> = conn
        .query_row(
            "SELECT value FROM settings WHERE key='active_session_id'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(db)?
        .and_then(|v| v.parse().ok());
    match super::studio::open_arm(conn)? {
        Some(arm) if arm_state(&arm, now, active) == ArmState::Armed => {
            super::studio::end_arm(conn, arm.id, ArmEnd::Exposure, now)?;
            Ok(Some(arm.set_id))
        }
        _ => Ok(None),
    }
}

fn insert_exposure_row(conn: &Connection, e: &NewExposure) -> Result<i64> {
    conn.execute(
        "INSERT INTO camera_exposures(capture_id,exposed_at,initiated,session_id,status,expected_files,created_at,shot_bound,shot_container_id) VALUES (?1,?2,?3,?4,'expecting',NULL,?5,?6,?7)",
        params![
            e.capture_id,
            e.exposed_at,
            e.initiated.as_str(),
            e.session_id,
            e.created_at,
            i64::from(e.shot.is_some()),
            e.shot.and_then(|b| b.container_id)
        ],
    )
    .map_err(db)?;
    Ok(conn.last_insert_rowid())
}

fn exposure_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Exposure> {
    let initiated: String = r.get(3)?;
    let status: String = r.get(5)?;
    Ok(Exposure {
        id: r.get(0)?,
        capture_id: r.get(1)?,
        exposed_at: r.get(2)?,
        initiated: ExposureInitiator::parse(&initiated).ok_or_else(|| bad_enum(3, &initiated))?,
        session_id: r.get(4)?,
        status: ExposureStatus::parse(&status).ok_or_else(|| bad_enum(5, &status))?,
        expected_files: r.get::<_, Option<i64>>(6)?.map(|n| n.max(0) as u32),
        created_at: r.get(7)?,
        shot: (r.get::<_, i64>(8)? != 0).then_some(ShotBinding {
            container_id: r.get(9)?,
        }),
        kind: r
            .get::<_, Option<String>>(10)?
            .map(|text| ExposureKind::parse(&text).ok_or_else(|| bad_enum(10, &text)))
            .transpose()?,
    })
}

fn deliveries_where(
    conn: &Connection,
    condition: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<DeliveryRow>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {DELIVERY_COLUMNS} FROM camera_deliveries WHERE {condition} ORDER BY id"
        ))
        .map_err(db)?;
    stmt.query_map(args, delivery_row)
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)
}

fn item_folder_key_frozen(conn: &Connection, item_id: i64) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM photos JOIN sessions ON sessions.id=photos.session_id WHERE sessions.item_id=?1) OR EXISTS(SELECT 1 FROM camera_deliveries d JOIN sessions s ON s.id=d.session_id WHERE s.item_id=?1 AND d.outcome IN ('photo','renamed_photo','plate') AND d.state IN ('pending','done'))",
        [item_id],
        |r| r.get(0),
    )
    .map_err(db)
}

fn to_json<T: serde::Serialize + ?Sized>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| Error::InvalidData(e.to_string()))
}

fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|e| Error::InvalidData(e.to_string()))
}

fn remote_covers_for(
    conn: &rusqlite::Connection,
    session_id: Option<i64>,
) -> Result<Vec<psm_core::mechanisms::remote::RemoteCover>> {
    let predicate = if session_id.is_some() {
        "s.id=?2"
    } else {
        "?2 IS NULL"
    };
    let mut stmt = conn
            .prepare(&format!(
                "SELECT s.id, i.id, i.sku, \
                        r.cleared_at IS NOT NULL, \
                        EXISTS(SELECT 1 FROM item_links l WHERE l.item_id=i.id AND l.integration=?1), \
                        i.origin='linked', \
                        (SELECT COUNT(*) FROM photos p WHERE p.session_id=s.id), \
                        r.remote_checked_at IS NOT NULL, \
                        (SELECT COUNT(*) FROM archived_images a WHERE a.item_id=i.id), \
                        c.position, c.media_id, c.url, c.bytes, \
                        (SELECT COUNT(*) FROM archived_images g WHERE g.item_id=i.id AND g.role='gallery'), \
                        (SELECT COUNT(*) FROM archived_images k WHERE k.item_id=i.id AND k.role='condition') \
                 FROM sessions s JOIN items i ON i.id=s.item_id \
                 LEFT JOIN item_retention r ON r.item_id=i.id \
                 LEFT JOIN archived_images c ON c.item_id=i.id AND c.role='gallery' \
                   AND c.position=(SELECT MIN(position) FROM archived_images m \
                                   WHERE m.item_id=i.id AND m.role='gallery') \
                 WHERE {predicate} ORDER BY s.id",
            ))
            .map_err(db)?;
    stmt.query_map(
        rusqlite::params![psm_core::services::retention::INTEGRATION, session_id],
        |r| {
            let cover = match r.get::<_, Option<i64>>(9)? {
                Some(position) => Some(ArchivedImage {
                    role: psm_core::services::retention::ROLE_GALLERY.into(),
                    position,
                    media_id: r.get(10)?,
                    url: r.get(11)?,
                    bytes: r.get(12)?,
                }),
                None => None,
            };
            Ok(psm_core::mechanisms::remote::RemoteCover {
                session_id: r.get(0)?,
                item_id: r.get(1)?,
                sku: r.get(2)?,
                input: RemoteInput {
                    cleared: r.get::<_, Option<bool>>(3)?.unwrap_or(false),
                    linked: r.get(4)?,
                    adopted: r.get(5)?,
                    photo_rows: r.get::<_, i64>(6)? as usize,
                    checked: r.get::<_, Option<bool>>(7)?.unwrap_or(false),
                    pictures: r.get::<_, i64>(8)? as usize,
                },
                cover,
                gallery: r.get::<_, i64>(13)? as usize,
                condition: r.get::<_, i64>(14)? as usize,
            })
        },
    )
    .map_err(db)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(db)
}

fn session_list_record(
    conn: &Connection,
    id: i64,
    sku: String,
    item_type: String,
    title: String,
    barcode: Option<String>,
) -> Result<SessionListRecord> {
    let session = session(conn, id)?;
    let non_deleted_missing_preview_count = conn.query_row(&format!("SELECT COUNT(*) FROM photos WHERE session_id=?1 AND classification<>'deleted' AND integrity<>'raw_missing' AND ({ADJUSTED_PREVIEW}) IS NULL"), [id], |r| r.get(0)).map_err(db)?;
    let (cover_adjusted_preview_path, cover_original_preview_path) = conn.query_row(&format!("SELECT {ADJUSTED_PREVIEW},original_preview_path FROM photos WHERE session_id=?1 AND classification='main' AND position=1"), [id], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(db)?.unwrap_or((None, None));
    let publish = latest_publish(conn, id)?;
    let unresolved_conflicts = if let Some(latest) = &publish {
        if latest.step == PublishStep::Held {
            publish_item(conn, latest.item_id)?.unresolved_conflicts() as i64
        } else {
            0
        }
    } else {
        0
    };
    let (latest_step, failed_step, uploaded, total) = match &publish {
        Some(latest) => (
            Some(latest.step),
            latest.failed_step,
            latest.uploaded,
            latest.total,
        ),
        None => (None, None, 0, 0),
    };
    let waiting_for_editor: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE kind='render_export' AND target=?1 AND status='running' AND error='waiting_for_editor')", [format!("session:{id}")], |r| r.get(0)).map_err(db)?;
    Ok(SessionListRecord {
        session,
        sku,
        item_type,
        title,
        barcode,
        non_deleted_missing_preview_count,
        cover_adjusted_preview_path,
        cover_original_preview_path,
        latest_step,
        failed_step,
        uploaded,
        total,
        unresolved_conflicts,
        publish,
        waiting_for_editor,
    })
}

fn photo_link_from(
    conn: &Connection,
    photo_id: i64,
    item_id: i64,
    role: &str,
    slot: OutputSlot,
) -> Result<Option<PhotoLink>> {
    conn.query_row(
        &format!("SELECT {PHOTO_LINK_COLUMNS} FROM photo_links WHERE photo_id=?1 AND integration='shopify' AND item_id=?2 AND role=?3 AND slot=?4"),
        params![photo_id, item_id, role, slot_name(slot)], photo_link_row,
    ).optional().map_err(db)?.map(map_photo_link).transpose()
}

fn remote_input_from(conn: &Connection, session_id: i64) -> Result<RemoteInput> {
    let input = conn
        .query_row(
            "SELECT r.cleared_at IS NOT NULL, \
                EXISTS(SELECT 1 FROM item_links l WHERE l.item_id=i.id AND l.integration=?2), \
                i.origin='linked', \
                (SELECT COUNT(*) FROM photos p WHERE p.session_id=s.id), \
                r.remote_checked_at IS NOT NULL, \
                (SELECT COUNT(*) FROM archived_images a WHERE a.item_id=i.id) \
         FROM sessions s JOIN items i ON i.id=s.item_id \
         LEFT JOIN item_retention r ON r.item_id=i.id WHERE s.id=?1",
            params![session_id, psm_core::services::retention::INTEGRATION],
            |r| {
                Ok(RemoteInput {
                    cleared: r.get::<_, Option<bool>>(0)?.unwrap_or(false),
                    linked: r.get(1)?,
                    adopted: r.get(2)?,
                    photo_rows: r.get::<_, i64>(3)? as usize,
                    checked: r.get::<_, Option<bool>>(4)?.unwrap_or(false),
                    pictures: r.get::<_, i64>(5)? as usize,
                })
            },
        )
        .optional()
        .map_err(db)?;
    Ok(input.unwrap_or_default())
}

impl Store for SqliteStore {
    fn guide_drafts(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<psm_core::domain::dimension_guide::LineDraft>> {
        let conn = self.locked()?;
        super::guide::drafts(&conn, view_id, set_id)
    }
    fn guide_draft_get(
        &self,
        id: i64,
    ) -> Result<Option<psm_core::domain::dimension_guide::LineDraft>> {
        let conn = self.locked()?;
        super::guide::draft_get(&conn, id)
    }
    fn guide_draft_put(
        &self,
        draft: &psm_core::domain::dimension_guide::LineDraft,
    ) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        let conn = self.locked()?;
        super::guide::draft_put(&conn, draft)
    }
    fn guide_draft_remove(&self, id: i64) -> Result<()> {
        let conn = self.locked()?;
        super::guide::draft_remove(&conn, id)
    }
    fn guide_draft_commit(
        &self,
        draft: &psm_core::domain::dimension_guide::LineDraft,
        spec: &psm_core::domain::dimension_guide::GuideLineSpec,
    ) -> Result<i64> {
        let mut conn = self.locked()?;
        super::guide::draft_commit(&mut conn, draft, spec)
    }
    fn view_example_get(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<psm_core::domain::dimension_guide::ViewExample>> {
        let conn = self.locked()?;
        super::guide::view_example_get(&conn, view_id, container_id)
    }
    fn view_example_set(
        &self,
        example: &psm_core::domain::dimension_guide::ViewExample,
    ) -> Result<()> {
        let conn = self.locked()?;
        super::guide::view_example_set(&conn, example)
    }
    fn dimension_guide_get(
        &self,
        item_type: &str,
    ) -> Result<psm_core::domain::dimension_guide::DimensionGuide> {
        let conn = self.locked()?;
        super::guide::read(&conn, item_type)
    }
    fn dimension_guide_replace(
        &self,
        guide: &psm_core::domain::dimension_guide::DimensionGuide,
    ) -> Result<psm_core::domain::dimension_guide::DimensionGuide> {
        let mut conn = self.locked()?;
        super::guide::replace(&mut conn, guide)
    }
    fn eligible_dimension_fields(
        &self,
    ) -> Result<Vec<psm_core::domain::dimension_guide::EligibleDimensionField>> {
        let conn = self.locked()?;
        super::guide::fields(&conn)
    }
    fn guide_length_keys(&self) -> Result<std::collections::BTreeSet<String>> {
        let conn = self.locked()?;
        super::guide::length_keys(&conn)
    }
    fn guide_dimension_field(&self, id: i64, attribute_key: &str) -> Result<()> {
        let mut conn = self.locked()?;
        super::guide::dimension_field(&mut conn, None, id, attribute_key)
    }
    fn guide_set_dimension_field(&self, set_id: i64, id: i64, attribute_key: &str) -> Result<()> {
        let mut conn = self.locked()?;
        super::guide::dimension_field(&mut conn, Some(set_id), id, attribute_key)
    }
    fn dimension_guide_owner(
        &self,
        entity: psm_core::domain::dimension_guide::GuideEntity,
        id: i64,
    ) -> Result<Option<String>> {
        let conn = self.locked()?;
        super::guide::owner(&conn, entity, id)
    }
    fn dimension_guide_set_of_view(&self, view_id: i64) -> Result<Option<i64>> {
        let conn = self.locked()?;
        super::guide::set_of_view(&conn, view_id)
    }
    fn dimension_guide_set_get(
        &self,
        set_id: i64,
        item_type: &str,
    ) -> Result<psm_core::domain::dimension_guide::GuideSetDiff> {
        let conn = self.locked()?;
        super::guide::set_read(&conn, set_id, item_type)
    }
    fn dimension_guide_set_replace(
        &self,
        diff: &psm_core::domain::dimension_guide::GuideSetDiff,
        item_type: &str,
    ) -> Result<psm_core::domain::dimension_guide::GuideSetDiff> {
        let mut conn = self.locked()?;
        super::guide::set_replace(&mut conn, diff, item_type)
    }
    fn photo_place_row(&self, photo_id: i64) -> Result<Option<PlaceRow>> {
        let conn = self.locked()?;
        photo_place_read(&conn, photo_id)
    }
    fn template_list(&self) -> Result<Vec<TemplateSummary>> {
        template_tx(self, |tx| {
            let mut stmt = tx.prepare("SELECT t.id, t.item_type, COUNT(c.id) FROM shooting_templates t LEFT JOIN template_containers c ON c.template_id=t.id GROUP BY t.id ORDER BY t.item_type").map_err(db)?;
            stmt.query_map([], |r| {
                Ok(TemplateSummary {
                    id: r.get(0)?,
                    item_type: r.get(1)?,
                    container_count: r.get(2)?,
                })
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
        })
    }
    fn template_get(&self, key: &str) -> Result<Option<Template>> {
        template_tx(self, |tx| {
            let id: Option<i64> = tx
                .query_row(
                    "SELECT id FROM shooting_templates WHERE type_key=?1",
                    [key],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)?;
            id.map(|id| template_read(tx, id)).transpose()
        })
    }
    fn template_get_by_id(&self, id: i64) -> Result<Template> {
        template_tx(self, |tx| template_read(tx, id))
    }
    fn template_create(&self, item_type: &str, key: &str, at: i64) -> Result<Template> {
        template_tx(self, |tx| {
            if tx
                .query_row(
                    "SELECT id FROM shooting_templates WHERE type_key=?1",
                    [key],
                    |r| r.get::<_, i64>(0),
                )
                .optional()
                .map_err(db)?
                .is_some()
            {
                return Err(Error::TemplateExists);
            }
            tx.execute("INSERT INTO shooting_templates(item_type,type_key,created_at,updated_at) VALUES (?1,?2,?3,?3)", params![item_type, key, at]).map_err(db)?;
            template_read(tx, tx.last_insert_rowid())
        })
    }
    fn template_delete(&self, id: i64) -> Result<()> {
        template_tx(self, |tx| {
            template_read(tx, id)?;
            // CR8 ET4: the template's rules go with it (their example files go with the folder).
            for rule in template_rules_read(tx, id)? {
                template_rule_rows_delete(tx, rule.id)?;
            }
            // CR11 CP3: the comparisons naming the template, on either side.
            tx.execute(
                "DELETE FROM template_comparisons WHERE template_id=?1 OR other_template_id=?1",
                [id],
            )
            .map_err(db)?;
            tx.execute("DELETE FROM template_containers WHERE template_id=?1", [id])
                .map_err(db)?;
            tx.execute("DELETE FROM shooting_templates WHERE id=?1", [id])
                .map_err(db)?;
            Ok(())
        })
    }
    fn template_container_add(
        &self,
        id: i64,
        example_file: Option<&str>,
        at: i64,
    ) -> Result<Template> {
        template_tx(self, |tx| {
            let t = template_read(tx, id)?;
            let next = t.containers.len() as i64 + 1;
            tx.execute("INSERT INTO template_containers(template_id,final_no,shoot_no,example_file) VALUES (?1,?2,?2,?3)", params![id, next, example_file]).map_err(db)?;
            template_touch(tx, id, at)?;
            template_read(tx, id)
        })
    }
    fn template_container_example_set(
        &self,
        id: i64,
        example_file: &str,
        at: i64,
    ) -> Result<(Template, Option<String>)> {
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            let old: Option<String> = tx
                .query_row(
                    "SELECT example_file FROM template_containers WHERE id=?1",
                    [id],
                    |r| r.get(0),
                )
                .map_err(db)?;
            tx.execute(
                "UPDATE template_containers SET example_file=?2 WHERE id=?1",
                params![id, example_file],
            )
            .map_err(db)?;
            template_touch(tx, owner, at)?;
            Ok((template_read(tx, owner)?, old))
        })
    }
    fn template_container_remove(&self, id: i64, at: i64) -> Result<(Template, Vec<String>)> {
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            let old = template_read(tx, owner)?;
            let mut removed: Vec<String> = old
                .containers
                .iter()
                .find(|c| c.id == id)
                .and_then(|c| c.example_file.clone())
                .into_iter()
                .collect();
            tx.execute("DELETE FROM template_containers WHERE id=?1", [id])
                .map_err(db)?;
            removed.extend(template_rules_forget_container(tx, &old, id)?);
            let mut final_order: Vec<_> = old.containers.iter().filter(|c| c.id != id).collect();
            final_order.sort_by_key(|c| c.final_no);
            for (n, c) in final_order.iter().enumerate() {
                tx.execute(
                    "UPDATE template_containers SET final_no=?2 WHERE id=?1",
                    params![c.id, n as i64 + 1],
                )
                .map_err(db)?;
            }
            final_order.sort_by_key(|c| c.shoot_no);
            for (n, c) in final_order.iter().enumerate() {
                tx.execute(
                    "UPDATE template_containers SET shoot_no=?2 WHERE id=?1",
                    params![c.id, n as i64 + 1],
                )
                .map_err(db)?;
            }
            template_touch(tx, owner, at)?;
            Ok((template_read(tx, owner)?, removed))
        })
    }
    fn template_order_set(
        &self,
        id: i64,
        ids: &[i64],
        shooting: bool,
        at: i64,
    ) -> Result<Template> {
        template_tx(self, |tx| {
            let current = template_read(tx, id)?;
            let expected: std::collections::HashSet<i64> =
                current.containers.iter().map(|c| c.id).collect();
            let actual: std::collections::HashSet<i64> = ids.iter().copied().collect();
            if ids.len() != expected.len() || actual != expected {
                return Err(Error::InvalidValue(
                    "container order must include every container once".into(),
                ));
            }
            let column = if shooting { "shoot_no" } else { "final_no" };
            let query = format!("UPDATE template_containers SET {column}=?2 WHERE id=?1");
            for (n, container_id) in ids.iter().enumerate() {
                tx.execute(&query, params![container_id, n as i64 + 1])
                    .map_err(db)?;
            }
            template_touch(tx, id, at)?;
            template_read(tx, id)
        })
    }
    fn template_container_label_set(
        &self,
        id: i64,
        name: Option<&str>,
        description: Option<&str>,
        at: i64,
    ) -> Result<Template> {
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            tx.execute(
                "UPDATE template_containers SET name=?2, description=?3 WHERE id=?1",
                params![id, name, description],
            )
            .map_err(db)?;
            template_touch(tx, owner, at)?;
            template_read(tx, owner)
        })
    }
    fn template_container_look_set(&self, id: i64, look: Option<i64>, at: i64) -> Result<Template> {
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            tx.execute(
                "UPDATE template_containers SET look_id=?2 WHERE id=?1",
                params![id, look],
            )
            .map_err(db)?;
            template_touch(tx, owner, at)?;
            template_read(tx, owner)
        })
    }
    fn template_container_cleanup_set(
        &self,
        id: i64,
        cleanup: Option<&psm_core::domain::studio::CleanupPreset>,
        at: i64,
    ) -> Result<Template> {
        let cleanup = cleanup_text(cleanup)?;
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            tx.execute(
                "UPDATE template_containers SET cleanup=?2 WHERE id=?1",
                params![id, cleanup],
            )
            .map_err(db)?;
            template_touch(tx, owner, at)?;
            template_read(tx, owner)
        })
    }
    fn template_container_presets_set(
        &self,
        id: i64,
        presets: &Presets,
        at: i64,
    ) -> Result<Template> {
        template_tx(self, |tx| {
            let owner = template_owner(tx, id)?;
            tx.execute(
                "UPDATE template_containers SET split=?2, shape=?3, zoom=?4, frame_x=?5, frame_y=?6 WHERE id=?1",
                params![
                    id,
                    i64::from(presets.split),
                    presets.shape.map(|s| s.as_str()),
                    presets.zoom,
                    presets.frame_position.x,
                    presets.frame_position.y
                ],
            )
            .map_err(db)?;
            template_touch(tx, owner, at)?;
            template_read(tx, owner)
        })
    }
    fn preview_states(&self) -> Result<Vec<RawPreviewState>> {
        let conn = self.locked()?;
        preview_states_where(&conn, PreviewScope::All)
    }
    fn preview_states_live(&self) -> Result<Vec<RawPreviewState>> {
        let conn = self.locked()?;
        preview_states_where(&conn, PreviewScope::Live)
    }
    fn preview_states_in_session(&self, session_id: i64) -> Result<Vec<RawPreviewState>> {
        let conn = self.locked()?;
        preview_states_where(&conn, PreviewScope::Session(session_id))
    }
    fn preview_state(&self, raw: &str) -> Result<Option<RawPreviewState>> {
        let conn = self.locked()?;
        raw_preview_state(&conn, raw)
    }
    fn ensure_initial_generation(&self, raw: &str) -> Result<Option<i64>> {
        let conn = self.locked()?;
        let changed = conn.execute("UPDATE raw_state SET adjusted_gen=MAX(adjusted_gen,1) WHERE raw_path=?1 AND EXISTS(SELECT 1 FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native'))", [raw]).map_err(db)?;
        if changed == 0 {
            return Ok(None);
        }
        conn.query_row(
            "SELECT adjusted_gen FROM raw_state WHERE raw_path=?1",
            [raw],
            |r| r.get(0),
        )
        .map(Some)
        .map_err(db)
    }
    fn adjusted_event(&self, raw: &str, retouch: bool) -> Result<Option<Vec<i64>>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        // NE12 (projection L1, L16): a RAW none of whose photos is Capture One-sourced takes no
        // Capture One edit; only Capture One-sourced photos' sessions are dirtied.
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native'))",
                [raw],
                |r| r.get(0),
            )
            .map_err(db)?;
        if !exists {
            return Ok(None);
        }
        tx.execute("INSERT INTO raw_state(raw_path,adjusted_gen,retouch_gen) VALUES (?1,1,?2) ON CONFLICT(raw_path) DO UPDATE SET adjusted_gen=adjusted_gen+1,retouch_gen=retouch_gen+excluded.retouch_gen", params![raw, i64::from(retouch)]).map_err(db)?;
        let sessions = if retouch {
            let mut stmt = tx.prepare("SELECT DISTINCT p.session_id FROM photos p WHERE p.raw_path=?1 AND p.classification IN ('main','condition') AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.session_id").map_err(db)?;
            let ids: Vec<i64> = stmt
                .query_map([raw], |r| r.get(0))
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)?;
            for id in &ids {
                tx.execute(
                    "UPDATE sessions SET change_seq=change_seq+1 WHERE id=?1",
                    [id],
                )
                .map_err(db)?;
                // A10: an adjustment made in Capture One.
                let now: i64 = tx
                    .query_row(
                        "SELECT CAST(strftime('%s','now') AS INTEGER)*1000",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(db)?;
                record_change(&tx, *id, "editor", Some(raw), now)?;
            }
            ids
        } else {
            Vec::new()
        };
        tx.commit().map_err(db)?;
        Ok(Some(sessions))
    }
    fn complete_preview(
        &self,
        raw: &str,
        generation: i64,
        path: &str,
        thumbnail: Option<&str>,
        observed: Option<Fingerprint>,
    ) -> Result<PreviewCommit> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        // NE12 (projection L1): Capture One's preview is written to, and its prior file read from,
        // the RAW's Capture One-sourced photos only; a native photo's preview is its own.
        let prior: Option<String> = tx
            .query_row(
                "SELECT p.adjusted_preview_path FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.id LIMIT 1",
                [raw],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?
            .flatten();
        let prior_thumbnail: Option<String> = tx
            .query_row(
                "SELECT p.thumbnail_path FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.id LIMIT 1",
                [raw],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?
            .flatten();
        let mut stmt = tx
            .prepare("SELECT p.id,p.session_id FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.id")
            .map_err(db)?;
        let ids: Vec<(i64, i64)> = stmt
            .query_map([raw], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?;
        drop(stmt);
        tx.execute(
            "UPDATE photos SET adjusted_preview_path=?1,thumbnail_path=?2 WHERE raw_path=?3 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=photos.id AND d.source='native')",
            params![path, thumbnail, raw],
        )
        .map_err(db)?;
        tx.execute(
            "UPDATE raw_state SET rendered_gen=MAX(rendered_gen,?1) WHERE raw_path=?2",
            params![generation, raw],
        )
        .map_err(db)?;
        let needs_review = observed
            .as_ref()
            .map(|f| adopt_frame_tx(&tx, raw, f))
            .transpose()?
            .map(|commit| commit.needs_review)
            .unwrap_or_default();
        tx.commit().map_err(db)?;
        Ok(PreviewCommit {
            previous_path: prior,
            previous_thumbnail: prior_thumbnail,
            needs_review,
            photos: ids,
        })
    }
    fn composition(&self, photo_id: i64) -> Result<Composition> {
        let conn = self.locked()?;
        let mut row = composition(&conn, photo_id)?;
        drop(conn);
        row.allowance = psm_core::services::composition::allowance_for(self, photo_id)?;
        Ok(row)
    }
    fn compositions_in_session(&self, session_id: i64) -> Result<Vec<Composition>> {
        let conn = self.locked()?;
        let mut stmt = conn.prepare(&format!("SELECT {COMPOSITION_SELECT} JOIN photos p ON p.id=c.photo_id WHERE p.session_id=?1 ORDER BY CASE p.classification WHEN 'main' THEN 0 WHEN 'condition' THEN 1 WHEN 'unreviewed' THEN 2 ELSE 3 END,p.position,p.captured_at,p.id")).map_err(db)?;
        let mut rows: Vec<Composition> = stmt
            .query_map([session_id], composition_row)
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?;
        drop(stmt);
        drop(conn);
        for row in &mut rows {
            row.allowance = psm_core::services::composition::allowance_for(self, row.photo_id)?;
        }
        Ok(rows)
    }
    fn save_composition(
        &self,
        photo_id: i64,
        values: &CompositionValues,
        origin: Origin,
        now_ms: i64,
    ) -> Result<(Composition, bool)> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let saved = save_composition_in(&tx, photo_id, values, origin, now_ms)?;
        tx.commit().map_err(db)?;
        Ok(saved)
    }
    fn backfill_compositions(&self, default_shape: &str, now_ms: i64) -> Result<usize> {
        let conn = self.locked()?;
        conn.execute("INSERT INTO compositions(photo_id,kind,shape,updated_at) SELECT p.id,'normal',?1,?2 FROM photos p WHERE NOT EXISTS(SELECT 1 FROM compositions c WHERE c.photo_id=p.id)", params![default_shape,now_ms]).map_err(db)
    }
    fn repair_compositions(&self) -> Result<usize> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let stored: Vec<Composition> = {
            let mut stmt = tx
                .prepare(&format!(
                    "SELECT {COMPOSITION_SELECT} WHERE c.state='ok' AND c.frame_w IS NOT NULL AND c.frame_h IS NOT NULL AND c.x IS NOT NULL"
                ))
                .map_err(db)?;
            stmt.query_map([], composition_row)
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)?
        };
        // SC11 (MC-SR13 §4, R-N11): the photo's allowance is read in this transaction.
        let mut store_tx = SqliteTx {
            tx,
            default_shape: self.default_shape.clone(),
            new_session_source: self.new_session_source(),
            after_commit: Vec::new(),
        };
        let mut repaired = 0;
        for c in stored {
            let (Some(values), Some(frame)) = (c.values(), c.frame()) else {
                continue;
            };
            if psm_core::mechanisms::composition::validate(&values, frame, Default::default())
                .is_ok()
            {
                continue;
            }
            // A framing past the edge within the photo's allowance is valid as stored; one that
            // exceeds it needs review with its rect untouched, never a silent clamp.
            let allowance =
                psm_core::services::composition::allowance_in(&mut store_tx, c.photo_id)?;
            if psm_core::mechanisms::composition::validate(&values, frame, allowance).is_ok() {
                continue;
            }
            if psm_core::services::composition::reaches_past_frame(values.rect) {
                store_tx.mark_frame_review(c.photo_id)?;
                continue;
            }
            let rect = psm_core::mechanisms::composition::refit_rect(&values, frame);
            store_tx
                .tx
                .execute(
                    "UPDATE compositions SET x=?1,y=?2,w=?3,h=?4 WHERE photo_id=?5",
                    params![rect.x, rect.y, rect.w, rect.h, c.photo_id],
                )
                .map_err(db)?;
            repaired += 1;
        }
        // Nothing here queues an after-commit closure (`allowance_in` and `mark_frame_review`
        // only read and write rows).
        let SqliteTx { tx, .. } = store_tx;
        tx.commit().map_err(db)?;
        Ok(repaired)
    }
    fn mark_previews_stale_once(&self, flag_key: &str, _now_ms: i64) -> Result<usize> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let already: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?1)",
                [flag_key],
                |r| r.get(0),
            )
            .map_err(db)?;
        if already {
            return Ok(0);
        }
        let count = tx.execute("UPDATE raw_state SET adjusted_gen=adjusted_gen+1 WHERE EXISTS(SELECT 1 FROM photos WHERE photos.raw_path=raw_state.raw_path AND photos.adjusted_preview_path IS NOT NULL)", []).map_err(db)?;
        tx.execute(
            "INSERT INTO settings(key,value) VALUES (?1,'done')",
            [flag_key],
        )
        .map_err(db)?;
        tx.commit().map_err(db)?;
        Ok(count)
    }
    fn adopt_frame(&self, raw: &str, observed: Fingerprint) -> Result<FrameCommit> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let commit = adopt_frame_tx(&tx, raw, &observed)?;
        tx.commit().map_err(db)?;
        Ok(commit)
    }
    fn is_native_photo(&self, photo_id: i64) -> Result<bool> {
        let conn = self.locked()?;
        super::develop::is_native(&conn, photo_id)
    }
    fn adopt_native_frame(&self, photo_id: i64, observed: Fingerprint) -> Result<FrameCommit> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let session_id: i64 = tx
            .query_row(
                "SELECT session_id FROM photos WHERE id=?1",
                [photo_id],
                |r| r.get(0),
            )
            .map_err(db)?;
        let geometry = fingerprint_geometry_json(&observed)?;
        let current = composition(&tx, photo_id)?;
        let mut commit = FrameCommit::default();
        adopt_frame_one(
            &tx,
            photo_id,
            session_id,
            &current,
            &observed,
            &geometry,
            &mut commit.needs_review,
        )?;
        let after = composition(&tx, photo_id)?;
        if commit.needs_review.is_empty()
            && (after.frame() != current.frame() || after.rect != current.rect)
        {
            commit.changed.push((photo_id, session_id));
        }
        tx.commit().map_err(db)?;
        Ok(commit)
    }
    fn adjusted_gen(&self, raw: &str) -> Result<i64> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT adjusted_gen FROM raw_state WHERE raw_path=?1",
            [raw],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)
        .map(|g| g.unwrap_or(0))
    }
    fn enqueue_render_output(&self, raw: &str, payload: &str, now_ms: i64) -> Result<i64> {
        let conn = self.locked()?;
        conn.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('render_output',?1,?2,'queued',0,?3,?3,?3)", params![raw,payload,now_ms]).map_err(db)?;
        Ok(conn.last_insert_rowid())
    }
    fn set_missing_preview_paths(&self, raw: &str, path: &str) -> Result<Vec<(i64, i64)>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let mut stmt = tx.prepare("SELECT p.id,p.session_id FROM photos p WHERE p.raw_path=?1 AND p.adjusted_preview_path IS NULL AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native') ORDER BY p.id").map_err(db)?;
        let rows = stmt
            .query_map([raw], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        drop(stmt);
        tx.execute("UPDATE photos SET adjusted_preview_path=?1 WHERE raw_path=?2 AND adjusted_preview_path IS NULL AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=photos.id AND d.source='native')", params![path, raw]).map_err(db)?;
        tx.commit().map_err(db)?;
        Ok(rows)
    }
    fn new_render_job(&self, raw: &str, now_ms: i64) -> Result<i64> {
        // DB3: a retry takes the file's newest finished row back; a queued (a worker's order) or
        // running (held, or an attempt in flight) row is never taken.
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let finished: Option<i64> = tx
            .query_row(
                "SELECT id FROM jobs WHERE target=?1 AND kind='render_preview' AND status IN ('done','failed') ORDER BY id DESC LIMIT 1",
                [raw],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        let id = match finished {
            Some(id) => {
                tx.execute(
                    "UPDATE jobs SET status='running',error=NULL,updated_at=?1 WHERE id=?2",
                    params![now_ms, id],
                )
                .map_err(db)?;
                id
            }
            None => {
                tx.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('render_preview',?1,'{}','running',0,?2,?2,?2)", params![raw,now_ms]).map_err(db)?;
                tx.last_insert_rowid()
            }
        };
        tx.commit().map_err(db)?;
        Ok(id)
    }
    fn new_export_run(&self, session_id: i64, snapshot: &str, now_ms: i64) -> Result<i64> {
        let conn = self.locked()?;
        conn.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('render_export',?1,?2,'running',0,?3,?3,?3)", params![format!("session:{session_id}"),snapshot,now_ms]).map_err(db)?;
        Ok(conn.last_insert_rowid())
    }
    fn new_master_render_job(
        &self,
        raw: &str,
        run_id: i64,
        photo_id: i64,
        adjusted_gen: i64,
        now_ms: i64,
    ) -> Result<i64> {
        let conn = self.locked()?;
        let payload = serde_json::json!({"run_id": run_id, "photo_id": photo_id, "adjusted_gen": adjusted_gen})
            .to_string();
        conn.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('render_master',?1,?2,'running',0,?3,?3,?3)", params![raw,payload,now_ms]).map_err(db)?;
        Ok(conn.last_insert_rowid())
    }
    fn finish_render_job(&self, id: i64, error: Option<&str>, now_ms: i64) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE jobs SET status=?1,error=?2,updated_at=?3 WHERE id=?4",
                params![
                    if error.is_some() { "failed" } else { "done" },
                    error,
                    now_ms,
                    id
                ],
            )
            .map_err(db)?;
        Ok(())
    }
    fn active_session_id(&self) -> Result<Option<i64>> {
        self.locked()?
            .query_row(
                "SELECT value FROM settings WHERE key='active_session_id'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(db)?
            .map(|v| {
                v.parse::<i64>()
                    .map_err(|e| Error::InvalidData(e.to_string()))
            })
            .transpose()
    }
    fn phone_pairing_insert(&self, name: &str, token_sha256: &str, created_at: i64) -> Result<i64> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO phone_pairings(name,token_sha256,created_at) VALUES (?1,?2,?3)",
            params![name, token_sha256, created_at],
        )
        .map_err(db)?;
        Ok(conn.last_insert_rowid())
    }
    fn phone_pairings_ever(&self) -> Result<i64> {
        self.locked()?
            .query_row("SELECT COUNT(*) FROM phone_pairings", [], |r| r.get(0))
            .map_err(db)
    }
    fn phone_pairing_seen(&self, token_sha256: &str, at: i64) -> Result<Option<PhonePairing>> {
        let conn = self.locked()?;
        // SY5: written only when unset or older than a minute (the phone server's
        // `wire::SEEN_WRITE_MS`), so a picture request does not write the database.
        conn.execute(
            "UPDATE phone_pairings SET last_seen_at=?2 WHERE token_sha256=?1 AND revoked_at IS NULL \
             AND (last_seen_at IS NULL OR last_seen_at < ?2 - 60000)",
            params![token_sha256, at],
        )
        .map_err(db)?;
        conn.query_row(
            "SELECT id,name,created_at,last_seen_at,revoked_at FROM phone_pairings WHERE token_sha256=?1 AND revoked_at IS NULL",
            [token_sha256],
            phone_pairing_row,
        )
        .optional()
        .map_err(db)
    }
    fn phone_pairing_revoke(&self, id: i64, at: i64) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE phone_pairings SET revoked_at=?2 WHERE id=?1 AND revoked_at IS NULL",
                params![id, at],
            )
            .map_err(db)?;
        Ok(())
    }
    fn phone_pairing_rename(&self, id: i64, name: &str) -> Result<()> {
        let changed = self
            .locked()?
            .execute(
                "UPDATE phone_pairings SET name=?2 WHERE id=?1 AND revoked_at IS NULL",
                params![id, name],
            )
            .map_err(db)?;
        if changed == 0 {
            return Err(Error::NotFound(format!("phone pairing {id}")));
        }
        Ok(())
    }
    fn phone_pairings(&self) -> Result<Vec<PhonePairing>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT id,name,created_at,last_seen_at,revoked_at FROM phone_pairings WHERE revoked_at IS NULL ORDER BY id")
            .map_err(db)?;
        stmt.query_map([], phone_pairing_row)
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
    }
    fn set_active_session_id(&self, id: Option<i64>) -> Result<()> {
        let conn = self.locked()?;
        // SC1 (book `10M` MC-SR7 §1, projection L3): the switch ends an open arm of another
        // session, for every caller (the arm's time is the system's: the store has no clock).
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        super::studio::end_arms_of_other_sessions(&conn, id, at)?;
        if let Some(id) = id {
            conn.execute("INSERT INTO settings(key,value) VALUES ('active_session_id',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [id.to_string()]).map_err(db)?;
        } else {
            conn.execute("DELETE FROM settings WHERE key='active_session_id'", [])
                .map_err(db)?;
        }
        Ok(())
    }
    fn job_due(
        &self,
        now_ms: i64,
        only_kind: Option<&str>,
        excluded_kinds: &[&str],
    ) -> Result<Option<Job>> {
        if only_kind.is_some_and(|kind| excluded_kinds.contains(&kind)) {
            return Ok(None);
        }
        // DB5 (b): a claim that works `JOB_CLAIM_SLOW_MS` or more is a `store.slow` line.
        super::timing::scope_slow("job_claim", super::timing::JOB_CLAIM_SLOW_MS, || {
            self.claim(now_ms, only_kind, excluded_kinds)
        })
    }
    fn job_done(&self, id: i64, now_ms: i64) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE jobs SET status='done',error=NULL,updated_at=?1 WHERE id=?2",
                params![now_ms, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn job_retry(&self, id: i64, code: &str, next_attempt_at: i64, now_ms: i64) -> Result<()> {
        self.locked()?
            .execute("UPDATE jobs SET status='queued',attempts=attempts+1,error=?1,next_attempt_at=?2,updated_at=?3 WHERE id=?4",params![code,next_attempt_at,now_ms,id]).map_err(db)?;
        Ok(())
    }
    fn job_fail(&self, id: i64, code: &str, now_ms: i64) -> Result<()> {
        self.locked()?
            .execute("UPDATE jobs SET status='failed',attempts=attempts+1,error=?1,updated_at=?2 WHERE id=?3", params![code, now_ms, id]).map_err(db)?;
        Ok(())
    }
    fn count_jobs(&self, kind: &str, status: &str, exclude_error: Option<&str>) -> Result<i64> {
        self.locked()?
            .query_row("SELECT COUNT(*) FROM jobs WHERE kind=?1 AND status=?2 AND (?3 IS NULL OR error IS NULL OR error<>?3)", params![kind,status,exclude_error], |r| r.get(0)).map_err(db)
    }
    fn requeue_failed_jobs(
        &self,
        kind: &str,
        exclude_error: Option<&str>,
        now_ms: i64,
    ) -> Result<usize> {
        self.locked()?
            .execute("UPDATE jobs SET status='queued',attempts=0,error=NULL,next_attempt_at=?1,updated_at=?1 WHERE kind=?2 AND status='failed' AND (?3 IS NULL OR error IS NULL OR error<>?3)", params![now_ms,kind,exclude_error]).map_err(db)
    }
    fn requeue_running_jobs(&self) -> Result<()> {
        self.locked()?
            .execute("UPDATE jobs SET status='queued' WHERE status='running'", [])
            .map_err(db)?;
        Ok(())
    }
    fn set_settings_fingerprint(&self, raw_path: &str, fingerprint: &str) -> Result<()> {
        self.locked()?
            .execute("INSERT INTO raw_state(raw_path,settings_fingerprint) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET settings_fingerprint=excluded.settings_fingerprint",params![raw_path,fingerprint]).map_err(db)?;
        Ok(())
    }
    fn mark_own_write(&self, raw_path: &str, now_ms: i64) -> Result<()> {
        self.locked()?
            .execute("INSERT INTO raw_state(raw_path,last_own_write_at) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET last_own_write_at=excluded.last_own_write_at",params![raw_path,now_ms]).map_err(db)?;
        Ok(())
    }
    fn job(&self, id: i64) -> Result<Job> {
        let conn = self.locked()?;
        job(&conn, id)
    }
    fn transaction(&self, op: &mut dyn FnMut(&mut dyn StoreTx) -> Result<()>) -> Result<()> {
        // CR10 RU5: the queued closures run only once the commit succeeded (after the connection
        // is released); a failed operation or commit drops them unrun.
        let after = {
            let mut conn = self.locked()?;
            let tx = conn.transaction().map_err(db)?;
            let mut store_tx = SqliteTx {
                tx,
                default_shape: self.default_shape.clone(),
                new_session_source: self.new_session_source(),
                after_commit: Vec::new(),
            };
            op(&mut store_tx)?;
            let after = std::mem::take(&mut store_tx.after_commit);
            store_tx.tx.commit().map_err(db)?;
            after
        };
        for run in after {
            run();
        }
        Ok(())
    }

    fn item(&self, id: i64) -> Result<Item> {
        let conn = self.locked()?;
        item(&conn, id)
    }

    fn session(&self, id: i64) -> Result<SessionDto> {
        let conn = self.locked()?;
        session(&conn, id)
    }

    fn arrange_session_once(&self, id: i64, at: i64) -> Result<bool> {
        let conn = self.locked()?;
        let changed = conn.execute("UPDATE sessions SET arranged_at=?1 WHERE id=?2 AND item_id IS NOT NULL AND arranged_at IS NULL", params![at, id]).map_err(db)?;
        Ok(changed != 0)
    }

    fn session_list_records(&self) -> Result<Vec<SessionListRecord>> {
        let conn = self.locked()?;
        let mut stmt = conn.prepare("SELECT s.id,i.sku,i.item_type,i.title,i.barcode FROM sessions s JOIN items i ON i.id=s.item_id WHERE s.id<>1 ORDER BY s.id").map_err(db)?;
        let base = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        base.into_iter()
            .map(|(id, sku, item_type, title, barcode)| {
                session_list_record(&conn, id, sku, item_type, title, barcode)
            })
            .collect()
    }

    fn session_list_record(&self, id: i64) -> Result<Option<SessionListRecord>> {
        if id == 1 {
            return Ok(None);
        }
        let conn = self.locked()?;
        let base = conn.query_row("SELECT i.sku,i.item_type,i.title,i.barcode FROM sessions s JOIN items i ON i.id=s.item_id WHERE s.id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).optional().map_err(db)?;
        base.map(|(sku, item_type, title, barcode)| {
            session_list_record(&conn, id, sku, item_type, title, barcode)
        })
        .transpose()
    }

    fn latest_publish(
        &self,
        session_id: i64,
    ) -> Result<Option<psm_core::domain::session::LatestPublish>> {
        let conn = self.locked()?;
        latest_publish(&conn, session_id)
    }

    fn photo_insert_or_get(&self, mut new: NewPhoto) -> Result<Photo> {
        new.raw_path = canon(std::path::Path::new(&new.raw_path))?;
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let old: Option<i64> = tx
            .query_row(
                "SELECT id FROM photos WHERE session_id=?1 AND raw_path=?2",
                params![new.session_id, new.raw_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(id) = old {
            return photo(&tx, id);
        }
        let shared_hash: Option<String> = tx.query_row("SELECT raw_hash FROM photos WHERE raw_path=?1 AND raw_hash IS NOT NULL ORDER BY id LIMIT 1", [&new.raw_path], |r| r.get(0)).optional().map_err(db)?;
        let uid = uuid::Uuid::new_v4().to_string();
        tx.execute("INSERT INTO photos(uid,session_id,raw_path,raw_hash,source,captured_at,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7)", params![uid,new.session_id,new.raw_path,shared_hash.or(new.raw_hash),new.source.as_str(),new.captured_at,new.created_at]).map_err(db)?;
        let id = tx.last_insert_rowid();
        insert_default_composition(&tx, id, &self.default_shape, new.created_at)?;
        // NE4 (PC-1): the photo's develop row, in the transaction that creates the photo.
        super::develop::insert_photo_develop(
            &tx,
            id,
            None,
            self.new_photo_look(),
            self.new_session_source(),
            new.created_at,
        )?;
        tx.execute(
            "UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=?2",
            params![new.created_at, new.session_id],
        )
        .map_err(db)?;
        record_change(
            &tx,
            new.session_id,
            "arrival",
            Some(&new.raw_path),
            new.created_at,
        )?;
        tx.commit().map_err(db)?;
        photo(&conn, id)
    }

    fn arrival_insert(
        &self,
        mut new: NewPhoto,
        path_key: &str,
        classification: Classification,
        shadow_job: bool,
        plate_hash: Option<&str>,
    ) -> Result<ArrivalInserted> {
        new.raw_path = canon(std::path::Path::new(&new.raw_path))?;
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        // SC1 (book `10M` MC-SR7 §4, projection L5): a RAW recorded as a plate never becomes a
        // photo, whatever announces it later (hook, watcher, scan).
        if let Some(plate_id) = super::studio::plate_of_path(&tx, &new.raw_path)? {
            return Ok(ArrivalInserted::Plate {
                plate_id,
                inserted: false,
            });
        }
        let existing: Option<i64> = if new.source == PhotoSource::Capture {
            tx.query_row(
                "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
                [&new.raw_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?
        } else {
            tx.query_row(
                "SELECT id FROM photos WHERE session_id=?1 AND raw_path=?2",
                params![new.session_id, new.raw_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?
        };
        if let Some(id) = existing {
            return Ok(ArrivalInserted::Photo {
                photo: Box::new(photo(&tx, id)?),
                inserted: false,
            });
        }
        if new.source == PhotoSource::Capture
            && let Some(set_id) = plate_set_of_arrival(&tx, &new.raw_path, new.created_at)?
        {
            let hash = match plate_hash {
                Some(hash) => hash.to_owned(),
                None => {
                    psm_core::mechanisms::hash::sha256_file(std::path::Path::new(&new.raw_path))?
                }
            };
            let plate_id = super::studio::insert_wide_plate(
                &tx,
                set_id,
                &new.raw_path,
                &hash,
                new.captured_at.unwrap_or(new.created_at),
                new.created_at,
            )?;
            let mut store_tx = SqliteTx {
                tx,
                default_shape: self.default_shape.clone(),
                new_session_source: self.new_session_source(),
                after_commit: Vec::new(),
            };
            let photos: Vec<i64> = {
                let mut stmt = store_tx.tx.prepare("SELECT photo_id FROM photo_cleanup WHERE set_id=?1 AND pinned=0 ORDER BY photo_id").map_err(db)?;
                stmt.query_map([set_id], |r| r.get(0))
                    .map_err(db)?
                    .collect::<rusqlite::Result<_>>()
                    .map_err(db)?
            };
            for photo_id in photos {
                psm_core::services::composition::check_allowance(&mut store_tx, photo_id)?;
            }
            store_tx.tx.commit().map_err(db)?;
            return Ok(ArrivalInserted::Plate {
                plate_id,
                inserted: true,
            });
        }
        let shared_hash: Option<String> = tx.query_row("SELECT raw_hash FROM photos WHERE raw_path=?1 AND raw_hash IS NOT NULL ORDER BY id LIMIT 1", [&new.raw_path], |r| r.get(0)).optional().map_err(db)?;
        let hash_job_exists: bool = tx
            .query_row(
                // DB2 (f): a hash waiting or under way; a finished one shows in the photo's hash.
                "SELECT EXISTS(SELECT 1 FROM jobs WHERE target=?1 AND kind='hash' AND status IN ('queued','running'))",
                [&new.raw_path],
                |r| r.get(0),
            )
            .map_err(db)?;
        let uid = uuid::Uuid::new_v4().to_string();
        let position: Option<i64> = if classification.is_ordered() {
            Some(
                tx.query_row(
                    "SELECT COUNT(*)+1 FROM photos WHERE session_id=?1 AND classification=?2",
                    params![new.session_id, classification.as_str()],
                    |r| r.get(0),
                )
                .map_err(db)?,
            )
        } else {
            None
        };
        tx.execute("INSERT INTO photos(uid,session_id,raw_path,raw_hash,source,captured_at,created_at,classification,position) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)", params![uid,new.session_id,new.raw_path,shared_hash.clone().or(new.raw_hash),new.source.as_str(),new.captured_at,new.created_at,classification.as_str(),position]).map_err(db)?;
        let id = tx.last_insert_rowid();
        insert_default_composition(&tx, id, &self.default_shape, new.created_at)?;
        tx.execute("INSERT INTO raw_state(raw_path,path_key) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET path_key=excluded.path_key", params![new.raw_path,path_key]).map_err(db)?;
        // NE4 (PC-1, PC-2; projection L4): the develop row (generations 0). NE12 (MC-ND14 §1):
        // its source is its session's, or for Unassigned the setting's now.
        super::develop::insert_photo_develop(
            &tx,
            id,
            None,
            self.new_photo_look(),
            self.new_session_source(),
            new.created_at,
        )?;
        let native = super::develop::is_native(&tx, id)?;
        // NE12 (projection L1): a RAW with no Capture One-sourced photo gets no Capture One
        // preview render.
        let capture_one_rows: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM photos p WHERE p.raw_path=?1 AND NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id AND d.source='native'))",
                [&new.raw_path],
                |r| r.get(0),
            )
            .map_err(db)?;
        for kind in ["original_preview", "hash", "render_preview"] {
            if kind == "hash" && (shared_hash.is_some() || hash_job_exists) {
                continue;
            }
            if kind == "render_preview" && !capture_one_rows {
                continue;
            }
            tx.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES (?1,?2,'{}','queued',0,?3,?3,?3)", params![kind,new.raw_path,new.created_at]).map_err(db)?;
        }
        if native {
            // NE12 (MC-ND14 §3, projection L3): a native photo's develop, at `arrival_develop`,
            // whatever the shadow switch says; no Capture One work.
            super::develop::queue_native_develop(&tx, id, new.created_at)?;
            // SC6 (MC-SR11 §4, projection L3): its clean-up row, stamped with the active set, in
            // the arrival's transaction (the job follows the placement, `ArrivalService`).
            super::studio::cleanup_row_for_native(&tx, id, new.created_at)?;
        } else if shadow_job {
            super::develop::insert_develop_job(
                &tx,
                "analyse_native",
                id,
                psm_core::domain::develop::LanePurpose::Background,
                0,
                new.created_at,
            )?;
            super::develop::insert_develop_job(
                &tx,
                "develop_native",
                id,
                psm_core::domain::develop::LanePurpose::Background,
                0,
                new.created_at,
            )?;
        }
        tx.execute(
            "UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?1 WHERE id=?2",
            params![new.created_at, new.session_id],
        )
        .map_err(db)?;
        record_change(
            &tx,
            new.session_id,
            "arrival",
            Some(&new.raw_path),
            new.created_at,
        )?;
        tx.commit().map_err(db)?;
        Ok(ArrivalInserted::Photo {
            photo: Box::new(photo(&conn, id)?),
            inserted: true,
        })
    }

    fn session_folder_candidates(&self, folder_key: &str) -> Result<Vec<(String, i64)>> {
        let conn = self.locked()?;
        let mut stmt = conn.prepare("SELECT i.folder_key,s.id FROM items i JOIN sessions s ON s.item_id=i.id WHERE i.folder_key=?1 ORDER BY s.id DESC LIMIT 2").map_err(db)?;
        stmt.query_map([folder_key], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)
    }
    fn session_for_item(&self, item_id: i64) -> Result<Option<i64>> {
        self.locked()?
            .query_row(
                "SELECT id FROM sessions WHERE item_id=?1 ORDER BY id DESC LIMIT 1",
                [item_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
    }
    fn photos_in_session(&self, session_id: i64) -> Result<Vec<Photo>> {
        let conn = self.locked()?;
        let mut stmt = conn.prepare(&format!("SELECT {PHOTO_COLUMNS} FROM photos WHERE session_id=?1 ORDER BY CASE classification WHEN 'main' THEN 0 WHEN 'condition' THEN 1 WHEN 'unreviewed' THEN 2 ELSE 3 END,position,captured_at,id")).map_err(db)?;
        stmt.query_map([session_id], photo_row)
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)
    }
    fn record_arrival_event(
        &self,
        source: &str,
        payload: &str,
        at: i64,
        error: Option<&str>,
    ) -> Result<i64> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO capture_events(source,payload,received_at,error) VALUES (?1,?2,?3,?4)",
            params![source, payload, at, error],
        )
        .map_err(db)?;
        Ok(conn.last_insert_rowid())
    }
    fn set_capture_event_error(&self, id: i64, error: &str) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE capture_events SET error=?1 WHERE id=?2",
                params![error, id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_raw_hash(&self, raw_path: &str, hash: &str) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE photos SET raw_hash=?1 WHERE raw_path=?2 AND raw_hash IS NULL",
                params![hash, raw_path],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_original_preview(
        &self,
        raw_path: &str,
        path: Option<&str>,
        orientation: Option<i64>,
    ) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE photos SET original_preview_path=?1,orientation=?2 WHERE raw_path=?3",
                params![path, orientation, raw_path],
            )
            .map_err(db)?;
        Ok(())
    }

    fn photos_for_raw(&self, raw_path: &str) -> Result<Vec<Photo>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {PHOTO_COLUMNS} FROM photos WHERE raw_path=?1 ORDER BY id"
            ))
            .map_err(db)?;
        stmt.query_map([raw_path], photo_row)
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
    }

    fn photo(&self, id: i64) -> Result<Photo> {
        let conn = self.locked()?;
        photo(&conn, id)
    }

    fn set_photo_integrity(&self, id: i64, integrity: Integrity) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE photos SET integrity=?1 WHERE id=?2",
                params![integrity.as_str(), id],
            )
            .map_err(db)?;
        Ok(())
    }

    fn upsert_raw_state(&self, raw_path: &str, path_key: Option<&str>) -> Result<()> {
        let raw_path = canon(std::path::Path::new(raw_path))?;
        self.locked()?
            .execute("INSERT INTO raw_state(raw_path,path_key) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET path_key=excluded.path_key", params![raw_path,path_key]).map_err(db)?;
        Ok(())
    }

    fn style_applied_at(&self, raw_path: &str) -> Result<Option<i64>> {
        let raw_path = canon(std::path::Path::new(raw_path))?;
        self.locked()?
            .query_row(
                "SELECT CASE WHEN style_applied_at=?2 THEN NULL ELSE style_applied_at END FROM raw_state WHERE raw_path=?1",
                params![raw_path, STYLE_ELIGIBLE_PENDING],
                |r| r.get(0),
            )
            .optional()
            .map(|value| value.flatten())
            .map_err(db)
    }

    fn mark_style_eligible(&self, raw_path: &str) -> Result<()> {
        let raw_path = canon(std::path::Path::new(raw_path))?;
        self.locked()?
            .execute("INSERT INTO raw_state(raw_path,style_applied_at) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET style_applied_at=CASE WHEN style_applied_at IS NULL THEN excluded.style_applied_at ELSE style_applied_at END", params![raw_path, STYLE_ELIGIBLE_PENDING]).map_err(db)?;
        Ok(())
    }

    fn style_eligible_before_first_render(&self, raw_path: &str) -> Result<bool> {
        let raw_path = canon(std::path::Path::new(raw_path))?;
        self.locked()?
            .query_row(
                "SELECT style_applied_at IS ?2 AND rendered_gen=0 FROM raw_state WHERE raw_path=?1",
                params![raw_path, STYLE_ELIGIBLE_PENDING],
                |r| r.get(0),
            )
            .optional()
            .map(|eligible| eligible.unwrap_or(false))
            .map_err(db)
    }

    fn mark_style_applied(&self, raw_path: &str, now_ms: i64) -> Result<()> {
        let raw_path = canon(std::path::Path::new(raw_path))?;
        self.locked()?
            .execute("INSERT INTO raw_state(raw_path,style_applied_at) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET style_applied_at=CASE WHEN style_applied_at IS NULL OR style_applied_at=?3 THEN excluded.style_applied_at ELSE style_applied_at END", params![raw_path,now_ms,STYLE_ELIGIBLE_PENDING]).map_err(db)?;
        Ok(())
    }

    fn confirmed_run(&self, run_id: i64) -> Result<Option<i64>> {
        let confirmed: Option<Option<i64>> = self
            .locked()?
            .query_row(
                "SELECT confirmed_at FROM publish_runs WHERE id=?1",
                [run_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        Ok(confirmed.flatten())
    }

    fn item_link(
        &self,
        item_id: i64,
        integration: &str,
    ) -> Result<Option<psm_core::domain::item::ItemLink>> {
        let conn = self.locked()?;
        conn.query_row("SELECT item_id,integration,external_id,external_url,last_synced_at,create_pending,tags_base,item_type_base FROM item_links WHERE item_id=?1 AND integration=?2",params![item_id,integration],|r| Ok(psm_core::domain::item::ItemLink{item_id:r.get(0)?,integration:r.get(1)?,external_id:r.get(2)?,external_url:r.get(3)?,last_synced_at:r.get(4)?,create_pending:r.get(5)?,tags_base:r.get(6)?,item_type_base:r.get(7)?})).optional().map_err(db)
    }
    fn all_item_links(&self, integration: &str) -> Result<Vec<psm_core::domain::item::ItemLink>> {
        let conn = self.locked()?;
        let mut stmt=conn.prepare("SELECT item_id,integration,external_id,external_url,last_synced_at,create_pending,tags_base,item_type_base FROM item_links WHERE integration=?1 ORDER BY item_id").map_err(db)?;
        stmt.query_map([integration], |r| {
            Ok(psm_core::domain::item::ItemLink {
                item_id: r.get(0)?,
                integration: r.get(1)?,
                external_id: r.get(2)?,
                external_url: r.get(3)?,
                last_synced_at: r.get(4)?,
                create_pending: r.get(5)?,
                tags_base: r.get(6)?,
                item_type_base: r.get(7)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn set_item_tags_base(&self, item_id: i64, integration: &str, tags: &[String]) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE item_links SET tags_base=?3 WHERE item_id=?1 AND integration=?2",
                params![item_id, integration, to_json(tags)?],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_item_type_base(&self, item_id: i64, integration: &str, item_type: &str) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE item_links SET item_type_base=?3 WHERE item_id=?1 AND integration=?2",
                params![item_id, integration, item_type],
            )
            .map_err(db)?;
        Ok(())
    }
    fn definition_links(&self, integration: &str) -> Result<Vec<(String, DefinitionLink)>> {
        let conn = self.locked()?;
        let mut stmt=conn.prepare("SELECT key,platform_type,platform_meta FROM attribute_definition_links WHERE integration=?1 ORDER BY rowid").map_err(db)?;
        let rows = stmt
            .query_map([integration], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        rows.into_iter()
            .map(|(key, platform_type, meta)| {
                Ok((
                    key,
                    DefinitionLink {
                        platform_type,
                        platform_meta: from_json(&meta)?,
                    },
                ))
            })
            .collect()
    }
    fn publish_item(&self, item_id: i64) -> Result<PublishItem> {
        let conn = self.locked()?;
        publish_item(&conn, item_id)
    }
    fn active_publish_items(&self) -> Result<Vec<i64>> {
        let conn = self.locked()?;
        let mut stmt=conn.prepare("SELECT id FROM publish_items WHERE step IN ('prepare','upload','update','describe') ORDER BY id").map_err(db)?;
        stmt.query_map([], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
    }
    fn set_publish_step(
        &self,
        item_id: i64,
        step: PublishStep,
        failed_step: Option<PublishStep>,
        error: Option<&str>,
        at: i64,
    ) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        tx.execute(
            "UPDATE publish_items SET step=?1,failed_step=?2,error=?3 WHERE id=?4",
            params![step_name(step), failed_step.map(step_name), error, item_id],
        )
        .map_err(db)?;
        if step == PublishStep::Failed {
            tx.execute("UPDATE sessions SET last_activity_at=?1 WHERE id=(SELECT session_id FROM publish_items WHERE id=?2)",params![at,item_id]).map_err(db)?;
            tx.execute("INSERT INTO notifications(session_id,run_id,kind,text,created_at) SELECT session_id,run_id,'failed',?1,?2 FROM publish_items WHERE id=?3",params![format!("Publish failed · {}", error.unwrap_or_default()),at,item_id]).map_err(db)?;
        }
        tx.commit().map_err(db)
    }
    fn set_publish_progress(&self, item_id: i64, uploaded: i64, total: i64) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE publish_items SET uploaded=?1,total=?2 WHERE id=?3",
                params![uploaded, total, item_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn enqueue_publish_item(&self, item_id: i64, at: i64) -> Result<()> {
        let conn = self.locked()?;
        let queued:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE kind='publish_step' AND target=?1 AND status='queued')",[item_id.to_string()],|r|r.get(0)).map_err(db)?;
        if !queued {
            conn.execute("INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('publish_step',?1,'{}','queued',0,?2,?2,?2)",params![item_id.to_string(),at]).map_err(db)?;
        }
        Ok(())
    }
    fn set_export_waiting(&self, export_run_id: i64, waiting: bool) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE jobs SET error=?2 WHERE id=?1 AND kind='render_export' AND status='running'",
                params![export_run_id, waiting.then_some("waiting_for_editor")],
            )
            .map_err(db)?;
        Ok(())
    }
    fn item_stock(
        &self,
        item_id: i64,
        integration: &str,
    ) -> Result<Option<psm_core::domain::publish::StockChoice>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT location_id,location_name,quantity FROM item_stock WHERE item_id=?1 AND integration=?2",
            params![item_id, integration],
            |r| {
                Ok(psm_core::domain::publish::StockChoice {
                    location_id: r.get(0)?,
                    location_name: r.get(1)?,
                    quantity: r.get(2)?,
                })
            },
        )
        .optional()
        .map_err(db)
    }
    fn set_item_stock(
        &self,
        item_id: i64,
        integration: &str,
        choice: Option<&psm_core::domain::publish::StockChoice>,
    ) -> Result<()> {
        let conn = self.locked()?;
        match choice {
            Some(c) => conn.execute(
                "INSERT INTO item_stock(item_id,integration,location_id,location_name,quantity) VALUES (?1,?2,?3,?4,?5) ON CONFLICT(item_id,integration) DO UPDATE SET location_id=excluded.location_id,location_name=excluded.location_name,quantity=excluded.quantity",
                params![item_id, integration, c.location_id, c.location_name, c.quantity],
            ),
            None => conn.execute(
                "DELETE FROM item_stock WHERE item_id=?1 AND integration=?2",
                params![item_id, integration],
            ),
        }
        .map_err(db)?;
        Ok(())
    }
    fn publish_item_stock(
        &self,
        publish_item_id: i64,
    ) -> Result<Option<psm_core::domain::publish::StockChoice>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT location_id,location_name,quantity FROM publish_item_stock WHERE publish_item_id=?1",
            [publish_item_id],
            |r| {
                Ok(psm_core::domain::publish::StockChoice {
                    location_id: r.get(0)?,
                    location_name: r.get(1)?,
                    quantity: r.get(2)?,
                })
            },
        )
        .optional()
        .map_err(db)
    }
    fn set_publish_item_stock(
        &self,
        publish_item_id: i64,
        c: &psm_core::domain::publish::StockChoice,
    ) -> Result<()> {
        self.locked()?
            .execute(
                "INSERT OR REPLACE INTO publish_item_stock(publish_item_id,location_id,location_name,quantity) VALUES (?1,?2,?3,?4)",
                params![publish_item_id, c.location_id, c.location_name, c.quantity],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_publish_export(&self, item_id: i64, export_run_id: i64) -> Result<()> {
        self.locked()?
            .execute(
                "INSERT INTO settings(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![format!("publish_export:{item_id}"),export_run_id.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }
    fn export_retouch_gen(&self, export_run_id: i64, photo_id: i64) -> Result<Option<i64>> {
        let conn = self.locked()?;
        conn.query_row("SELECT json_extract(payload,'$.retouch_gens.\"' || ?2 || '\"') FROM jobs WHERE id=?1 AND kind='render_export'", params![export_run_id,photo_id], |r| r.get(0)).optional().map_err(db).map(|value| value.flatten())
    }
    fn photo_link(
        &self,
        photo_id: i64,
        item_id: i64,
        role: &str,
        slot: OutputSlot,
    ) -> Result<Option<PhotoLink>> {
        let conn = self.locked()?;
        photo_link_from(&conn, photo_id, item_id, role, slot)
    }
    fn upsert_photo_link(&self, link: &PhotoLink, at: i64) -> Result<()> {
        self.locked()?.execute("INSERT INTO photo_links(photo_id,integration,item_id,role,slot,external_id,upload_state,export_sha256,superseded_ids,updated_at,revision,retouch_gen,composition_rev) VALUES (?1,'shopify',?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(photo_id,integration,item_id,role,slot) DO UPDATE SET external_id=excluded.external_id,upload_state=excluded.upload_state,export_sha256=excluded.export_sha256,superseded_ids=excluded.superseded_ids,updated_at=excluded.updated_at,revision=excluded.revision,retouch_gen=excluded.retouch_gen,composition_rev=excluded.composition_rev",params![link.photo_id,link.item_id,link.role,slot_name(link.slot),link.external_id,link.upload_state,link.export_sha256,to_json(&link.superseded_ids)?,at,link.revision,link.retouch_gen,link.composition_rev]).map_err(db)?;
        Ok(())
    }
    fn retire_photo_links(
        &self,
        item_id: i64,
        photo_id: i64,
        role: &str,
        keep: &[OutputSlot],
        at: i64,
    ) -> Result<Vec<PhotoLink>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let candidates = {
            let mut stmt = tx
                .prepare(&format!("SELECT {PHOTO_LINK_COLUMNS} FROM photo_links WHERE photo_id=?1 AND integration='shopify' AND item_id=?2 AND role=?3 AND upload_state IS NOT 'retired' ORDER BY id"))
                .map_err(db)?;
            stmt.query_map(params![photo_id, item_id, role], photo_link_row)
                .map_err(db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db)?
        };
        let mut retired = Vec::new();
        for row in candidates {
            let mut link = map_photo_link(row)?;
            if keep.contains(&link.slot) {
                continue;
            }
            tx.execute(
                "UPDATE photo_links SET upload_state='retired', updated_at=?5 WHERE photo_id=?1 AND integration='shopify' AND item_id=?2 AND role=?3 AND slot=?4",
                params![photo_id, item_id, role, slot_name(link.slot), at],
            )
            .map_err(db)?;
            link.upload_state = "retired".into();
            retired.push(link);
        }
        tx.commit().map_err(db)?;
        Ok(retired)
    }
    fn photo_links_for_item(&self, item_id: i64) -> Result<Vec<PhotoLink>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare(&format!("SELECT {PHOTO_LINK_COLUMNS} FROM photo_links WHERE integration='shopify' AND item_id=?1 ORDER BY id"))
            .map_err(db)?;
        stmt.query_map([item_id], photo_link_row)
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?
            .into_iter()
            .map(map_photo_link)
            .collect()
    }
    fn complete_publish_item(
        &self,
        item_id: i64,
        at: i64,
        text: &str,
        completion: Option<&psm_core::domain::work::NewCompletion>,
    ) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        tx.execute("UPDATE publish_items SET step='done',failed_step=NULL,error=NULL,finished_at=?1 WHERE id=?2",params![at,item_id]).map_err(db)?;
        tx.execute("UPDATE sessions SET published_at=?1,published_seq=(SELECT confirmed_change_seq FROM publish_items WHERE id=?2),last_activity_at=?1 WHERE id=(SELECT session_id FROM publish_items WHERE id=?2)",params![at,item_id]).map_err(db)?;
        // A10: the reasons this publish answered are gone.
        tx.execute("DELETE FROM session_changes WHERE session_id=(SELECT session_id FROM publish_items WHERE id=?1) AND seq<=(SELECT published_seq FROM sessions WHERE id=(SELECT session_id FROM publish_items WHERE id=?1))",params![item_id]).map_err(db)?;
        tx.execute("INSERT INTO notifications(session_id,run_id,kind,text,created_at) SELECT session_id,run_id,'published',?1,?2 FROM publish_items WHERE id=?3",params![text,at,item_id]).map_err(db)?;
        tx.execute(
            "DELETE FROM settings WHERE key=?1",
            [format!("publish_export:{item_id}")],
        )
        .map_err(db)?;
        // MG7 (MC-MG12 §1, §3): the completion row rides on this commit, or nothing does.
        if let Some(row) = completion {
            tx.execute(
                "INSERT INTO work_completions(session_id, item_id, session_ref, worker_id, item_ref, \
                 work_ref, untracked, state, attempts, next_at, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', 0, ?8, ?8)",
                params![
                    row.session_id,
                    row.item_id,
                    row.session_ref,
                    row.worker_id,
                    to_json(&row.item)?,
                    row.work_ref,
                    row.untracked,
                    at
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)
    }
    fn notifications(&self, session_id: Option<i64>) -> Result<Vec<Notification>> {
        let conn = self.locked()?;
        let sql = if session_id.is_some() {
            "SELECT n.id,n.session_id,n.run_id,n.kind,n.text,n.created_at,pi.id FROM notifications n JOIN publish_items pi ON pi.run_id=n.run_id AND pi.session_id=n.session_id WHERE n.session_id=?1 ORDER BY n.id DESC"
        } else {
            "SELECT n.id,n.session_id,n.run_id,n.kind,n.text,n.created_at,pi.id FROM notifications n JOIN publish_items pi ON pi.run_id=n.run_id AND pi.session_id=n.session_id ORDER BY n.id DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(db)?;
        stmt.query_map(rusqlite::params_from_iter(session_id), |r| {
            Ok(Notification {
                id: r.get(0)?,
                item_id: r.get(6)?,
                session_id: r.get(1)?,
                run_id: r.get(2)?,
                kind: r.get(3)?,
                text: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }

    fn mechanism_version(&self) -> Result<String> {
        self.locked()?
            .query_row(
                "SELECT value FROM settings WHERE key='mechanisms_version'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| Error::InvalidData(e.to_string()))
    }

    fn record_hook(
        &self,
        spool_name: &str,
        hook: &str,
        payload: &str,
        received_at: i64,
    ) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn
            .transaction()
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        let inserted = tx
            .execute(
                "INSERT OR IGNORE INTO settings(key, value) VALUES (?1, 'processed')",
                params![format!("spool:{spool_name}")],
            )
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        if inserted == 1 {
            tx.execute("INSERT INTO capture_events(source, hook, payload, received_at) VALUES ('hook', ?1, ?2, ?3)", params![hook, payload, received_at]).map_err(|e| Error::InvalidData(e.to_string()))?;
        }
        tx.commit().map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(())
    }
    fn insert_exposure(&self, exposure: &NewExposure) -> Result<i64> {
        self.ledger_insert_exposure(exposure)
    }
    fn set_exposure_status(&self, id: i64, status: ExposureStatus) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE camera_exposures SET status=?2 WHERE id=?1",
                params![id, status.as_str()],
            )
            .map_err(db)?;
        Ok(())
    }
    fn set_exposures_status_where(
        &self,
        from: ExposureStatus,
        to: ExposureStatus,
    ) -> Result<usize> {
        self.locked()?
            .execute(
                "UPDATE camera_exposures SET status=?2 WHERE status=?1",
                params![from.as_str(), to.as_str()],
            )
            .map_err(db)
    }
    fn exposures(&self, status: Option<ExposureStatus>) -> Result<Vec<Exposure>> {
        self.ledger_exposures(status)
    }
    fn exposure(&self, id: i64) -> Result<Option<Exposure>> {
        self.ledger_exposure(id)
    }
    fn set_delivery_done(&self, id: i64) -> Result<()> {
        self.locked()?
            .execute(
                "UPDATE camera_deliveries SET state='done' WHERE id=?1",
                [id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn deliveries_by_key(&self, file_key: &str) -> Result<Vec<DeliveryRow>> {
        deliveries_where(&*self.locked()?, "file_key=?1", [file_key])
    }
    fn deliveries_by_stem(&self, stem_key: &str) -> Result<Vec<DeliveryRow>> {
        let escaped = stem_key
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let rows = deliveries_where(
            &*self.locked()?,
            "file_key=?1 OR file_key LIKE ?2 ESCAPE '\\'",
            params![stem_key, format!("{escaped}.%")],
        )?;
        Ok(rows
            .into_iter()
            .filter(|row| psm_core::mechanisms::capture_ledger::stem_key(&row.file_key) == stem_key)
            .collect())
    }
    fn deliveries_for_exposure(&self, exposure_id: i64) -> Result<Vec<DeliveryRow>> {
        deliveries_where(&*self.locked()?, "exposure_id=?1", [exposure_id])
    }
    fn insert_quick_picture(&self, q: &QuickPicture) -> Result<()> {
        self.locked()?
            .execute(
                "INSERT OR REPLACE INTO quick_pictures(exposure_id,file,width,height,seq,age_ms,created_at) \
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![q.exposure_id, q.file, q.width, q.height, q.seq, q.age_ms, q.created_at],
            )
            .map_err(db)?;
        Ok(())
    }
    fn quick_picture_of_exposure(&self, exposure_id: i64) -> Result<Option<QuickPicture>> {
        quick_of_exposure(&*self.locked()?, exposure_id)
    }
    fn quick_picture_of_photo(&self, photo_id: i64) -> Result<Option<QuickPicture>> {
        quick_of_photo(&*self.locked()?, photo_id)
    }
    fn quick_picture_in_session(
        &self,
        session_id: i64,
        exposure_id: i64,
    ) -> Result<Option<QuickPicture>> {
        self.locked()?
            .query_row(
                &format!(
                    "SELECT {QUICK_COLUMNS} FROM quick_pictures q JOIN camera_exposures e ON \
                     e.id=q.exposure_id WHERE q.exposure_id=?1 AND e.session_id=?2"
                ),
                params![exposure_id, session_id],
                quick_row,
            )
            .optional()
            .map_err(db)
    }
    fn quick_picture_states(&self) -> Result<Vec<QuickPictureState>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {QUICK_COLUMNS},e.exposed_at,EXISTS(SELECT 1 FROM camera_deliveries d \
                 JOIN photos p ON p.raw_path=d.final_path WHERE d.exposure_id=q.exposure_id AND \
                 d.outcome!='duplicate') FROM quick_pictures q LEFT JOIN camera_exposures e ON \
                 e.id=q.exposure_id ORDER BY q.exposure_id"
            ))
            .map_err(db)?;
        stmt.query_map([], |r| {
            Ok(QuickPictureState {
                picture: quick_row(r)?,
                exposed_at: r.get(7)?,
                has_photo: r.get::<_, i64>(8)? != 0,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn delete_quick_picture(&self, exposure_id: i64) -> Result<()> {
        self.locked()?
            .execute(
                "DELETE FROM quick_pictures WHERE exposure_id=?1",
                [exposure_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn delete_held_framing(&self, exposure_id: i64) -> Result<()> {
        self.locked()?
            .execute(
                "DELETE FROM held_framings WHERE exposure_id=?1",
                [exposure_id],
            )
            .map_err(db)?;
        Ok(())
    }
    fn delete_held_framings_before(&self, cutoff: i64) -> Result<usize> {
        self.locked()?
            .execute("DELETE FROM held_framings WHERE updated_at<?1", [cutoff])
            .map_err(db)
    }
    fn pending_deliveries(&self) -> Result<Vec<DeliveryRow>> {
        deliveries_where(&*self.locked()?, "state='pending'", [])
    }
    fn pending_delivery_for_written_path(&self, written_path: &str) -> Result<Option<DeliveryRow>> {
        Ok(deliveries_where(
            &*self.locked()?,
            "state='pending' AND written_path=?1",
            [written_path],
        )?
        .pop())
    }
    fn delivery_for_path(&self, canonical: &str) -> Result<Option<DeliveryAt>> {
        let row: Option<(Option<i64>, i64, String, String)> = self
            .locked()?
            .query_row(
                "SELECT CASE WHEN EXISTS(SELECT 1 FROM sessions s WHERE s.id=d.session_id) THEN d.session_id END, COALESCE(e.exposed_at,d.completed_at), d.outcome, d.sha256 FROM camera_deliveries d LEFT JOIN camera_exposures e ON e.id=d.exposure_id WHERE d.final_path=?1 ORDER BY d.id DESC LIMIT 1",
                [canonical],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(db)?;
        row.map(|(session_id, at, outcome, sha256)| {
            Ok(DeliveryAt {
                session_id,
                at,
                outcome: DeliveryOutcome::parse(&outcome)
                    .ok_or_else(|| Error::InvalidData(format!("delivery outcome {outcome}")))?,
                sha256,
            })
        })
        .transpose()
    }
    fn filed_delivery_size(&self, canonical: &str) -> Result<Option<u64>> {
        self.locked()?
            .query_row(
                "SELECT size FROM camera_deliveries WHERE final_path=?1 AND state='done' \
                 ORDER BY id DESC LIMIT 1",
                [canonical],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .map_err(db)
            .map(|size| size.and_then(|s| u64::try_from(s).ok()))
    }
    fn completed_names_since(&self, since_ms: i64) -> Result<Vec<(String, u64, i64)>> {
        self.ledger_completed_names_since(since_ms)
    }
    fn item_folder_key_frozen(&self, item_id: i64) -> Result<bool> {
        item_folder_key_frozen(&*self.locked()?, item_id)
    }
    fn deliveries(&self) -> Result<Vec<DeliveryRow>> {
        deliveries_where(&*self.locked()?, "1=1", [])
    }

    fn item_retention(&self, item_id: i64) -> Result<ItemRetention> {
        let conn = self.locked()?;
        Ok(conn
            .query_row(
                "SELECT keep_files,cleared_at,restored_at,remote_checked_at,blocked_reason,blocked_seq,\
                 blocked_missing FROM item_retention WHERE item_id=?1",
                [item_id],
                |r| {
                    let reason: Option<String> = r.get(4)?;
                    let seq: Option<i64> = r.get(5)?;
                    let missing: Option<i64> = r.get(6)?;
                    let block = match reason.as_deref() {
                        Some("product_gone") => Some(RetentionBlock::ProductGone),
                        Some("images_missing") => Some(RetentionBlock::ImagesMissing {
                            missing: u32::try_from(missing.unwrap_or(0)).unwrap_or(0),
                        }),
                        _ => None,
                    };
                    Ok(ItemRetention {
                        keep_files: r.get::<_, i64>(0)? != 0,
                        cleared_at: r.get(1)?,
                        restored_at: r.get(2)?,
                        remote_checked_at: r.get(3)?,
                        blocked: block.zip(seq),
                    })
                },
            )
            .optional()
            .map_err(db)?
            .unwrap_or_default())
    }
    fn set_item_keep_files(&self, item_id: i64, keep: bool) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO item_retention(item_id,keep_files) VALUES (?1,?2) ON CONFLICT(item_id) DO UPDATE SET keep_files=excluded.keep_files",
            params![item_id, keep as i64],
        )
        .map_err(db)?;
        Ok(())
    }
    fn item_retention_block(
        &self,
        item_id: i64,
        block: Option<(RetentionBlock, i64)>,
    ) -> Result<()> {
        let (reason, seq, missing) = match block {
            Some((why, seq)) => (
                Some(why.as_str()),
                Some(seq),
                match why {
                    RetentionBlock::ImagesMissing { missing } => Some(i64::from(missing)),
                    RetentionBlock::ProductGone => None,
                },
            ),
            None => (None, None, None),
        };
        self.locked()?
            .execute(
                "INSERT INTO item_retention(item_id,blocked_reason,blocked_seq,blocked_missing) \
                 VALUES (?1,?2,?3,?4) ON CONFLICT(item_id) DO UPDATE SET \
                 blocked_reason=excluded.blocked_reason,blocked_seq=excluded.blocked_seq,\
                 blocked_missing=excluded.blocked_missing",
                params![item_id, reason, seq, missing],
            )
            .map_err(db)?;
        Ok(())
    }
    fn mark_item_cleared(&self, item_id: i64, at: i64, images: &[ArchivedImage]) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        tx.execute(
            "INSERT INTO item_retention(item_id,cleared_at) VALUES (?1,?2) ON CONFLICT(item_id) DO UPDATE SET cleared_at=excluded.cleared_at",
            params![item_id, at],
        )
        .map_err(db)?;
        replace_archived_images(&tx, item_id, images)?;
        tx.commit().map_err(db)
    }
    fn set_remote_record(
        &self,
        item_id: i64,
        images: &[ArchivedImage],
        checked_at: i64,
        first_read: bool,
    ) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        // MC-H3.2: the pin, the clearing and the bring-back times stay as they are.
        tx.execute(
            "INSERT INTO item_retention(item_id,remote_checked_at) VALUES (?1,?2) ON CONFLICT(item_id) DO UPDATE SET remote_checked_at=excluded.remote_checked_at",
            params![item_id, checked_at],
        )
        .map_err(db)?;
        // MC-MG10 (c), ST.2: the first-open read of an adopted item with pictures sets the
        // shop-pictures fact once; nothing ever clears it.
        if first_read && !images.is_empty() {
            tx.execute(
                "UPDATE item_retention SET shop_pictures_at=?2 WHERE item_id=?1 AND shop_pictures_at IS NULL \
                 AND EXISTS (SELECT 1 FROM items i WHERE i.id=?1 AND i.origin='linked')",
                params![item_id, checked_at],
            )
            .map_err(db)?;
        }
        replace_archived_images(&tx, item_id, images)?;
        tx.commit().map_err(db)
    }
    fn swap_work_instance(&self, instance_id: &str, at: i64) -> Result<Option<String>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let previous = tx
            .query_row(
                "SELECT instance_id FROM work_instance WHERE id=1",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        tx.execute(
            "INSERT INTO work_instance (id, instance_id, launched_at) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET instance_id=excluded.instance_id,
             launched_at=excluded.launched_at",
            params![instance_id, at],
        )
        .map_err(db)?;
        tx.commit().map_err(db)?;
        Ok(previous)
    }
    fn work_facts(&self, session_id: i64) -> Result<Option<psm_core::domain::work::WorkFacts>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT s.item_id, i.sku, i.barcode, \
                (SELECT m.external_id FROM item_links m WHERE m.item_id=i.id AND m.integration=?2), \
                s.published_at, r.cleared_at, r.restored_at, r.shop_pictures_at, \
                EXISTS(SELECT 1 FROM item_links l WHERE l.item_id=i.id AND l.integration=?3), \
                i.origin='linked', \
                (SELECT COUNT(*) FROM photos p WHERE p.session_id=s.id), \
                r.remote_checked_at IS NOT NULL, \
                (SELECT COUNT(*) FROM archived_images a WHERE a.item_id=i.id) \
             FROM sessions s LEFT JOIN items i ON i.id=s.item_id \
             LEFT JOIN item_retention r ON r.item_id=i.id WHERE s.id=?1",
            params![
                session_id,
                WORK_SUPPLIER_LINK,
                psm_core::services::retention::INTEGRATION
            ],
            |r| {
                let cleared_at: Option<i64> = r.get(5)?;
                Ok(psm_core::domain::work::WorkFacts {
                    session_id,
                    item_id: r.get(0)?,
                    sku: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    barcode: r.get(2)?,
                    supplier_id: r.get(3)?,
                    published_at: r.get(4)?,
                    cleared_at,
                    restored_at: r.get(6)?,
                    shop_pictures_at: r.get(7)?,
                    remote: RemoteInput {
                        cleared: cleared_at.is_some(),
                        linked: r.get::<_, Option<bool>>(8)?.unwrap_or(false),
                        adopted: r.get::<_, Option<bool>>(9)?.unwrap_or(false),
                        photo_rows: r.get::<_, i64>(10)? as usize,
                        checked: r.get::<_, Option<bool>>(11)?.unwrap_or(false),
                        pictures: r.get::<_, i64>(12)? as usize,
                    },
                })
            },
        )
        .optional()
        .map_err(db)
    }
    fn work_item(&self, item_id: i64) -> Result<Option<psm_core::domain::work::WorkItem>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT task_first_at, task_last_at, work_ref, work_ref_at FROM work_items WHERE item_id=?1",
            [item_id],
            |r| {
                Ok(psm_core::domain::work::WorkItem {
                    item_id,
                    task_first_at: r.get(0)?,
                    task_last_at: r.get(1)?,
                    work_ref: r.get(2)?,
                    work_ref_at: r.get(3)?,
                })
            },
        )
        .optional()
        .map_err(db)
    }
    fn record_task_work(&self, item_id: i64, at: i64, work_ref: Option<&str>) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO work_items(item_id, task_first_at, task_last_at, work_ref, work_ref_at) \
             VALUES (?1, ?2, ?2, ?3, CASE WHEN ?3 IS NULL THEN NULL ELSE ?2 END) \
             ON CONFLICT(item_id) DO UPDATE SET \
               task_first_at=COALESCE(task_first_at, ?2), task_last_at=?2, \
               work_ref=COALESCE(?3, work_ref), \
               work_ref_at=CASE WHEN ?3 IS NULL THEN work_ref_at ELSE ?2 END",
            params![item_id, at, work_ref],
        )
        .map_err(db)?;
        Ok(())
    }
    fn work_completion_due(&self, now: i64) -> Result<Option<psm_core::domain::work::Completion>> {
        let conn = self.locked()?;
        let head = conn
            .query_row(
                &format!(
                    "SELECT {COMPLETION_COLUMNS} FROM work_completions \
                     WHERE state='pending' ORDER BY id LIMIT 1"
                ),
                [],
                completion_row,
            )
            .optional()
            .map_err(db)?;
        head.map(map_completion)
            .transpose()
            .map(|row| row.filter(|r| r.next_at <= now))
    }
    fn work_completion_update(&self, row: &psm_core::domain::work::Completion) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "UPDATE work_completions SET work_ref=?1, state=?2, attempts=?3, next_at=?4, \
             held_reason=?5, result=?6, final_at=?7 WHERE id=?8",
            params![
                row.work_ref,
                row.state.as_str(),
                row.attempts,
                row.next_at,
                row.held_reason,
                row.result,
                row.final_at,
                row.id
            ],
        )
        .map_err(db)?;
        Ok(())
    }
    fn work_completions_release_held(&self, now: i64) -> Result<usize> {
        let conn = self.locked()?;
        conn.execute(
            "UPDATE work_completions SET state='pending', held_reason=NULL, next_at=?1 \
             WHERE state='held'",
            [now],
        )
        .map_err(db)
    }
    fn work_completions_held(&self) -> Result<Vec<psm_core::domain::work::Completion>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {COMPLETION_COLUMNS} FROM work_completions WHERE state='held' ORDER BY id"
            ))
            .map_err(db)?;
        stmt.query_map([], completion_row)
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?
            .into_iter()
            .map(map_completion)
            .collect()
    }
    fn work_completions_prune(&self, before: i64) -> Result<usize> {
        let conn = self.locked()?;
        conn.execute(
            "DELETE FROM work_completions WHERE state='final' AND final_at < ?1",
            [before],
        )
        .map_err(db)
    }
    fn set_work_ref(&self, item_id: i64, work_ref: &str, at: i64) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO work_items(item_id, work_ref, work_ref_at) VALUES (?1, ?2, ?3) \
             ON CONFLICT(item_id) DO UPDATE SET work_ref=?2, work_ref_at=?3",
            params![item_id, work_ref, at],
        )
        .map_err(db)?;
        Ok(())
    }
    fn link_supplier_item(
        &self,
        item_id: i64,
        supplier_id: &str,
        barcode_if_empty: Option<&str>,
        at: i64,
    ) -> Result<Option<String>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT external_id FROM item_links WHERE item_id=?1 AND integration=?2",
                params![item_id, WORK_SUPPLIER_LINK],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        let kept = match existing {
            None => {
                tx.execute(
                    "INSERT INTO item_links(item_id,integration,external_id,external_url,create_pending) \
                     VALUES (?1,?2,?3,NULL,0)",
                    params![item_id, WORK_SUPPLIER_LINK, supplier_id],
                )
                .map_err(db)?;
                None
            }
            Some(same) if same == supplier_id => None,
            Some(other) => Some(other),
        };
        if let Some(barcode) = barcode_if_empty.map(str::trim).filter(|b| !b.is_empty()) {
            tx.execute(
                "UPDATE items SET barcode=?2,updated_at=?3 \
                 WHERE id=?1 AND (barcode IS NULL OR trim(barcode)='')",
                params![item_id, barcode, at],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        Ok(kept)
    }
    fn update_remote_urls(
        &self,
        item_id: i64,
        updates: &[(String, Option<String>, Option<i64>)],
    ) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        for (media_id, url, bytes) in updates {
            // A `None` URL stores the empty string: the picture is gone (MC-H1.4).
            tx.execute(
                "UPDATE archived_images SET url=?3, bytes=COALESCE(?4,bytes) WHERE item_id=?1 AND media_id=?2",
                params![item_id, media_id, url.as_deref().unwrap_or(""), bytes],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)
    }
    fn bring_back(&self, input: psm_core::domain::remote::BringBackInput) -> Result<Vec<i64>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let at = input.at;
        // (a) Every photo row the session had is retired: hidden, its files gone (M-H4), its
        // links for the item gone, its place released (10G §6.4: it leaves the shot count and
        // leaves no container to refill). The rows stay (history, UNIQUE(session_id, raw_path)).
        tx.execute(
            "DELETE FROM photo_links WHERE item_id=?1 AND photo_id IN (SELECT id FROM photos WHERE session_id=?2)",
            params![input.item_id, input.session_id],
        )
        .map_err(db)?;
        tx.execute(
            "INSERT INTO photo_places(photo_id,released) SELECT id,1 FROM photos WHERE session_id=?1 ON CONFLICT(photo_id) DO UPDATE SET released=1",
            [input.session_id],
        )
        .map_err(db)?;
        tx.execute(
            "UPDATE photos SET classification='deleted',position=NULL,original_preview_path=NULL,adjusted_preview_path=NULL,thumbnail_path=NULL,integrity='raw_missing' WHERE session_id=?1",
            [input.session_id],
        )
        .map_err(db)?;
        // The containers of the session's shooting template (none for an untemplated session).
        let item_type: String = tx
            .query_row(
                "SELECT item_type FROM items WHERE id=?1",
                [input.item_id],
                |r| r.get(0),
            )
            .map_err(db)?;
        let containers: Vec<i64> = {
            let mut stmt = tx
                .prepare("SELECT c.final_no FROM template_containers c JOIN shooting_templates t ON t.id=c.template_id WHERE t.type_key=?1")
                .map_err(db)?;
            stmt.query_map(
                [psm_core::mechanisms::template::type_key(&item_type)],
                |r| r.get(0),
            )
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?
        };
        let mut ids = Vec::with_capacity(input.files.len());
        for file in &input.files {
            let main = file.role == psm_core::services::retention::ROLE_GALLERY;
            let classification = if main { "main" } else { "condition" };
            // (b) The photo, its composition exactly as published, its RAW state and its jobs.
            let uid = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO photos(uid,session_id,raw_path,raw_hash,source,captured_at,created_at,classification,position) VALUES (?1,?2,?3,?4,'import',?5,?5,?6,?7)",
                params![uid, input.session_id, file.path, file.sha256, at, classification, file.position],
            )
            .map_err(db)?;
            let id = tx.last_insert_rowid();
            // NE4 (PC-1, projection L10): the brought-back photo's develop row.
            super::develop::insert_photo_develop(
                &tx,
                id,
                None,
                self.new_photo_look(),
                self.new_session_source(),
                at,
            )?;
            tx.execute(
                "INSERT INTO compositions(photo_id,kind,shape,orientation,quarter_turns,flip,straighten,x,y,w,h,origin,revision,updated_at) VALUES (?1,'normal','original','named',0,'none',0,0,0,1,1,'default',0,?2)",
                params![id, at],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO raw_state(raw_path,path_key) VALUES (?1,?2) ON CONFLICT(raw_path) DO UPDATE SET path_key=excluded.path_key",
                params![file.path, psm_core::mechanisms::arrival::path_key(&file.path)],
            )
            .map_err(db)?;
            for kind in ["original_preview", "render_preview"] {
                tx.execute(
                    "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES (?1,?2,'{}','queued',0,?3,?3,?3)",
                    params![kind, file.path, at],
                )
                .map_err(db)?;
            }
            if main && !containers.is_empty() {
                // 10G §4.4, §6.1: the published order is kept; main photo k is placed by hand in
                // the container whose final number is k (none past the last container).
                let slot = containers.contains(&file.position).then_some(file.position);
                tx.execute(
                    "INSERT INTO photo_places(photo_id,slot,place_by_hand) VALUES (?1,?2,1)",
                    params![id, slot],
                )
                .map_err(db)?;
            }
            // (c) Linked to the media it came from, as uploaded at its current state.
            let retouch_gen: i64 = tx
                .query_row(
                    "SELECT retouch_gen FROM raw_state WHERE raw_path=?1",
                    [&file.path],
                    |r| r.get(0),
                )
                .map_err(db)?;
            let role = if main {
                psm_core::services::retention::ROLE_GALLERY.to_owned()
            } else {
                input.link_role_condition.clone()
            };
            tx.execute(
                "INSERT INTO photo_links(photo_id,integration,item_id,role,slot,external_id,revision,retouch_gen,composition_rev,superseded_ids,upload_state,updated_at) VALUES (?1,'shopify',?2,?3,'single',?4,0,?5,0,NULL,'ready',?6)",
                params![id, input.item_id, role, file.media_id, retouch_gen, at],
            )
            .map_err(db)?;
            ids.push(id);
        }
        // (d) The item is on this Mac again; the record rows stay (ignored while it is local).
        tx.execute(
            "INSERT INTO item_retention(item_id,restored_at) VALUES (?1,?2) ON CONFLICT(item_id) DO UPDATE SET cleared_at=NULL,restored_at=excluded.restored_at",
            params![input.item_id, at],
        )
        .map_err(db)?;
        // (e) `sessions.change_seq` is left as it is: bringing back is not an edit.
        tx.commit().map_err(db)?;
        Ok(ids)
    }
    fn remote_input(&self, session_id: i64) -> Result<RemoteInput> {
        let conn = self.locked()?;
        remote_input_from(&conn, session_id)
    }
    fn remote_covers(&self) -> Result<Vec<psm_core::mechanisms::remote::RemoteCover>> {
        let conn = self.locked()?;
        remote_covers_for(&conn, None)
    }
    fn remote_cover(
        &self,
        session_id: i64,
    ) -> Result<Option<psm_core::mechanisms::remote::RemoteCover>> {
        let conn = self.locked()?;
        Ok(remote_covers_for(&conn, Some(session_id))?
            .into_iter()
            .next())
    }
    fn archived_images(&self, item_id: i64) -> Result<Vec<ArchivedImage>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT role,position,media_id,url,bytes FROM archived_images WHERE item_id=?1 ORDER BY role<>'gallery',position")
            .map_err(db)?;
        stmt.query_map([item_id], |r| {
            Ok(ArchivedImage {
                role: r.get(0)?,
                position: r.get(1)?,
                media_id: r.get(2)?,
                url: r.get(3)?,
                bytes: r.get(4)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
    }
    fn cleared_sessions(&self) -> Result<Vec<i64>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT s.id FROM sessions s JOIN item_retention r ON r.item_id=s.item_id WHERE r.cleared_at IS NOT NULL ORDER BY s.id")
            .map_err(db)?;
        stmt.query_map([], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
    }
    fn session_cleared(&self, session_id: i64) -> Result<bool> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sessions s JOIN item_retention r ON r.item_id=s.item_id WHERE s.id=?1 AND r.cleared_at IS NOT NULL)",
            [session_id],
            |r| r.get(0),
        ).map_err(db)
    }
    fn pending_denials(&self) -> Result<Vec<psm_core::domain::storage::PhotoDenial>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT photo_id,denied_at,files_deleted_at FROM photo_denials WHERE files_deleted_at IS NULL ORDER BY denied_at,photo_id")
            .map_err(db)?;
        stmt.query_map([], denial_row)
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)
    }
    fn photo_denial(
        &self,
        photo_id: i64,
    ) -> Result<Option<psm_core::domain::storage::PhotoDenial>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT photo_id,denied_at,files_deleted_at FROM photo_denials WHERE photo_id=?1",
            [photo_id],
            denial_row,
        )
        .optional()
        .map_err(db)
    }
    fn mark_denial_files_deleted(&self, photo_id: i64, at: i64) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "UPDATE photo_denials SET files_deleted_at=?1 WHERE photo_id=?2",
            params![at, photo_id],
        )
        .map_err(db)?;
        Ok(())
    }
    fn session_research_running(&self, session_id: i64) -> Result<bool> {
        let conn = self.locked()?;
        super::session_delete::research_running(&conn, session_id)
    }
    fn delete_session_rows(
        &self,
        session_id: i64,
    ) -> Result<psm_core::domain::storage::DeletedRows> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let deleted = super::session_delete::delete_session_rows(&tx, session_id)?;
        tx.commit().map_err(db)?;
        Ok(deleted)
    }
    fn clear_item_illustrations(&self, item_id: i64) -> Result<Vec<String>> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let sessions: Vec<i64> = {
            let mut stmt = tx
                .prepare("SELECT id FROM sessions WHERE item_id=?1")
                .map_err(db)?;
            stmt.query_map([item_id], |r| r.get(0))
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)?
        };
        let unused = super::session_delete::delete_illustration_rows(&tx, &sessions)?;
        tx.commit().map_err(db)?;
        Ok(unused)
    }
    fn publish_illustrations(
        &self,
        session_id: i64,
    ) -> Result<Vec<psm_core::domain::publish::PublishIllustration>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare(
                // IC2 (PB.1, PB.3 amended): every illustration of the session, a set's added
                // views included; the publish service keeps and orders them by the effective guide.
                "SELECT i.id,i.item_id,i.state,i.approved,i.webp_sha,i.view_id,i.file_format,\
                 i.sheet_key IS NOT NULL \
                 FROM illustrations i WHERE i.session_id=?1 ORDER BY i.id",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([session_id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, bool>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, bool>(7)?,
                ))
            })
            .map_err(db)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db)?;
        rows.into_iter()
            .map(
                |(id, item_id, state, approved, webp_sha, view_id, file_format, on_sheet)| {
                    Ok(psm_core::domain::publish::PublishIllustration {
                        illustration_id: id,
                        item_id,
                        view_id,
                        state: serde_json::from_value(serde_json::Value::String(state))
                            .map_err(|e| Error::InvalidData(e.to_string()))?,
                        approved,
                        webp_sha,
                        file_format: psm_core::domain::illustration::DeliveredFormat::from_ending(
                            &file_format,
                        )
                        .ok_or_else(|| {
                            Error::InvalidData(format!("illustration file format {file_format}"))
                        })?,
                        on_sheet,
                        view_index: 0,
                    })
                },
            )
            .collect()
    }
    fn illustration_link(
        &self,
        illustration_id: i64,
        integration: &str,
        webp_sha: &str,
    ) -> Result<Option<psm_core::domain::publish::IllustrationLink>> {
        let conn = self.locked()?;
        conn.query_row(
            "SELECT illustration_id,integration,item_id,role,webp_sha,external_id,upload_state \
             FROM illustration_links WHERE illustration_id=?1 AND integration=?2 AND webp_sha=?3",
            params![illustration_id, integration, webp_sha],
            |r| {
                Ok(psm_core::domain::publish::IllustrationLink {
                    illustration_id: r.get(0)?,
                    integration: r.get(1)?,
                    item_id: r.get(2)?,
                    role: r.get(3)?,
                    webp_sha: r.get(4)?,
                    external_id: r.get(5)?,
                    upload_state: r.get(6)?,
                })
            },
        )
        .optional()
        .map_err(db)
    }
    fn upsert_illustration_link(
        &self,
        link: &psm_core::domain::publish::IllustrationLink,
        at: i64,
    ) -> Result<()> {
        let conn = self.locked()?;
        conn.execute(
            "INSERT INTO illustration_links(illustration_id,integration,item_id,role,webp_sha,\
             external_id,upload_state,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8) \
             ON CONFLICT(illustration_id,integration,webp_sha) DO UPDATE SET \
             item_id=excluded.item_id,role=excluded.role,external_id=excluded.external_id,\
             upload_state=excluded.upload_state,updated_at=excluded.updated_at",
            params![
                link.illustration_id,
                link.integration,
                link.item_id,
                link.role,
                link.webp_sha,
                link.external_id,
                link.upload_state,
                at
            ],
        )
        .map_err(db)?;
        Ok(())
    }

    fn relocate_raw(&self, old: &str, new: &str, cache_dirs: &[(String, String)]) -> Result<()> {
        let mut conn = self.locked()?;
        let tx = conn.transaction().map_err(db)?;
        let taken: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM photos WHERE raw_path=?1)",
                [new],
                |r| r.get(0),
            )
            .map_err(db)?;
        if taken {
            return Err(Error::InvalidData(format!(
                "{new} is already the file of another photo"
            )));
        }
        // A leftover state row of a RAW no photo names any more must not block the key.
        tx.execute("DELETE FROM raw_state WHERE raw_path=?1", [new])
            .map_err(db)?;
        tx.execute(
            "UPDATE photos SET raw_path=?2 WHERE raw_path=?1",
            params![old, new],
        )
        .map_err(db)?;
        for (from, to) in cache_dirs {
            let prefix = format!("{from}/");
            for column in [
                "original_preview_path",
                "adjusted_preview_path",
                "thumbnail_path",
            ] {
                tx.execute(
                    &format!("UPDATE photos SET {column}=?3 || substr({column}, length(?2)) WHERE raw_path=?1 AND substr({column}, 1, length(?2))=?2"),
                    params![new, prefix, to],
                )
                .map_err(db)?;
            }
        }
        tx.execute(
            "UPDATE raw_state SET raw_path=?2, path_key=?3 WHERE raw_path=?1",
            params![old, new, psm_core::mechanisms::arrival::path_key(new)],
        )
        .map_err(db)?;
        tx.execute(
            "UPDATE session_changes SET raw_path=?2 WHERE raw_path=?1",
            params![old, new],
        )
        .map_err(db)?;
        tx.execute(
            "UPDATE jobs SET target=?2 WHERE target=?1",
            params![old, new],
        )
        .map_err(db)?;
        tx.commit().map_err(db)?;
        Ok(())
    }
}

fn denial_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<psm_core::domain::storage::PhotoDenial> {
    Ok(psm_core::domain::storage::PhotoDenial {
        photo_id: r.get(0)?,
        denied_at: r.get(1)?,
        files_deleted_at: r.get(2)?,
    })
}

impl SqliteStore {
    #[track_caller]
    fn locked(&self) -> Result<super::timing::StoreGuard<'_>> {
        super::timing::StoreGuard::acquire(&self.conn, std::panic::Location::caller())
            .map_err(Error::InvalidData)
    }
}

/// Capture ledger (10E MC-33, P44).
impl SqliteStore {
    fn ledger_insert_exposure(&self, e: &NewExposure) -> Result<i64> {
        let conn = self.locked()?;
        insert_exposure_row(&conn, e)
    }
    fn ledger_exposures(&self, status: Option<ExposureStatus>) -> Result<Vec<Exposure>> {
        let conn = self.locked()?;
        let sql = if status.is_some() {
            "SELECT id,capture_id,exposed_at,initiated,session_id,status,expected_files,created_at,shot_bound,shot_container_id,kind FROM camera_exposures WHERE status=?1 ORDER BY exposed_at,id"
        } else {
            "SELECT id,capture_id,exposed_at,initiated,session_id,status,expected_files,created_at,shot_bound,shot_container_id,kind FROM camera_exposures ORDER BY exposed_at,id"
        };
        let mut stmt = conn.prepare(sql).map_err(db)?;
        stmt.query_map(
            rusqlite::params_from_iter(status.map(ExposureStatus::as_str)),
            exposure_row,
        )
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)
    }
    fn ledger_exposure(&self, id: i64) -> Result<Option<Exposure>> {
        self.locked()?
            .query_row("SELECT id,capture_id,exposed_at,initiated,session_id,status,expected_files,created_at,shot_bound,shot_container_id,kind FROM camera_exposures WHERE id=?1", [id], exposure_row)
            .optional()
            .map_err(db)
    }
    fn ledger_completed_names_since(&self, since_ms: i64) -> Result<Vec<(String, u64, i64)>> {
        let conn = self.locked()?;
        let mut stmt = conn
            .prepare("SELECT camera_filename,size,completed_at FROM camera_deliveries WHERE state='done' AND completed_at>=?1 ORDER BY completed_at,id")
            .map_err(db)?;
        let rows: Vec<(String, i64, i64)> = stmt
            .query_map([since_ms], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?;
        let mut latest: Vec<(String, u64, i64)> = Vec::new();
        for (name, size, at) in rows {
            latest.retain(|(known, _, _)| known != &name);
            latest.push((name, size.max(0) as u64, at));
        }
        Ok(latest)
    }
}
