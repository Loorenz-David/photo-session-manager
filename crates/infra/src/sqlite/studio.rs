//! SC1 (master plan §4.4; book `10M` MC-SR7): the studio's SQL — sets, plates, plate sources and
//! arms; SC3: the set's method order, roller kinds and the photo's marks (`photo_cleanup`); SC4:
//! the photo's switch and decisions (`photo_cleanup`'s decision columns). The functions over a
//! `Connection` are shared by `StudioStore` and by the store's own
//! transactions (the arrival's plate decision, the ledger's exposure, the active-session switch).
use super::store::SqliteStore;
use psm_core::{
    Error, Result,
    domain::develop::LanePurpose,
    domain::studio::{
        ArmEnd, CheckReason, CleanupDecided, CleanupMark, CleanupStatus, ContactShadow,
        DEFAULT_SET_NAME, DEFAULT_THRESHOLD, PhotoCleanup, Plate, PlateArm, PlateId, PlateKind,
        PlateRegistration, RegistrationOutcome, RemovableRole, RollerKind, RollerKindDraft,
        StudioCalibration, StudioSet,
    },
    mechanisms::studio_cleanup::current_plate,
    ports::{store::Store, studio::StudioStore},
    services::studio::PLATE_COPY_JOB,
};
use rusqlite::{Connection, OptionalExtension, params};

fn db(e: rusqlite::Error) -> Error {
    Error::InvalidData(e.to_string())
}

const SET_COLUMNS: &str =
    "id,name,active,rev,created_at,methods,set_region,reference_white,even_background";
const KIND_COLUMNS: &str = "id,set_id,name,role,height_mm,finders,params,threshold,rev";
const PLATE_COLUMNS: &str =
    "id,set_id,shot_key,kind,file,raw_hash,camera_key,focal_mm,captured_at,superseded_by";
const ARM_COLUMNS: &str = "id,set_id,session_id,armed_at,ended_at,ended_by";

fn json_column<T: serde::de::DeserializeOwned>(
    r: &rusqlite::Row<'_>,
    column: usize,
) -> rusqlite::Result<T> {
    let text: String = r.get(column)?;
    serde_json::from_str(&text).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn json_text<T: serde::Serialize + ?Sized>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| Error::InvalidData(e.to_string()))
}

fn set_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<StudioSet> {
    Ok(StudioSet {
        id: r.get(0)?,
        name: r.get(1)?,
        active: r.get::<_, i64>(2)? != 0,
        rev: r.get(3)?,
        created_at: r.get(4)?,
        methods: json_column(r, 5)?,
        set_region: r
            .get::<_, Option<String>>(6)?
            .map(|s| {
                serde_json::from_str(&s).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        6,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })
            })
            .transpose()?,
        reference_white: r
            .get::<_, Option<String>>(7)?
            .map(|s| {
                serde_json::from_str(&s).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        7,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })
            })
            .transpose()?
            .unwrap_or([0.9; 3]),
        even_background: r.get::<_, i64>(8)? != 0,
    })
}

fn kind_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RollerKind> {
    let role: String = r.get(3)?;
    Ok(RollerKind {
        id: r.get(0)?,
        set_id: r.get(1)?,
        name: r.get(2)?,
        role: RemovableRole::parse(&role).ok_or_else(|| bad(3, &role))?,
        height_mm: r.get(4)?,
        finders: json_column(r, 5)?,
        params: json_column(r, 6)?,
        threshold: r.get(7)?,
        rev: r.get(8)?,
    })
}

fn kind_by_id(conn: &Connection, id: i64) -> Result<Option<RollerKind>> {
    conn.query_row(
        &format!("SELECT {KIND_COLUMNS} FROM roller_kinds WHERE id=?1"),
        [id],
        kind_row,
    )
    .optional()
    .map_err(db)
}

/// The photo's `photo_cleanup` row as `(set_id, marks)`, if any.
fn cleanup_row(
    conn: &Connection,
    photo_id: i64,
) -> Result<Option<(Option<i64>, Vec<CleanupMark>)>> {
    conn.query_row(
        "SELECT set_id,marks FROM photo_cleanup WHERE photo_id=?1",
        [photo_id],
        |r| Ok((r.get(0)?, json_column(r, 1)?)),
    )
    .optional()
    .map_err(db)
}

const CLEANUP_COLUMNS: &str = "photo_id,set_id,enabled,marks,decision_key,result_hash,status,reasons,found,methods,plate_id,wide_plate_id,calibration_rev,engine,rev,updated_at,even_override,pinned,pinned_evening";

fn photo_cleanup_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PhotoCleanup> {
    let status: Option<String> = r.get(6)?;
    Ok(PhotoCleanup {
        photo_id: r.get(0)?,
        set_id: r.get(1)?,
        enabled: r.get::<_, i64>(2)? != 0,
        even_override: r.get::<_, Option<i64>>(16)?.map(|v| v != 0),
        marks: json_column(r, 3)?,
        decision_key: r.get(4)?,
        result_hash: r.get(5)?,
        status: status
            .map(|text| CleanupStatus::parse(&text).ok_or_else(|| bad(6, &text)))
            .transpose()?,
        reasons: json_column(r, 7)?,
        found: json_column(r, 8)?,
        methods: json_column(r, 9)?,
        plate_id: r.get(10)?,
        wide_plate_id: r.get(11)?,
        calibration_rev: r.get(12)?,
        engine: r.get(13)?,
        rev: r.get(14)?,
        updated_at: r.get(15)?,
        pinned: r.get::<_, i64>(17)? != 0,
        pinned_evening: r.get::<_, Option<i64>>(18)?.map(|v| v != 0),
    })
}

/// SC4: the photo's whole `photo_cleanup` row, if any (shared with the store's transactions: the
/// develop resolve reads the effective clean-up from it).
pub(super) fn photo_cleanup_of(conn: &Connection, photo_id: i64) -> Result<Option<PhotoCleanup>> {
    conn.query_row(
        &format!("SELECT {CLEANUP_COLUMNS} FROM photo_cleanup WHERE photo_id=?1"),
        [photo_id],
        photo_cleanup_row,
    )
    .optional()
    .map_err(db)
}

// ---- SC6 (book `10M` MC-SR11 §3–§6; projection L3, L4, L6, L19, L20, L22)

/// The causes a person's action gives a `studio_cleanup` job (L8: such a job reaches a pinned
/// photo). A waiting job takes a person's cause over an automatic one, so the action is never
/// absorbed into a job that would skip the photo.
pub const PERSON_CAUSES: [&str; 2] = ["manual", "reclassified"];

/// One durable `studio_cleanup` row for `photo_id` with its `cause` (L20), unless one is already
/// queued (its cause then becomes `cause` when that is a person's). A running row does not count:
/// its decision read the inputs before this change. Returns whether a row was written.
pub(super) fn queue_cleanup_job(
    conn: &Connection,
    photo_id: i64,
    cause: &str,
    at: i64,
) -> Result<bool> {
    let waiting: Option<i64> = conn
        .query_row(
            "SELECT id FROM jobs WHERE kind='studio_cleanup' AND target=?1 AND status='queued' ORDER BY id LIMIT 1",
            [photo_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    let payload = json_text(&serde_json::json!({
        "photo_id": photo_id,
        "lane_purpose": LanePurpose::StudioCleanup,
        "gen": 0,
        "cause": cause,
    }))?;
    if let Some(id) = waiting {
        if PERSON_CAUSES.contains(&cause) {
            conn.execute(
                "UPDATE jobs SET payload=?2,updated_at=?3 WHERE id=?1",
                params![id, payload, at],
            )
            .map_err(db)?;
        }
        return Ok(false);
    }
    conn.execute(
        "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES ('studio_cleanup',?1,?2,'queued',0,?3,?3,?3)",
        params![photo_id.to_string(), payload, at],
    )
    .map_err(db)?;
    Ok(true)
}

/// MC-SR11 §4 (L3, L19): a native photo's row, written in the transaction that makes it native
/// (arrival, a session or photo switched to native): stamped with the active set (none while no
/// set exists, L20 `no_set`), clean-up on, no marks. An existing row is left as it is.
pub(super) fn cleanup_row_for_native(conn: &Connection, photo_id: i64, at: i64) -> Result<()> {
    let set = active_set(conn)?.map(|s| s.id);
    conn.execute(
        "INSERT INTO photo_cleanup(photo_id,set_id,enabled,marks,rev,updated_at) VALUES (?1,?2,1,'[]',0,?3) ON CONFLICT(photo_id) DO NOTHING",
        params![photo_id, set, at],
    )
    .map_err(db)?;
    Ok(())
}

/// L19: a copy's row takes the original's set, switch, evening override and marks, never its
/// pins; its job is queued (`copied`) when the copy is native.
pub(super) fn copy_cleanup_row(conn: &Connection, original: i64, copy: i64, at: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO photo_cleanup(photo_id,set_id,enabled,marks,even_override,rev,updated_at) SELECT ?2,set_id,enabled,marks,even_override,0,?3 FROM photo_cleanup WHERE photo_id=?1 ON CONFLICT(photo_id) DO UPDATE SET set_id=excluded.set_id,enabled=excluded.enabled,marks=excluded.marks,even_override=excluded.even_override,decision_key=NULL,result_hash=NULL,status=NULL,reasons='[]',found='[]',methods='[]',plate_id=NULL,wide_plate_id=NULL,calibration_rev=NULL,engine=NULL,pinned=0,pinned_evening=NULL,rev=0,updated_at=excluded.updated_at",
        params![original, copy, at],
    )
    .map_err(db)?;
    if super::develop::is_native(conn, copy)? {
        cleanup_row_for_native(conn, copy, at)?;
        queue_cleanup_job(conn, copy, "copied", at)?;
    }
    Ok(())
}

/// The person's clean-up inputs written on the photo's row (created when absent); `rev` moves on.
pub(super) fn put_cleanup_inputs(
    conn: &Connection,
    photo_id: i64,
    inputs: &psm_core::domain::studio::CleanupInputs,
    at: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO photo_cleanup(photo_id,set_id,enabled,marks,even_override,rev,updated_at) VALUES (?1,?2,?3,?4,?5,1,?6) ON CONFLICT(photo_id) DO UPDATE SET set_id=excluded.set_id,enabled=excluded.enabled,marks=excluded.marks,even_override=excluded.even_override,rev=rev+1,updated_at=excluded.updated_at",
        params![
            photo_id,
            inputs.set_id,
            i64::from(inputs.enabled),
            json_text(&inputs.marks)?,
            inputs.even_override.map(i64::from),
            at
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// MC-SR11 §6 (L22), inside the confirmation's transaction: a native photo's row is pinned with
/// its effective evening now (its override, else its set's switch; the active set's for a row
/// without one). Its decision key, decision file and plate ids are the row's and stay as they
/// are. A row already pinned is unchanged; a native photo without a row gets one, pinned.
pub(super) fn pin_cleanup(conn: &Connection, photo_id: i64, at: i64) -> Result<()> {
    if !super::develop::is_native(conn, photo_id)? {
        return Ok(());
    }
    cleanup_row_for_native(conn, photo_id, at)?;
    conn.execute(
        "UPDATE photo_cleanup SET pinned=1,pinned_evening=COALESCE(even_override,(SELECT even_background FROM studio_sets WHERE id=photo_cleanup.set_id),(SELECT even_background FROM studio_sets WHERE active=1),0),rev=rev+1,updated_at=?2 WHERE photo_id=?1 AND pinned=0",
        params![photo_id, at],
    )
    .map_err(db)?;
    Ok(())
}

/// MC-SR11 §3, §5 (L4): a `studio_cleanup` job (`cause`) for every following row of set
/// `set_id` — not pinned, clean-up on, its photo native and `main` or `unreviewed` — stamped with
/// that set, or with none while that set is the active one. `without_override`: only the rows
/// whose evening follows the set's switch. Returns how many rows were queued.
pub(super) fn queue_following(
    conn: &Connection,
    set_id: i64,
    cause: &str,
    without_override: bool,
    at: i64,
) -> Result<usize> {
    let mut statement = conn
        .prepare(
            "SELECT c.photo_id FROM photo_cleanup c JOIN photo_develop d ON d.photo_id=c.photo_id JOIN photos p ON p.id=c.photo_id WHERE c.pinned=0 AND c.enabled=1 AND d.source='native' AND p.classification IN ('main','unreviewed') AND (c.set_id=?1 OR (c.set_id IS NULL AND EXISTS(SELECT 1 FROM studio_sets s WHERE s.id=?1 AND s.active=1))) AND (?2=0 OR c.even_override IS NULL) ORDER BY c.photo_id",
        )
        .map_err(db)?;
    let ids: Vec<i64> = statement
        .query_map(params![set_id, i64::from(without_override)], |r| r.get(0))
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)?;
    drop(statement);
    for id in &ids {
        queue_cleanup_job(conn, *id, cause, at)?;
    }
    Ok(ids.len())
}

/// L10: `(RAW path, decision key)` of every row with decisions (pinned rows and every row's
/// current key): their decision files are never storage candidates.
pub(super) fn decision_keys(conn: &Connection) -> Result<Vec<(String, String)>> {
    let mut statement = conn
        .prepare("SELECT p.raw_path,c.decision_key FROM photo_cleanup c JOIN photos p ON p.id=c.photo_id WHERE c.decision_key IS NOT NULL ORDER BY c.photo_id")
        .map_err(db)?;
    statement
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)
}

fn marks_write(conn: &Connection, photo_id: i64, marks: &[CleanupMark]) -> Result<()> {
    conn.execute(
        "UPDATE photo_cleanup SET marks=?2,rev=rev+1 WHERE photo_id=?1",
        params![photo_id, json_text(&marks)?],
    )
    .map_err(db)?;
    Ok(())
}

fn bad(column: usize, text: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column,
        rusqlite::types::Type::Text,
        format!("unknown value {text}").into(),
    )
}

fn plate_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Plate> {
    let kind: String = r.get(3)?;
    Ok(Plate {
        id: r.get(0)?,
        set_id: r.get(1)?,
        shot_key: r.get(2)?,
        kind: PlateKind::parse(&kind).ok_or_else(|| bad(3, &kind))?,
        file: r.get(4)?,
        raw_hash: r.get(5)?,
        camera_key: r.get(6)?,
        focal_mm: r.get(7)?,
        captured_at: r.get(8)?,
        superseded_by: r.get(9)?,
    })
}

fn arm_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PlateArm> {
    let ended_by: Option<String> = r.get(5)?;
    Ok(PlateArm {
        id: r.get(0)?,
        set_id: r.get(1)?,
        session_id: r.get(2)?,
        armed_at: r.get(3)?,
        ended_at: r.get(4)?,
        ended_by: ended_by
            .map(|text| ArmEnd::parse(&text).ok_or_else(|| bad(5, &text)))
            .transpose()?,
    })
}

pub(super) fn set_by_id(conn: &Connection, id: i64) -> Result<Option<StudioSet>> {
    conn.query_row(
        &format!("SELECT {SET_COLUMNS} FROM studio_sets WHERE id=?1"),
        [id],
        set_row,
    )
    .optional()
    .map_err(db)
}

/// The active set, if one exists (nothing is created).
pub(super) fn active_set(conn: &Connection) -> Result<Option<StudioSet>> {
    conn.query_row(
        &format!("SELECT {SET_COLUMNS} FROM studio_sets WHERE active=1"),
        [],
        set_row,
    )
    .optional()
    .map_err(db)
}

/// The active set; "Studio" is created active the first time none exists.
pub(super) fn active_set_or_create(conn: &Connection, now: i64) -> Result<StudioSet> {
    if let Some(set) = active_set(conn)? {
        return Ok(set);
    }
    conn.execute(
        "INSERT INTO studio_sets(name,active,rev,created_at) VALUES (?1,1,1,?2)",
        params![DEFAULT_SET_NAME, now],
    )
    .map_err(db)?;
    set_by_id(conn, conn.last_insert_rowid())?
        .ok_or_else(|| Error::InvalidData("studio set not written".into()))
}

pub(super) fn plates_of(conn: &Connection, set_id: i64) -> Result<Vec<Plate>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {PLATE_COLUMNS} FROM plates WHERE set_id=?1 ORDER BY id"
        ))
        .map_err(db)?;
    stmt.query_map([set_id], plate_row)
        .map_err(db)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db)
}

fn plate_by_id(conn: &Connection, id: PlateId) -> Result<Option<Plate>> {
    conn.query_row(
        &format!("SELECT {PLATE_COLUMNS} FROM plates WHERE id=?1"),
        [id],
        plate_row,
    )
    .optional()
    .map_err(db)
}

/// MC-SR7 §5: the active set's current wide plate (no set is created).
pub(super) fn active_wide_plate(conn: &Connection) -> Result<Option<Plate>> {
    let Some(set) = active_set(conn)? else {
        return Ok(None);
    };
    let plates = plates_of(conn, set.id)?;
    Ok(current_plate(&plates).and_then(|id| plates.into_iter().find(|p| p.id == id)))
}

/// The arm whose row is not ended (`ended_at` NULL), newest first.
pub(super) fn open_arm(conn: &Connection) -> Result<Option<PlateArm>> {
    conn.query_row(
        &format!(
            "SELECT {ARM_COLUMNS} FROM plate_arms WHERE ended_at IS NULL ORDER BY id DESC LIMIT 1"
        ),
        [],
        arm_row,
    )
    .optional()
    .map_err(db)
}

pub(super) fn end_arm(conn: &Connection, id: i64, by: ArmEnd, at: i64) -> Result<()> {
    conn.execute(
        "UPDATE plate_arms SET ended_at=?2,ended_by=?3 WHERE id=?1 AND ended_at IS NULL",
        params![id, at, by.as_str()],
    )
    .map_err(db)?;
    Ok(())
}

/// MC-SR7 §1 (projection L3): the active session became `session_id`: an open arm pressed in
/// another session ends `session`.
pub(super) fn end_arms_of_other_sessions(
    conn: &Connection,
    session_id: Option<i64>,
    at: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE plate_arms SET ended_at=?2,ended_by='session' WHERE ended_at IS NULL AND session_id IS NOT ?1",
        params![session_id, at],
    )
    .map_err(db)?;
    Ok(())
}

/// The plate a canonical RAW path was recorded as (`plate_sources`), if any.
pub(super) fn plate_of_path(conn: &Connection, path: &str) -> Result<Option<PlateId>> {
    conn.query_row(
        "SELECT plate_id FROM plate_sources WHERE path=?1",
        [path],
        |r| r.get(0),
    )
    .optional()
    .map_err(db)
}

/// The app's copy of a plate, relative to the data folder: `plates/<set_id>/<plate_id>.<ext>`
/// (`ext` lower-cased; projection L18 (b)).
pub fn plate_file(set_id: i64, plate_id: PlateId, raw_path: &str) -> String {
    let ext = std::path::Path::new(raw_path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ext.is_empty() {
        format!("plates/{set_id}/{plate_id}")
    } else {
        format!("plates/{set_id}/{plate_id}.{ext}")
    }
}

/// MC-SR7 §4–§5, inside the arrival's transaction: the wide plate of `set_id` from the RAW at
/// `path` (kind `wide`, `shot_key` NULL), the set's previous wide plates superseded by it, its
/// `plate_sources` row and its durable `plate_copy` job. Returns the plate's id.
pub(super) fn insert_wide_plate(
    conn: &Connection,
    set_id: i64,
    path: &str,
    raw_hash: &str,
    captured_at: i64,
    now: i64,
) -> Result<PlateId> {
    conn.execute(
        "INSERT INTO plates(set_id,shot_key,kind,file,raw_hash,captured_at) VALUES (?1,NULL,'wide','',?2,?3)",
        params![set_id, raw_hash, captured_at],
    )
    .map_err(db)?;
    let id = conn.last_insert_rowid();
    conn.execute(
        "UPDATE plates SET file=?2 WHERE id=?1",
        params![id, plate_file(set_id, id, path)],
    )
    .map_err(db)?;
    conn.execute(
        "UPDATE plates SET superseded_by=?1 WHERE set_id=?2 AND kind='wide' AND superseded_by IS NULL AND id<>?1",
        params![id, set_id],
    )
    .map_err(db)?;
    conn.execute(
        "INSERT INTO plate_sources(path,raw_hash,plate_id) VALUES (?1,?2,?3)",
        params![path, raw_hash, id],
    )
    .map_err(db)?;
    conn.execute(
        "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES (?1,?2,'{}','queued',0,?3,?3,?3)",
        params![PLATE_COPY_JOB, id.to_string(), now],
    )
    .map_err(db)?;
    Ok(id)
}

pub(super) fn put_registration_in(conn: &Connection, row: &PlateRegistration) -> Result<()> {
    let (outcome, h, rms) = match &row.outcome {
        RegistrationOutcome::Registered { h, rms } => (
            "registered",
            Some(serde_json::to_string(h).map_err(|e| Error::InvalidData(e.to_string()))?),
            Some(*rms),
        ),
        RegistrationOutcome::Stale => ("stale", None, None),
        RegistrationOutcome::Unregistrable => ("unregistrable", None, None),
    };
    conn.execute(
                "INSERT INTO plate_registrations(photo_id,plate_id,key,outcome,h,rms,inliers,matches,at,plate_w,plate_h,photo_w,photo_h) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13) ON CONFLICT(photo_id,plate_id) DO UPDATE SET key=excluded.key,outcome=excluded.outcome,h=excluded.h,rms=excluded.rms,inliers=excluded.inliers,matches=excluded.matches,at=excluded.at,plate_w=excluded.plate_w,plate_h=excluded.plate_h,photo_w=excluded.photo_w,photo_h=excluded.photo_h",
                params![row.photo_id, row.plate_id, row.key, outcome, h, rms, row.inliers as i64, row.matches as i64, row.at, row.extents.map(|e| e.plate_w), row.extents.map(|e| e.plate_h), row.extents.map(|e| e.photo_w), row.extents.map(|e| e.photo_h)]
            ).map_err(db)?;
    Ok(())
}

impl StudioStore for SqliteStore {
    fn studio_sets(&self) -> Result<Vec<StudioSet>> {
        self.research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(&format!(
                    "SELECT {SET_COLUMNS} FROM studio_sets ORDER BY id"
                ))
                .map_err(db)?;
            stmt.query_map([], set_row)
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)
        })
    }

    fn studio_active_set(&self, now: i64) -> Result<StudioSet> {
        self.research_transaction(|tx| active_set_or_create(tx.conn(), now))
    }

    fn studio_set_name(&self, id: i64, name: &str) -> Result<StudioSet> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::InvalidValue("a set needs a name".into()));
        }
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute(
                    "UPDATE studio_sets SET name=?2,rev=rev+1 WHERE id=?1",
                    params![id, name],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("studio set {id}")));
            }
            set_by_id(tx.conn(), id)?.ok_or_else(|| Error::NotFound(format!("studio set {id}")))
        })
    }

    fn studio_set_active(&self, id: i64) -> Result<StudioSet> {
        self.research_transaction(|tx| {
            if set_by_id(tx.conn(), id)?.is_none() {
                return Err(Error::NotFound(format!("studio set {id}")));
            }
            tx.conn()
                .execute(
                    "UPDATE studio_sets SET active=0 WHERE active=1 AND id<>?1",
                    [id],
                )
                .map_err(db)?;
            tx.conn()
                .execute("UPDATE studio_sets SET active=1 WHERE id=?1", [id])
                .map_err(db)?;
            set_by_id(tx.conn(), id)?.ok_or_else(|| Error::NotFound(format!("studio set {id}")))
        })
    }

    fn studio_set_even_background(&self, id: i64, on: bool) -> Result<StudioSet> {
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute(
                    "UPDATE studio_sets SET even_background=?2 WHERE id=?1",
                    params![id, i64::from(on)],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("studio set {id}")));
            }
            set_by_id(tx.conn(), id)?.ok_or_else(|| Error::NotFound(format!("studio set {id}")))
        })
    }

    fn studio_set_reference_white(&self, id: i64, value: [f64; 3]) -> Result<StudioSet> {
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute(
                    "UPDATE studio_sets SET reference_white=?2,rev=rev+1 WHERE id=?1",
                    params![id, json_text(&value)?],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("studio set {id}")));
            }
            set_by_id(tx.conn(), id)?.ok_or_else(|| Error::NotFound(format!("studio set {id}")))
        })
    }

    fn studio_set_outline(&self, id: i64, points: Option<&[[f64; 2]]>) -> Result<StudioSet> {
        self.research_transaction(|tx| {
            let current = set_by_id(tx.conn(), id)?
                .ok_or_else(|| Error::NotFound(format!("studio set {id}")))?;
            if current.set_region.as_deref() == points {
                return Ok(current);
            }
            let changed = tx
                .conn()
                .execute(
                    "UPDATE studio_sets SET set_region=?2,rev=rev+1 WHERE id=?1",
                    params![id, points.map(json_text).transpose()?],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("studio set {id}")));
            }
            set_by_id(tx.conn(), id)?.ok_or_else(|| Error::NotFound(format!("studio set {id}")))
        })
    }

    fn cleanup_set_evening(&self, photo_id: i64, on: Option<bool>, at: i64) -> Result<()> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let changed = conn
                .execute(
                    "UPDATE photo_cleanup SET even_override=?2,rev=rev+1 WHERE photo_id=?1",
                    params![photo_id, on.map(i64::from)],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("clean-up row of photo {photo_id}")));
            }
            queue_cleanup_job(conn, photo_id, "manual", at)?;
            Ok(())
        })
    }

    fn plate_arm_open(&self) -> Result<Option<PlateArm>> {
        self.research_transaction(|tx| open_arm(tx.conn()))
    }

    fn plate_arm(&self, set_id: i64, session_id: i64, now: i64) -> Result<PlateArm> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            if let Some(previous) = open_arm(conn)? {
                let by = if now - previous.armed_at
                    >= psm_core::mechanisms::studio_cleanup::PLATE_ARM_MS
                {
                    ArmEnd::Expired
                } else {
                    ArmEnd::Cancel
                };
                conn.execute(
                    "UPDATE plate_arms SET ended_at=?1,ended_by=?2 WHERE ended_at IS NULL",
                    params![now, by.as_str()],
                )
                .map_err(db)?;
            }
            conn.execute(
                "INSERT INTO plate_arms(set_id,session_id,armed_at) VALUES (?1,?2,?3)",
                params![set_id, session_id, now],
            )
            .map_err(db)?;
            open_arm(conn)?.ok_or_else(|| Error::InvalidData("arm not written".into()))
        })
    }

    fn plate_arm_end(&self, by: ArmEnd, now: i64) -> Result<Option<PlateArm>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let Some(arm) = open_arm(conn)? else {
                return Ok(None);
            };
            end_arm(conn, arm.id, by, now)?;
            Ok(Some(PlateArm {
                ended_at: Some(now),
                ended_by: Some(by),
                ..arm
            }))
        })
    }

    fn plates(&self, set_id: i64) -> Result<Vec<Plate>> {
        self.research_transaction(|tx| plates_of(tx.conn(), set_id))
    }

    fn plate(&self, id: PlateId) -> Result<Option<Plate>> {
        self.research_transaction(|tx| plate_by_id(tx.conn(), id))
    }

    fn plate_source(&self, id: PlateId) -> Result<Option<String>> {
        self.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT path FROM plate_sources WHERE plate_id=?1 ORDER BY path LIMIT 1",
                    [id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)
        })
    }

    fn set_plate_camera(
        &self,
        id: PlateId,
        camera_key: Option<&str>,
        focal_mm: Option<f64>,
    ) -> Result<()> {
        self.research_transaction(|tx| {
            tx.conn()
                .execute(
                    "UPDATE plates SET camera_key=?2,focal_mm=?3 WHERE id=?1",
                    params![id, camera_key, focal_mm],
                )
                .map_err(db)?;
            Ok(())
        })
    }

    fn registration(&self, photo_id: i64, plate_id: PlateId) -> Result<Option<PlateRegistration>> {
        self.research_transaction(|tx| {
            tx.conn().query_row(
                "SELECT key,outcome,h,rms,inliers,matches,at,plate_w,plate_h,photo_w,photo_h FROM plate_registrations WHERE photo_id=?1 AND plate_id=?2",
                params![photo_id, plate_id], |r| {
                    let outcome: String = r.get(1)?;
                    let h: Option<String> = r.get(2)?;
                    let rms: Option<f64> = r.get(3)?;
                    let outcome = match outcome.as_str() {
                        "registered" => RegistrationOutcome::Registered {
                            h: serde_json::from_str(h.as_deref().unwrap_or("null")).map_err(|e| rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(e)))?,
                            rms: rms.unwrap_or(f64::INFINITY),
                        },
                        "stale" => RegistrationOutcome::Stale,
                        "unregistrable" => RegistrationOutcome::Unregistrable,
                        _ => return Err(bad(1, &outcome)),
                    };
                    let sizes: [Option<u32>; 4] = [r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?];
                    let extents = match sizes {
                        [Some(plate_w), Some(plate_h), Some(photo_w), Some(photo_h)] => Some(psm_core::domain::studio::RegistrationExtents {plate_w, plate_h, photo_w, photo_h}),
                        _ => None,
                    };
                    Ok(PlateRegistration { photo_id, plate_id, key: r.get(0)?, outcome,
                        inliers: r.get::<_, i64>(4)? as usize, matches: r.get::<_, i64>(5)? as usize, at: r.get(6)?, extents })
                }
            ).optional().map_err(db)
        })
    }

    fn put_registration(&self, row: &PlateRegistration) -> Result<()> {
        Store::transaction(self, &mut |tx| {
            tx.plate_registration_write(row)?;
            psm_core::services::composition::check_allowance(tx, row.photo_id)?;
            Ok(())
        })
    }

    fn roller_kinds(&self, set_id: i64) -> Result<Vec<RollerKind>> {
        self.research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(&format!(
                    "SELECT {KIND_COLUMNS} FROM roller_kinds WHERE set_id=?1 ORDER BY id"
                ))
                .map_err(db)?;
            stmt.query_map([set_id], kind_row)
                .map_err(db)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db)
        })
    }

    fn roller_kind(&self, id: i64) -> Result<Option<RollerKind>> {
        self.research_transaction(|tx| kind_by_id(tx.conn(), id))
    }

    fn roller_kind_insert(&self, set_id: i64, draft: &RollerKindDraft) -> Result<RollerKind> {
        let (finders, params) = (json_text(&draft.finders)?, json_text(&draft.params)?);
        self.research_transaction(|tx| {
            let conn = tx.conn();
            if set_by_id(conn, set_id)?.is_none() {
                return Err(Error::NotFound(format!("studio set {set_id}")));
            }
            conn.execute(
                "INSERT INTO roller_kinds(set_id,name,role,height_mm,finders,params,threshold,rev) VALUES (?1,?2,'roller',?3,?4,?5,?6,1)",
                params![set_id, draft.name, draft.height_mm, finders, params, draft.threshold.unwrap_or(DEFAULT_THRESHOLD)],
            )
            .map_err(db)?;
            kind_by_id(conn, conn.last_insert_rowid())?
                .ok_or_else(|| Error::InvalidData("roller kind not written".into()))
        })
    }

    fn roller_kind_update(&self, id: i64, draft: &RollerKindDraft) -> Result<RollerKind> {
        let (finders, params) = (json_text(&draft.finders)?, json_text(&draft.params)?);
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let changed = conn
                .execute(
                    "UPDATE roller_kinds SET name=?2,height_mm=?3,finders=?4,params=?5,threshold=COALESCE(?6,threshold),rev=rev+1 WHERE id=?1",
                    params![id, draft.name, draft.height_mm, finders, params, draft.threshold],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("roller kind {id}")));
            }
            kind_by_id(conn, id)?.ok_or_else(|| Error::NotFound(format!("roller kind {id}")))
        })
    }

    fn roller_kind_delete(&self, id: i64) -> Result<()> {
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute("DELETE FROM roller_kinds WHERE id=?1", [id])
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("roller kind {id}")));
            }
            Ok(())
        })
    }

    fn studio_set_methods(&self, set_id: i64, order: &[String]) -> Result<StudioSet> {
        let order = json_text(&order)?;
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute(
                    "UPDATE studio_sets SET methods=?2,rev=rev+1 WHERE id=?1",
                    params![set_id, order],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("studio set {set_id}")));
            }
            set_by_id(tx.conn(), set_id)?
                .ok_or_else(|| Error::NotFound(format!("studio set {set_id}")))
        })
    }

    fn cleanup_marks(&self, photo_id: i64) -> Result<Vec<CleanupMark>> {
        self.research_transaction(|tx| {
            Ok(cleanup_row(tx.conn(), photo_id)?
                .map(|(_, marks)| marks)
                .unwrap_or_default())
        })
    }

    fn cleanup_mark_add(
        &self,
        photo_id: i64,
        set_id: i64,
        mark: &CleanupMark,
    ) -> Result<Vec<CleanupMark>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let mut marks = match cleanup_row(conn, photo_id)? {
                Some((_, marks)) => marks,
                None => {
                    conn.execute(
                        "INSERT INTO photo_cleanup(photo_id,set_id,enabled,marks,rev) VALUES (?1,?2,1,'[]',0)",
                        params![photo_id, set_id],
                    )
                    .map_err(db)?;
                    Vec::new()
                }
            };
            marks.push(*mark);
            marks_write(conn, photo_id, &marks)?;
            Ok(marks)
        })
    }

    fn cleanup_mark_remove(&self, photo_id: i64, index: usize) -> Result<Vec<CleanupMark>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let mut marks = cleanup_row(conn, photo_id)?
                .map(|(_, marks)| marks)
                .unwrap_or_default();
            if index >= marks.len() {
                return Err(Error::NotFound(format!("mark {index} of photo {photo_id}")));
            }
            marks.remove(index);
            marks_write(conn, photo_id, &marks)?;
            Ok(marks)
        })
    }

    fn cleanup_set_of(&self, photo_id: i64) -> Result<Option<i64>> {
        self.research_transaction(|tx| {
            Ok(cleanup_row(tx.conn(), photo_id)?.and_then(|(set, _)| set))
        })
    }

    fn photo_cleanup(&self, photo_id: i64) -> Result<Option<PhotoCleanup>> {
        self.research_transaction(|tx| photo_cleanup_of(tx.conn(), photo_id))
    }

    fn cleanup_enable(&self, photo_id: i64, set_id: i64, on: bool, at: i64) -> Result<()> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            conn.execute(
                "INSERT INTO photo_cleanup(photo_id,set_id,enabled,marks,rev) VALUES (?1,?2,?3,'[]',1) ON CONFLICT(photo_id) DO UPDATE SET enabled=excluded.enabled,rev=rev+1",
                params![photo_id, set_id, i64::from(on)],
            )
            .map_err(db)?;
            if on {
                queue_cleanup_job(conn, photo_id, "manual", at)?;
            }
            Ok(())
        })
    }

    fn cleanup_decided(&self, photo_id: i64, decided: &CleanupDecided, at: i64) -> Result<()> {
        let (reasons, found, methods) = (
            json_text(&decided.reasons)?,
            json_text(&decided.found)?,
            json_text(&decided.methods)?,
        );
        self.research_transaction(|tx| {
            let changed = tx
                .conn()
                .execute(
                    "UPDATE photo_cleanup SET decision_key=?2,result_hash=?3,status=?4,reasons=?5,found=?6,methods=?7,plate_id=?8,wide_plate_id=?9,calibration_rev=?10,engine=?11,updated_at=?12,rev=rev+1 WHERE photo_id=?1",
                    params![
                        photo_id,
                        decided.decision_key,
                        decided.result_hash,
                        decided.status.as_str(),
                        reasons,
                        found,
                        methods,
                        decided.plate_id,
                        decided.wide_plate_id,
                        decided.calibration_rev,
                        decided.engine,
                        at
                    ],
                )
                .map_err(db)?;
            if changed == 0 {
                return Err(Error::NotFound(format!("clean-up row of photo {photo_id}")));
            }
            Ok(())
        })
    }

    fn cleanup_audit_failed(&self, photo_id: i64, at: i64) -> Result<()> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let row = photo_cleanup_of(conn, photo_id)?
                .ok_or_else(|| Error::NotFound(format!("clean-up row of photo {photo_id}")))?;
            let mut reasons = row.reasons;
            if !reasons.contains(&CheckReason::OutsideZone) {
                reasons.push(CheckReason::OutsideZone);
                reasons.sort();
            }
            conn.execute(
                "UPDATE photo_cleanup SET status='check',reasons=?2,updated_at=?3,rev=rev+1 WHERE photo_id=?1",
                params![photo_id, json_text(&reasons)?, at],
            )
            .map_err(db)?;
            Ok(())
        })
    }

    fn queue_following_cleanup(
        &self,
        set_id: i64,
        cause: &str,
        without_override: bool,
        at: i64,
    ) -> Result<usize> {
        self.research_transaction(|tx| {
            queue_following(tx.conn(), set_id, cause, without_override, at)
        })
    }

    fn queue_following_registrations(&self, plate_id: PlateId, at: i64) -> Result<()> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let plate = plate_by_id(conn, plate_id)?
                .ok_or_else(|| Error::NotFound(format!("plate {plate_id}")))?;
            // SC6 (L4): the following rows of the plate's set (not pinned), whatever their
            // develop pin state.
            queue_following(conn, plate.set_id, "set_changed", false, at)?;
            Ok(())
        })
    }

    fn studio_calibration_add(
        &self,
        set_id: i64,
        contact_shadow: &ContactShadow,
    ) -> Result<StudioCalibration> {
        let text = json_text(contact_shadow)?;
        self.research_transaction(|tx| {
            let conn = tx.conn();
            set_by_id(conn, set_id)?
                .ok_or_else(|| Error::NotFound(format!("studio set {set_id}")))?;
            let rev: i64 = conn
                .query_row(
                    "SELECT COALESCE(MAX(rev),0)+1 FROM studio_calibration WHERE set_id=?1",
                    [set_id],
                    |r| r.get(0),
                )
                .map_err(db)?;
            conn.execute(
                "INSERT INTO studio_calibration(set_id,rev,contact_shadow) VALUES(?1,?2,?3)",
                params![set_id, rev, text],
            )
            .map_err(db)?;
            Ok(StudioCalibration {
                set_id,
                rev,
                contact_shadow: contact_shadow.clone(),
            })
        })
    }

    fn studio_calibration(
        &self,
        set_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<StudioCalibration>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let row = |r: &rusqlite::Row<'_>| {
                Ok(StudioCalibration {
                    set_id,
                    rev: r.get(0)?,
                    contact_shadow: json_column(r, 1)?,
                })
            };
            match rev {
                Some(rev) => conn
                    .query_row(
                        "SELECT rev,contact_shadow FROM studio_calibration WHERE set_id=?1 AND rev=?2",
                        params![set_id, rev],
                        row,
                    )
                    .optional(),
                None => conn
                    .query_row(
                        "SELECT rev,contact_shadow FROM studio_calibration WHERE set_id=?1 ORDER BY rev DESC LIMIT 1",
                        [set_id],
                        row,
                    )
                    .optional(),
            }
            .map_err(db)
        })
    }
}
