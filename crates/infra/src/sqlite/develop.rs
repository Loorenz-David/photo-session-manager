use super::store::SqliteStore;
use psm_core::{
    Error, Result,
    domain::develop::{
        Calibration, CameraBaseline, CurvePoint, DevelopResolve, DevelopSource, LanePurpose, Look,
        LookRevision, PhotoDevelop, PinState, RawInfo, RecipeLayers, SessionDevelop,
    },
    ports::develop::DevelopStore,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

fn db(e: rusqlite::Error) -> Error {
    Error::InvalidData(e.to_string())
}
fn encode<T: Serialize + ?Sized>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|e| Error::InvalidData(e.to_string()))
}
fn decode<T: DeserializeOwned>(v: &str) -> Result<T> {
    serde_json::from_str(v).map_err(|e| Error::InvalidData(e.to_string()))
}

impl DevelopStore for SqliteStore {
    fn create_look(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<Look> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            conn.execute("INSERT INTO looks(name,created_at) VALUES (?1,?2)", params![name,at]).map_err(db)?;
            let id = conn.last_insert_rowid();
            conn.execute("INSERT INTO look_revisions(look_id,rev,global,subject,background,matched,created_at) VALUES (?1,1,?2,?3,?4,?5,?6)",
                params![id,encode(&layers.global)?,encode(&layers.subject)?,encode(&layers.background)?,matched.map(encode).transpose()?,at]).map_err(db)?;
            Ok(Look { id, name: name.into(), revision: LookRevision { look_id: id, rev: 1, layers: layers.clone(), matched: matched.map(<[f64]>::to_vec) } })
        })
    }

    fn save_look(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<LookRevision> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM looks WHERE id=?1)", [id], |r| r.get(0)).map_err(db)?;
            if !exists { return Err(Error::NotFound(format!("look {id}"))) }
            let rev: i64 = conn.query_row("SELECT COALESCE(MAX(rev),0)+1 FROM look_revisions WHERE look_id=?1", [id], |r| r.get(0)).map_err(db)?;
            conn.execute("INSERT INTO look_revisions(look_id,rev,global,subject,background,matched,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![id,rev,encode(&layers.global)?,encode(&layers.subject)?,encode(&layers.background)?,matched.map(encode).transpose()?,at]).map_err(db)?;
            Ok(LookRevision { look_id: id, rev, layers: layers.clone(), matched: matched.map(<[f64]>::to_vec) })
        })
    }

    fn rename_look(&self, id: i64, name: &str) -> Result<()> {
        self.research_transaction(|tx| {
            if tx
                .conn()
                .execute("UPDATE looks SET name=?2 WHERE id=?1", params![id, name])
                .map_err(db)?
                == 0
            {
                return Err(Error::NotFound(format!("look {id}")));
            }
            Ok(())
        })
    }

    fn look(&self, id: i64, rev: Option<i64>) -> Result<Option<Look>> {
        self.research_transaction(|tx| {
            let row = tx.conn().query_row(
                "SELECT l.name,r.rev,r.global,r.subject,r.background,r.matched FROM looks l JOIN look_revisions r ON r.look_id=l.id WHERE l.id=?1 AND r.rev=COALESCE(?2,(SELECT MAX(rev) FROM look_revisions WHERE look_id=?1))",
                params![id,rev], |r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,Option<String>>(5)?))
            ).optional().map_err(db)?;
            row.map(|(name,rev,global,subject,background,matched)| Ok(Look {
                id,name,revision: LookRevision { look_id:id,rev,layers:RecipeLayers { global:decode(&global)?,subject:decode(&subject)?,background:decode(&background)? },matched:matched.as_deref().map(decode).transpose()? }
            })).transpose()
        })
    }

    fn put_baseline(&self, baseline: &CameraBaseline, at: i64) -> Result<CameraBaseline> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let rev: i64 = conn.query_row("SELECT COALESCE(MAX(rev),0)+1 FROM camera_baselines WHERE camera_key=?1", [&baseline.camera_key], |r| r.get(0)).map_err(db)?;
            conn.execute("INSERT INTO camera_baselines(camera_key,rev,calibration,tone_curve,chart_edition,delta_e_mean,delta_e_max,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![baseline.camera_key,rev,encode(&baseline.calibration)?,encode(&baseline.tone_curve)?,baseline.chart_edition,baseline.delta_e_mean,baseline.delta_e_max,at]).map_err(db)?;
            let mut out = baseline.clone(); out.rev = rev; Ok(out)
        })
    }

    fn baseline(&self, camera_key: &str, rev: Option<i64>) -> Result<Option<CameraBaseline>> {
        self.research_transaction(|tx| {
            let row = tx.conn().query_row("SELECT rev,calibration,tone_curve,chart_edition,delta_e_mean,delta_e_max FROM camera_baselines WHERE camera_key=?1 AND rev=COALESCE(?2,(SELECT MAX(rev) FROM camera_baselines WHERE camera_key=?1))",params![camera_key,rev],|r| Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,Option<f64>>(4)?,r.get::<_,Option<f64>>(5)?))).optional().map_err(db)?;
            row.map(|(rev,calibration,tone_curve,chart_edition,delta_e_mean,delta_e_max)| Ok(CameraBaseline { camera_key:camera_key.into(),rev,calibration:decode::<Calibration>(&calibration)?,tone_curve:decode::<Vec<CurvePoint>>(&tone_curve)?,chart_edition,delta_e_mean,delta_e_max })).transpose()
        })
    }

    fn set_session_layer(
        &self,
        session_id: i64,
        layers: &RecipeLayers,
        at: i64,
    ) -> Result<SessionDevelop> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let rev: i64 = conn.query_row("SELECT COALESCE(MAX(rev),0)+1 FROM session_develop WHERE session_id=?1",[session_id],|r|r.get(0)).map_err(db)?;
            conn.execute("INSERT INTO session_develop(session_id,rev,overrides,created_at) VALUES (?1,?2,?3,?4)",params![session_id,rev,encode(layers)?,at]).map_err(db)?;
            Ok(SessionDevelop { session_id,rev,overrides:layers.clone() })
        })
    }

    fn session_layer(&self, session_id: i64, rev: Option<i64>) -> Result<Option<SessionDevelop>> {
        self.research_transaction(|tx| {
            let row = tx.conn().query_row("SELECT rev,overrides FROM session_develop WHERE session_id=?1 AND rev=COALESCE(?2,(SELECT MAX(rev) FROM session_develop WHERE session_id=?1))",params![session_id,rev],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).optional().map_err(db)?;
            row.map(|(rev,overrides)| Ok(SessionDevelop {session_id,rev,overrides:decode(&overrides)?})).transpose()
        })
    }

    fn engine_os_build(&self) -> Result<Option<String>> {
        self.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT value FROM settings WHERE key='engine.os_build'",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)
        })
    }

    fn set_engine_os_build(&self, value: &str) -> Result<()> {
        self.research_transaction(|tx| {
            tx.conn()
                .execute(
                    "INSERT INTO settings(key,value) VALUES ('engine.os_build',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                    [value],
                )
                .map_err(db)?;
            Ok(())
        })
    }

    fn enqueue_develop_job(
        &self,
        kind: &str,
        photo_id: i64,
        purpose: LanePurpose,
        generation: i64,
        at: i64,
    ) -> Result<i64> {
        if !matches!(kind, "develop_native" | "analyse_native" | "studio_cleanup") {
            return Err(Error::InvalidData(format!("not a native job kind: {kind}")));
        }
        self.research_transaction(|tx| {
            insert_develop_job(tx.conn(), kind, photo_id, purpose, generation, at)
        })
    }

    fn photo_develop(&self, photo_id: i64) -> Result<Option<PhotoDevelop>> {
        self.research_transaction(|tx| read_row(tx.conn(), photo_id))
    }

    fn photo_develop_or_create(&self, photo_id: i64, at: i64) -> Result<PhotoDevelop> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            if let Some(row) = read_row(conn, photo_id)? {
                return Ok(row);
            }
            let exists: bool = conn
                .query_row("SELECT EXISTS(SELECT 1 FROM photos WHERE id=?1)", [photo_id], |r| r.get(0))
                .map_err(db)?;
            if !exists {
                return Err(Error::NotFound(format!("photo {photo_id}")));
            }
            // R-N2: a confirmed publish run whose frozen main or condition list holds the photo.
            let published: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM publish_items i JOIN publish_runs r ON r.id=i.run_id WHERE i.session_id=(SELECT session_id FROM photos WHERE id=?1) AND r.confirmed_at IS NOT NULL AND (EXISTS(SELECT 1 FROM json_each(COALESCE(i.frozen_main,'[]')) WHERE value=?1) OR EXISTS(SELECT 1 FROM json_each(COALESCE(i.frozen_condition,'[]')) WHERE value=?1)))",
                    [photo_id],
                    |r| r.get(0),
                )
                .map_err(db)?;
            let pin = if published { PinState::Pinned } else { PinState::Following };
            conn.execute(
                "INSERT INTO photo_develop(photo_id,source,pin_state,updated_at) VALUES (?1,'capture_one',?2,?3) ON CONFLICT(photo_id) DO NOTHING",
                params![photo_id, pin.as_str(), at],
            )
            .map_err(db)?;
            read_row(conn, photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))
        })
    }

    fn set_develop_raw_info(&self, photo_id: i64, info: &RawInfo, at: i64) -> Result<()> {
        let info = encode(info)?;
        self.research_transaction(|tx| {
            tx.conn()
                .execute(
                    "UPDATE photo_develop SET raw_info=?2,updated_at=?3 WHERE photo_id=?1",
                    params![photo_id, info, at],
                )
                .map_err(db)?;
            Ok(())
        })
    }

    fn store_develop_resolve(
        &self,
        photo_id: i64,
        resolve: &DevelopResolve,
        queue: bool,
        at: i64,
    ) -> Result<PhotoDevelop> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let row = read_row(conn, photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
            if row.render_key.as_deref() == Some(resolve.render_key.as_str()) {
                return Ok(row);
            }
            conn.execute(
                "UPDATE photo_develop SET baseline_rev=?2,session_rev=?3,engine=?4,resolved_json=?5,resolved_hash=?6,analysis_key=?7,render_key=?8,adjusted_gen=adjusted_gen+1,updated_at=?9 WHERE photo_id=?1",
                params![
                    photo_id,
                    resolve.baseline_rev,
                    resolve.session_rev,
                    resolve.engine,
                    resolve.resolved_json,
                    resolve.resolved_hash,
                    resolve.analysis_key,
                    resolve.render_key,
                    at
                ],
            )
            .map_err(db)?;
            if queue {
                insert_develop_job(
                    conn,
                    "develop_native",
                    photo_id,
                    LanePurpose::Background,
                    row.adjusted_gen + 1,
                    at,
                )?;
            }
            read_row(conn, photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))
        })
    }

    fn commit_native_preview(
        &self,
        photo_id: i64,
        render_key: &str,
        generation: i64,
        preview: &str,
        thumbnail: &str,
        at: i64,
    ) -> Result<Option<(Option<String>, Option<String>)>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let current = conn
                .query_row(
                    "SELECT render_key,preview_path,thumbnail_path FROM photo_develop WHERE photo_id=?1",
                    [photo_id],
                    |r| {
                        Ok((
                            r.get::<_, Option<String>>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                        ))
                    },
                )
                .optional()
                .map_err(db)?;
            let Some((key, old_preview, old_thumbnail)) = current else {
                return Ok(None);
            };
            if key.as_deref() != Some(render_key) {
                return Ok(None);
            }
            conn.execute(
                "UPDATE photo_develop SET preview_path=?2,thumbnail_path=?3,rendered_gen=MAX(rendered_gen,?4),updated_at=?5 WHERE photo_id=?1",
                params![photo_id, preview, thumbnail, generation, at],
            )
            .map_err(db)?;
            Ok(Some((old_preview, old_thumbnail)))
        })
    }

    fn native_preview_rows(&self) -> Result<Vec<(i64, String, Option<String>)>> {
        self.research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(
                    "SELECT d.photo_id,d.preview_path,d.thumbnail_path FROM photo_develop d JOIN photos p ON p.id=d.photo_id WHERE d.preview_path IS NOT NULL AND d.pin_state<>'pinned' AND p.integrity<>'raw_missing' AND p.session_id NOT IN (SELECT s.id FROM sessions s JOIN item_retention r ON r.item_id=s.item_id WHERE r.cleared_at IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM jobs j WHERE j.target=CAST(d.photo_id AS TEXT) AND j.kind='develop_native' AND j.status IN ('queued','running')) ORDER BY d.photo_id",
                )
                .map_err(db)?;
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db)
        })
    }
}

/// A durable native job row (`develop_native`, `analyse_native`, `studio_cleanup`): payload
/// `{photo_id, lane_purpose, gen}`, target the photo id.
pub(super) fn insert_develop_job(
    conn: &Connection,
    kind: &str,
    photo_id: i64,
    purpose: LanePurpose,
    generation: i64,
    at: i64,
) -> Result<i64> {
    let payload = encode(&serde_json::json!({
        "photo_id": photo_id,
        "lane_purpose": purpose,
        "gen": generation,
    }))?;
    conn.execute(
        "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES (?1,?2,?3,'queued',0,?4,?4,?4)",
        params![kind, photo_id.to_string(), payload, at],
    )
    .map_err(db)?;
    Ok(conn.last_insert_rowid())
}

/// PC-1: a new photo row's `photo_develop` row, written in the transaction that creates the
/// photo: `following`, generations 0; `source` = the copied photo's (`copy_of`, MC-ND14 §1) or
/// `capture_one`. A leftover row under a reused photo id is reset to this state.
pub(super) fn insert_photo_develop(
    conn: &Connection,
    photo_id: i64,
    copy_of: Option<i64>,
    at: i64,
) -> Result<()> {
    let source = match copy_of {
        Some(original) => conn
            .query_row(
                "SELECT source FROM photo_develop WHERE photo_id=?1",
                [original],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(db)?
            .unwrap_or_else(|| DevelopSource::CaptureOne.as_str().to_owned()),
        None => DevelopSource::CaptureOne.as_str().to_owned(),
    };
    conn.execute(
        "INSERT INTO photo_develop(photo_id,source,pin_state,updated_at) VALUES (?1,?2,'following',?3) ON CONFLICT(photo_id) DO UPDATE SET source=excluded.source,look_id=NULL,overrides=NULL,by_hand=0,pin_state='following',baseline_rev=NULL,look_rev=NULL,session_rev=NULL,engine=NULL,resolved_json=NULL,resolved_hash=NULL,analysis_key=NULL,adjusted_gen=0,rendered_gen=0,retouch_gen=0,render_key=NULL,preview_path=NULL,thumbnail_path=NULL,raw_info=NULL,updated_at=excluded.updated_at",
        params![photo_id, source, at],
    )
    .map_err(db)?;
    Ok(())
}

fn read_row(conn: &Connection, photo_id: i64) -> Result<Option<PhotoDevelop>> {
    type Raw = (
        String,
        Option<i64>,
        Option<String>,
        bool,
        String,
        [Option<i64>; 3],
        [Option<String>; 4],
        [i64; 3],
        [Option<String>; 4],
        i64,
    );
    let row: Option<Raw> = conn
        .query_row(
            "SELECT source,look_id,overrides,by_hand,pin_state,baseline_rev,look_rev,session_rev,engine,resolved_json,resolved_hash,analysis_key,adjusted_gen,rendered_gen,retouch_gen,render_key,preview_path,thumbnail_path,raw_info,updated_at FROM photo_develop WHERE photo_id=?1",
            [photo_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    [r.get(5)?, r.get(6)?, r.get(7)?],
                    [r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?],
                    [r.get(12)?, r.get(13)?, r.get(14)?],
                    [r.get(15)?, r.get(16)?, r.get(17)?, r.get(18)?],
                    r.get(19)?,
                ))
            },
        )
        .optional()
        .map_err(db)?;
    let Some((
        source,
        look_id,
        overrides,
        by_hand,
        pin_state,
        revs,
        recipe,
        gens,
        files,
        updated_at,
    )) = row
    else {
        return Ok(None);
    };
    let [baseline_rev, look_rev, session_rev] = revs;
    let [engine, resolved_json, resolved_hash, analysis_key] = recipe;
    let [adjusted_gen, rendered_gen, retouch_gen] = gens;
    let [render_key, preview_path, thumbnail_path, raw_info] = files;
    Ok(Some(PhotoDevelop {
        photo_id,
        source: DevelopSource::parse(&source)
            .ok_or_else(|| Error::InvalidData(format!("develop source {source}")))?,
        look_id,
        overrides: overrides
            .as_deref()
            .map(decode)
            .transpose()?
            .unwrap_or_default(),
        by_hand,
        pin_state: PinState::parse(&pin_state)
            .ok_or_else(|| Error::InvalidData(format!("pin state {pin_state}")))?,
        baseline_rev,
        look_rev,
        session_rev,
        engine,
        resolved_json,
        resolved_hash,
        analysis_key,
        adjusted_gen,
        rendered_gen,
        retouch_gen,
        render_key,
        preview_path,
        thumbnail_path,
        raw_info: raw_info.as_deref().map(decode).transpose()?,
        updated_at,
    }))
}
