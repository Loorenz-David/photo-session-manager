use super::store::SqliteStore;
use psm_core::{
    Error, Result,
    domain::develop::{
        Calibration, CameraBaseline, CurvePoint, LanePurpose, Look, LookRevision, RecipeLayers,
        SessionDevelop,
    },
    ports::develop::DevelopStore,
};
use rusqlite::{OptionalExtension, params};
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
        let payload = encode(&serde_json::json!({
            "photo_id": photo_id,
            "lane_purpose": purpose,
            "gen": generation,
        }))?;
        self.research_transaction(|tx| {
            tx.conn()
                .execute(
                    "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES (?1,?2,?3,'queued',0,?4,?4,?4)",
                    params![kind, photo_id.to_string(), payload, at],
                )
                .map_err(db)?;
            Ok(tx.conn().last_insert_rowid())
        })
    }
}
