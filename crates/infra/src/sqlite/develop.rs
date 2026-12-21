use super::store::SqliteStore;
use psm_core::{
    Error, Result,
    domain::develop::{
        Calibration, CameraBaseline, CurvePoint, DevelopMeasure, DevelopResolve, DevelopSource,
        DevelopState, LanePurpose, Look, LookId, LookRevision, PhotoDevelop, PinState, Pins,
        RawInfo, RecipeLayers, SessionDevelop,
    },
    mechanisms::develop::Bumps,
    ports::develop::{DevelopScope, DevelopStore, LookRecord, LookUsage, MatchFit},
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
    fn record_develop_measure(&self, measure: &DevelopMeasure) -> Result<()> {
        self.research_transaction(|tx| {
            tx.conn().execute("INSERT INTO develop_measures(kind,ms,at) VALUES (?1,?2,?3)", params![measure.kind, measure.ms, measure.at]).map_err(db)?;
            // The newest 5 000 of each kind: interactive renders never push a failure or an
            // arrival out of M-ND1 (PC-9 "since the first one").
            tx.conn().execute("DELETE FROM develop_measures WHERE id IN (SELECT id FROM develop_measures WHERE kind=?1 ORDER BY at DESC,id DESC LIMIT -1 OFFSET 5000)", [&measure.kind]).map_err(db)?;
            Ok(())
        })
    }

    fn develop_measures(&self) -> Result<Vec<DevelopMeasure>> {
        self.research_transaction(|tx| {
            let mut query = tx
                .conn()
                .prepare("SELECT kind,ms,at FROM develop_measures ORDER BY id")
                .map_err(db)?;
            query
                .query_map([], |r| {
                    Ok(DevelopMeasure {
                        kind: r.get(0)?,
                        ms: r.get(1)?,
                        at: r.get(2)?,
                    })
                })
                .map_err(db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db)
        })
    }

    fn look_approval(&self) -> Result<Option<i64>> {
        self.research_transaction(|tx| {
            let value: Option<String> = tx
                .conn()
                .query_row(
                    "SELECT value FROM settings WHERE key='development.look_approved_at'",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)?;
            value
                .map(|s| {
                    s.parse()
                        .map_err(|e| Error::InvalidData(format!("look approval: {e}")))
                })
                .transpose()
        })
    }

    fn set_look_approval(&self, at: Option<i64>) -> Result<()> {
        self.research_transaction(|tx| {
            match at {
                Some(at) => { tx.conn().execute("INSERT INTO settings(key,value) VALUES ('development.look_approved_at',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [at.to_string()]).map_err(db)?; }
                None => { tx.conn().execute("DELETE FROM settings WHERE key='development.look_approved_at'", []).map_err(db)?; }
            }
            Ok(())
        })
    }

    fn newest_native_camera(&self) -> Result<Option<String>> {
        self.research_transaction(|tx| {
            // Newest photo first along photo_develop's primary key (= photos.id, given in creation
            // order); the walk stops at the first row with RAW facts.
            let info: Option<String> = tx.conn().query_row("SELECT raw_info FROM photo_develop WHERE raw_info IS NOT NULL ORDER BY photo_id DESC LIMIT 1", [], |r| r.get(0)).optional().map_err(db)?;
            info.map(|json| { let info: RawInfo = decode(&json)?; Ok(psm_core::mechanisms::develop::camera_key(info.make.as_deref(), info.model.as_deref())) }).transpose()
        })
    }

    fn redevelop_frame(&self, photo_id: i64, raw_decoder: &str, at: i64) -> Result<bool> {
        use psm_core::{
            domain::composition::{FrameSource, Origin},
            mechanisms::composition::{default_rect, turned_frame},
            ports::store::Store,
        };
        let current = self.composition(photo_id)?;
        let Some(fingerprint) = current.fingerprint.as_ref() else {
            return Ok(false);
        };
        if fingerprint.source != FrameSource::Native
            || fingerprint
                .native
                .as_ref()
                .is_none_or(|n| n.raw_decoder == raw_decoder)
        {
            return Ok(false);
        }
        let mut native = fingerprint.native.clone().unwrap();
        native.raw_decoder = raw_decoder.into();
        let geometry = encode(&native)?;
        self.research_transaction(|tx| {
            match current.origin {
                Origin::Default => {
                    let rect = default_rect(current.kind, current.shape, current.orientation, turned_frame(fingerprint.frame, current.quarter_turns));
                    tx.conn().execute("UPDATE compositions SET x=?1,y=?2,w=?3,h=?4,geometry=?5,state='ok',review_reason=NULL,updated_at=?6 WHERE photo_id=?7", params![rect.x,rect.y,rect.w,rect.h,geometry,at,photo_id]).map_err(db)?;
                }
                Origin::User => {
                    tx.conn().execute("UPDATE compositions SET geometry=?1,state='needs_review',review_reason='geometry',updated_at=?2 WHERE photo_id=?3", params![geometry,at,photo_id]).map_err(db)?;
                }
            }
            Ok(())
        })?;
        Ok(true)
    }
    fn create_look(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<Look> {
        self.create_look_fitted(name, layers, matched, None, at)
    }

    fn save_look(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<LookRevision> {
        self.save_look_fitted(id, layers, matched, None, at)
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
        self.research_transaction(|tx| look_read(tx.conn(), id, rev))
    }

    fn put_baseline(&self, baseline: &CameraBaseline, at: i64) -> Result<CameraBaseline> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let rev: i64 = conn.query_row("SELECT COALESCE(MAX(rev),0)+1 FROM camera_baselines WHERE camera_key=?1", [&baseline.camera_key], |r| r.get(0)).map_err(db)?;
            conn.execute("INSERT INTO camera_baselines(camera_key,rev,calibration,tone_curve,chart_edition,delta_e_mean,delta_e_max,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![baseline.camera_key,rev,encode(&baseline.calibration)?,encode(&baseline.tone_curve)?,baseline.chart_edition,baseline.delta_e_mean,baseline.delta_e_max,at]).map_err(db)?;
            let mut out = baseline.clone(); out.rev = rev; out.created_at = Some(at); Ok(out)
        })
    }

    fn baseline(&self, camera_key: &str, rev: Option<i64>) -> Result<Option<CameraBaseline>> {
        self.research_transaction(|tx| baseline_read(tx.conn(), camera_key, rev))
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
        self.research_transaction(|tx| session_layer_read(tx.conn(), session_id, rev))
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
                if row.analysis_key.is_none() {
                    insert_develop_job(
                        conn,
                        "analyse_native",
                        photo_id,
                        LanePurpose::Background,
                        row.adjusted_gen + 1,
                        at,
                    )?;
                }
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

    fn set_new_photo_look(&self, look: Option<LookId>) {
        self.set_new_photo_look_value(look);
    }

    fn develop_rows_in(
        &self,
        scope: DevelopScope,
        states: &[PinState],
    ) -> Result<Vec<(i64, Option<RawInfo>)>> {
        let states = encode(&states.iter().map(|s| s.as_str()).collect::<Vec<_>>())?;
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let mut rows: Vec<(i64, Option<String>)> = match scope {
                DevelopScope::Look(look_id) => {
                    let mut stmt = conn
                        .prepare("SELECT photo_id,raw_info FROM photo_develop WHERE look_id=?1 AND pin_state IN (SELECT value FROM json_each(?2)) ORDER BY photo_id")
                        .map_err(db)?;
                    stmt.query_map(params![look_id, states], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(db)?
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map_err(db)?
                }
                DevelopScope::Session(session_id) => {
                    let mut stmt = conn
                        .prepare("SELECT d.photo_id,d.raw_info FROM photos p JOIN photo_develop d ON d.photo_id=p.id WHERE p.session_id=?1 AND d.pin_state IN (SELECT value FROM json_each(?2)) ORDER BY d.photo_id")
                        .map_err(db)?;
                    stmt.query_map(params![session_id, states], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(db)?
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map_err(db)?
                }
                DevelopScope::All => {
                    let mut stmt = conn
                        .prepare("SELECT photo_id,raw_info FROM photo_develop WHERE pin_state IN (SELECT value FROM json_each(?1)) ORDER BY photo_id")
                        .map_err(db)?;
                    stmt.query_map(params![states], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(db)?
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map_err(db)?
                }
            };
            rows.sort_by_key(|(id, _)| *id);
            rows.into_iter()
                .map(|(id, info)| Ok((id, info.as_deref().map(decode).transpose()?)))
                .collect()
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

    fn pinned_mask_rows(&self) -> Result<Vec<(i64, String, String, String)>> {
        self.research_transaction(|tx| {
            let mut stmt = tx.conn().prepare(
                "SELECT d.photo_id,p.raw_path,d.analysis_key,d.resolved_json FROM photo_develop d JOIN photos p ON p.id=d.photo_id WHERE d.pin_state='pinned' AND d.analysis_key IS NOT NULL AND d.resolved_json IS NOT NULL AND p.integrity<>'raw_missing' ORDER BY d.photo_id"
            ).map_err(db)?;
            stmt.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))
                .map_err(db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db)
        })
    }

    fn create_look_fitted(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<Look> {
        let stored = encode_matched(matched, fit)?;
        self.research_transaction(|tx| {
            let conn = tx.conn();
            conn.execute("INSERT INTO looks(name,created_at) VALUES (?1,?2)", params![name,at]).map_err(db)?;
            let id = conn.last_insert_rowid();
            conn.execute("INSERT INTO look_revisions(look_id,rev,global,subject,background,matched,created_at) VALUES (?1,1,?2,?3,?4,?5,?6)",
                params![id,encode(&layers.global)?,encode(&layers.subject)?,encode(&layers.background)?,stored,at]).map_err(db)?;
            Ok(Look { id, name: name.into(), revision: LookRevision { look_id: id, rev: 1, layers: layers.clone(), matched: matched.map(<[f64]>::to_vec) } })
        })
    }

    fn save_look_fitted(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<LookRevision> {
        let stored = encode_matched(matched, fit)?;
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM looks WHERE id=?1)", [id], |r| r.get(0)).map_err(db)?;
            if !exists { return Err(Error::NotFound(format!("look {id}"))) }
            let rev: i64 = conn.query_row("SELECT COALESCE(MAX(rev),0)+1 FROM look_revisions WHERE look_id=?1", [id], |r| r.get(0)).map_err(db)?;
            conn.execute("INSERT INTO look_revisions(look_id,rev,global,subject,background,matched,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![id,rev,encode(&layers.global)?,encode(&layers.subject)?,encode(&layers.background)?,stored,at]).map_err(db)?;
            Ok(LookRevision { look_id: id, rev, layers: layers.clone(), matched: matched.map(<[f64]>::to_vec) })
        })
    }

    fn look_fit(&self, id: i64, rev: i64) -> Result<Option<MatchFit>> {
        self.research_transaction(|tx| {
            let stored: Option<Option<String>> = tx
                .conn()
                .query_row(
                    "SELECT matched FROM look_revisions WHERE look_id=?1 AND rev=?2",
                    params![id, rev],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)?;
            match stored.flatten() {
                Some(text) => Ok(decode_matched(&text)?.1),
                None => Ok(None),
            }
        })
    }

    fn looks_listed(&self) -> Result<Vec<LookRecord>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let ids: Vec<i64> = {
                let mut stmt = conn
                    .prepare("SELECT id FROM looks WHERE removed_at IS NULL ORDER BY id")
                    .map_err(db)?;
                stmt.query_map([], |r| r.get(0))
                    .map_err(db)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(db)?
            };
            let mut out = Vec::with_capacity(ids.len());
            for id in ids {
                if let Some(record) = look_record_read(conn, id)? {
                    out.push(record);
                }
            }
            Ok(out)
        })
    }

    fn look_record(&self, id: i64) -> Result<Option<LookRecord>> {
        self.research_transaction(|tx| look_record_read(tx.conn(), id))
    }

    fn set_look_reference(&self, id: i64, photo_id: Option<i64>) -> Result<()> {
        self.research_transaction(|tx| {
            if tx
                .conn()
                .execute(
                    "UPDATE looks SET reference_photo_id=?2 WHERE id=?1",
                    params![id, photo_id],
                )
                .map_err(db)?
                == 0
            {
                return Err(Error::NotFound(format!("look {id}")));
            }
            Ok(())
        })
    }

    fn remove_look(&self, id: i64, at: i64) -> Result<()> {
        self.research_transaction(|tx| {
            if tx
                .conn()
                .execute(
                    "UPDATE looks SET removed_at=COALESCE(removed_at,?2) WHERE id=?1",
                    params![id, at],
                )
                .map_err(db)?
                == 0
            {
                return Err(Error::NotFound(format!("look {id}")));
            }
            Ok(())
        })
    }

    fn look_usage(&self, id: i64) -> Result<LookUsage> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let shot = |name: Option<String>, final_no: Option<i64>| {
                name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| match final_no {
                    Some(n) => format!("Container {n}"),
                    None => "Added shot".into(),
                })
            };
            type UsageRow = (String, Option<String>, Option<String>, Option<i64>);
            let rows = |sql: &str| -> Result<Vec<UsageRow>> {
                let mut stmt = conn.prepare(sql).map_err(db)?;
                stmt.query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                    .map_err(db)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(db)
            };
            let template_shots = rows(
                "SELECT t.item_type,NULL,c.name,c.final_no FROM template_containers c JOIN shooting_templates t ON t.id=c.template_id WHERE c.look_id=?1 ORDER BY t.item_type,c.final_no,c.id",
            )?
            .into_iter()
            .map(|(template, _, name, final_no)| format!("{template} · {}", shot(name, final_no)))
            .collect();
            let mut rule_shots: Vec<String> = rows(
                "SELECT t.item_type,COALESCE(NULLIF(r.name,''),r.auto_name),COALESCE(NULLIF(ch.name,''),c.name),c.final_no FROM template_rule_changes ch JOIN template_rules r ON r.id=ch.rule_id JOIN shooting_templates t ON t.id=r.template_id JOIN template_containers c ON c.id=ch.container_id WHERE ch.look_id=?1 ORDER BY t.item_type,r.position,c.final_no",
            )?
            .into_iter()
            .map(|(template, rule, name, final_no)| {
                format!("{template} · {} · {}", rule.unwrap_or_default(), shot(name, final_no))
            })
            .collect();
            rule_shots.extend(
                rows(
                    "SELECT t.item_type,COALESCE(NULLIF(r.name,''),r.auto_name),s.name,NULL FROM template_rule_shots s JOIN template_rules r ON r.id=s.rule_id JOIN shooting_templates t ON t.id=r.template_id WHERE s.look_id=?1 ORDER BY t.item_type,r.position,s.id",
                )?
                .into_iter()
                .map(|(template, rule, name, _)| {
                    format!("{template} · {} · {}", rule.unwrap_or_default(), shot(name, None))
                }),
            );
            let photos: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM photo_develop WHERE look_id=?1",
                    [id],
                    |r| r.get(0),
                )
                .map_err(db)?;
            Ok(LookUsage {
                template_shots,
                rule_shots,
                photos,
            })
        })
    }

    fn set_new_session_source(&self, source: DevelopSource) {
        self.set_new_session_source_value(source);
    }

    fn session_source(&self, session_id: i64) -> Result<DevelopSource> {
        self.research_transaction(|tx| session_source_in(tx.conn(), session_id))
    }

    fn capture_one_preview(&self, photo_id: i64) -> Result<Option<String>> {
        self.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT adjusted_preview_path FROM photos WHERE id=?1",
                    [photo_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)
                .map(Option::flatten)
        })
    }

    fn unpinned_capture_one_exists(&self) -> Result<bool> {
        self.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM photo_develop d WHERE d.source='capture_one' AND d.pin_state<>'pinned') OR EXISTS(SELECT 1 FROM photos p WHERE NOT EXISTS(SELECT 1 FROM photo_develop d WHERE d.photo_id=p.id))",
                    [],
                    |r| r.get(0),
                )
                .map_err(db)
        })
    }

    fn baselines_newest(&self) -> Result<Vec<CameraBaseline>> {
        self.research_transaction(|tx| {
            let conn = tx.conn();
            let keys: Vec<String> = {
                let mut stmt = conn
                    .prepare("SELECT DISTINCT camera_key FROM camera_baselines ORDER BY camera_key")
                    .map_err(db)?;
                stmt.query_map([], |r| r.get(0))
                    .map_err(db)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(db)?
            };
            let mut out = Vec::with_capacity(keys.len());
            for key in keys {
                if let Some(baseline) = baseline_read(conn, &key, None)? {
                    out.push(baseline);
                }
            }
            Ok(out)
        })
    }
}

/// The `matched` column (MC-ND17 §2): the 30 numbers as an array, or, when the fit is recorded,
/// `{"coefficients": [...], "fit": {fitted_on_look_rev, raw_hash, approved_sha256}}`.
fn encode_matched(matched: Option<&[f64]>, fit: Option<&MatchFit>) -> Result<Option<String>> {
    match (matched, fit) {
        (None, _) => Ok(None),
        (Some(m), None) => encode(m).map(Some),
        (Some(m), Some(fit)) => {
            encode(&serde_json::json!({"coefficients": m, "fit": fit})).map(Some)
        }
    }
}

fn decode_matched(text: &str) -> Result<(Vec<f64>, Option<MatchFit>)> {
    let value: serde_json::Value = decode(text)?;
    if value.is_array() {
        return Ok((
            serde_json::from_value(value).map_err(|e| Error::InvalidData(e.to_string()))?,
            None,
        ));
    }
    let coefficients = serde_json::from_value(value["coefficients"].clone())
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    let fit = serde_json::from_value(value["fit"].clone())
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    Ok((coefficients, fit))
}

fn look_record_read(conn: &Connection, id: i64) -> Result<Option<LookRecord>> {
    let fields: Option<(Option<i64>, Option<i64>)> = conn
        .query_row(
            "SELECT reference_photo_id,removed_at FROM looks WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db)?;
    let Some((reference_photo_id, removed_at)) = fields else {
        return Ok(None);
    };
    Ok(look_read(conn, id, None)?.map(|look| LookRecord {
        look,
        reference_photo_id,
        removed_at,
    }))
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
    if kind == "analyse_native" {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM jobs WHERE kind='analyse_native' AND target=?1 AND status IN ('queued','running') ORDER BY id LIMIT 1",
                [photo_id.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(id) = existing {
            return Ok(id);
        }
    }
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
/// photo: generations 0, nothing resolved. A new photo is `following` on `look` (NE6, MC-ND9 §1:
/// Settings' main look; placement may re-stamp it). A copy (`copy_of`, MC-ND9 §2's copy row) takes
/// the original's source (MC-ND14 §1), look, layer and by-hand mark; it is `look_pinned` on the
/// original's `look_rev` when by hand, else `following`; published pins are never copied. A
/// leftover row under a reused photo id is reset to this state.
///
/// NE12 (MC-ND14 §1): a photo that is not a copy takes its session's `development_source`; the
/// built-in Unassigned session (id 1) has none, so an arrival there takes `unassigned`, the
/// setting's value at that moment (R-N13).
pub(super) fn insert_photo_develop(
    conn: &Connection,
    photo_id: i64,
    copy_of: Option<i64>,
    look: Option<LookId>,
    unassigned: DevelopSource,
    at: i64,
) -> Result<()> {
    let original = match copy_of {
        Some(original) => read_row(conn, original)?,
        None => None,
    };
    let (source, look_id, overrides, by_hand, pin_state, look_rev) = match &original {
        Some(row) => (
            row.source,
            row.look_id,
            Some(encode(&row.overrides)?),
            row.by_hand,
            if row.by_hand {
                PinState::LookPinned
            } else {
                PinState::Following
            },
            if row.by_hand { row.look_rev } else { None },
        ),
        None => (
            session_source_of_photo(conn, photo_id, unassigned)?,
            if copy_of.is_some() { None } else { look },
            None,
            false,
            PinState::Following,
            None,
        ),
    };
    conn.execute(
        "INSERT INTO photo_develop(photo_id,source,look_id,overrides,by_hand,pin_state,look_rev,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8) ON CONFLICT(photo_id) DO UPDATE SET source=excluded.source,look_id=excluded.look_id,overrides=excluded.overrides,by_hand=excluded.by_hand,pin_state=excluded.pin_state,baseline_rev=NULL,look_rev=excluded.look_rev,session_rev=NULL,engine=NULL,resolved_json=NULL,resolved_hash=NULL,analysis_key=NULL,adjusted_gen=0,rendered_gen=0,retouch_gen=0,render_key=NULL,preview_path=NULL,thumbnail_path=NULL,raw_info=NULL,updated_at=excluded.updated_at",
        params![photo_id, source.as_str(), look_id, overrides, by_hand, pin_state.as_str(), look_rev, at],
    )
    .map_err(db)?;
    Ok(())
}

/// NE12 (MC-ND14 §1): the session's stored `development_source` (`capture_one` when absent or
/// unreadable, a session made before NE12); `DevelopStore::session_source` and the phone's feed
/// (SC10, `StoreTx::session_development_source`) read it here.
pub(super) fn session_source_in(conn: &Connection, session_id: i64) -> Result<DevelopSource> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT development_source FROM sessions WHERE id=?1",
            [session_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?
        .ok_or_else(|| Error::NotFound(format!("session {session_id}")))?;
    Ok(stored
        .as_deref()
        .and_then(DevelopSource::parse)
        .unwrap_or(DevelopSource::CaptureOne))
}

/// NE12 (MC-ND14 §1): the source a new photo row takes: its session's, or `unassigned` in the
/// built-in Unassigned session (whose column default is never read, projection L17).
fn session_source_of_photo(
    conn: &Connection,
    photo_id: i64,
    unassigned: DevelopSource,
) -> Result<DevelopSource> {
    let (session_id, stored): (i64, Option<String>) = conn
        .query_row(
            "SELECT p.session_id,s.development_source FROM photos p JOIN sessions s ON s.id=p.session_id WHERE p.id=?1",
            [photo_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db)?
        .unwrap_or((1, None));
    if session_id == 1 {
        return Ok(unassigned);
    }
    Ok(stored
        .as_deref()
        .and_then(DevelopSource::parse)
        .unwrap_or(DevelopSource::CaptureOne))
}

/// NE12: whether the photo's develop row is native.
pub(super) fn is_native(conn: &Connection, photo_id: i64) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT source FROM photo_develop WHERE photo_id=?1",
            [photo_id],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(db)?
        .is_some_and(|source| source == DevelopSource::Native.as_str()))
}

/// NE12 (MC-ND14 §3, projection L14): a native photo's develop at arrival (or as a copy):
/// `analyse_native` and `develop_native`, both at `arrival_develop`.
pub(super) fn queue_native_develop(conn: &Connection, photo_id: i64, at: i64) -> Result<()> {
    insert_develop_job(
        conn,
        "analyse_native",
        photo_id,
        LanePurpose::ArrivalDevelop,
        0,
        at,
    )?;
    insert_develop_job(
        conn,
        "develop_native",
        photo_id,
        LanePurpose::ArrivalDevelop,
        0,
        at,
    )?;
    // SC6 (projection L3, L19): the `studio_cleanup` job is not queued here: it follows the
    // placement (an arrival) or the copy (`copied`), with its cause.
    Ok(())
}

/// NE12 (MC-ND14 §2, projection L13): the row takes `source`; switched to native its
/// `retouch_gen` is first raised to at least the RAW's.
pub(super) fn set_source(
    conn: &Connection,
    photo_id: i64,
    source: DevelopSource,
    at: i64,
) -> Result<()> {
    let changed = match source {
        DevelopSource::Native => conn
            .execute(
                "UPDATE photo_develop SET source='native',retouch_gen=MAX(retouch_gen,COALESCE((SELECT r.retouch_gen FROM raw_state r WHERE r.raw_path=(SELECT p.raw_path FROM photos p WHERE p.id=?1)),0)),updated_at=?2 WHERE photo_id=?1",
                params![photo_id, at],
            )
            .map_err(db)?,
        DevelopSource::CaptureOne => conn
            .execute(
                "UPDATE photo_develop SET source='capture_one',updated_at=?2 WHERE photo_id=?1",
                params![photo_id, at],
            )
            .map_err(db)?,
    };
    if changed == 0 {
        return Err(Error::NotFound(format!("develop row of photo {photo_id}")));
    }
    Ok(())
}

pub(super) fn look_read(conn: &Connection, id: i64, rev: Option<i64>) -> Result<Option<Look>> {
    let row = conn.query_row(
        "SELECT l.name,r.rev,r.global,r.subject,r.background,r.matched FROM looks l JOIN look_revisions r ON r.look_id=l.id WHERE l.id=?1 AND r.rev=COALESCE(?2,(SELECT MAX(rev) FROM look_revisions WHERE look_id=?1))",
        params![id,rev], |r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,Option<String>>(5)?))
    ).optional().map_err(db)?;
    row.map(|(name, rev, global, subject, background, matched)| {
        Ok(Look {
            id,
            name,
            revision: LookRevision {
                look_id: id,
                rev,
                layers: RecipeLayers {
                    global: decode(&global)?,
                    subject: decode(&subject)?,
                    background: decode(&background)?,
                },
                matched: matched
                    .as_deref()
                    .map(decode_matched)
                    .transpose()?
                    .map(|(coefficients, _)| coefficients),
            },
        })
    })
    .transpose()
}

pub(super) fn baseline_read(
    conn: &Connection,
    camera_key: &str,
    rev: Option<i64>,
) -> Result<Option<CameraBaseline>> {
    let row = conn.query_row("SELECT rev,calibration,tone_curve,chart_edition,delta_e_mean,delta_e_max,created_at FROM camera_baselines WHERE camera_key=?1 AND rev=COALESCE(?2,(SELECT MAX(rev) FROM camera_baselines WHERE camera_key=?1))",params![camera_key,rev],|r| Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,Option<f64>>(4)?,r.get::<_,Option<f64>>(5)?,r.get::<_,Option<i64>>(6)?))).optional().map_err(db)?;
    row.map(
        |(rev, calibration, tone_curve, chart_edition, delta_e_mean, delta_e_max, created_at)| {
            Ok(CameraBaseline {
                camera_key: camera_key.into(),
                rev,
                calibration: decode::<Calibration>(&calibration)?,
                tone_curve: decode::<Vec<CurvePoint>>(&tone_curve)?,
                chart_edition,
                delta_e_mean,
                delta_e_max,
                created_at,
            })
        },
    )
    .transpose()
}

pub(super) fn session_layer_read(
    conn: &Connection,
    session_id: i64,
    rev: Option<i64>,
) -> Result<Option<SessionDevelop>> {
    let row = conn.query_row("SELECT rev,overrides FROM session_develop WHERE session_id=?1 AND rev=COALESCE(?2,(SELECT MAX(rev) FROM session_develop WHERE session_id=?1))",params![session_id,rev],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).optional().map_err(db)?;
    row.map(|(rev, overrides)| {
        Ok(SessionDevelop {
            session_id,
            rev,
            overrides: decode(&overrides)?,
        })
    })
    .transpose()
}

/// NE6 (projection L3): the develop row inside a shared transaction.
pub(super) fn photo_develop_read(conn: &Connection, photo_id: i64) -> Result<Option<PhotoDevelop>> {
    read_row(conn, photo_id)
}

pub(super) fn set_look(conn: &Connection, photo_id: i64, look_id: Option<LookId>) -> Result<()> {
    conn.execute(
        "UPDATE photo_develop SET look_id=?2 WHERE photo_id=?1",
        params![photo_id, look_id],
    )
    .map_err(db)?;
    Ok(())
}

pub(super) fn pin(conn: &Connection, photo_id: i64, pins: &Pins) -> Result<()> {
    conn.execute(
        "UPDATE photo_develop SET pin_state='pinned',baseline_rev=?2,look_rev=?3,session_rev=?4 WHERE photo_id=?1",
        params![photo_id, pins.baseline_rev, pins.look_rev, pins.session_rev],
    )
    .map_err(db)?;
    Ok(())
}

pub(super) fn restore(conn: &Connection, photo_id: i64, state: &DevelopState) -> Result<()> {
    let changed = conn
        .execute(
            "UPDATE photo_develop SET look_id=?2,overrides=?3,by_hand=?4,pin_state=?5,baseline_rev=?6,look_rev=?7,session_rev=?8,engine=?9,resolved_json=?10,resolved_hash=?11,analysis_key=?12,render_key=?13 WHERE photo_id=?1",
            params![
                photo_id,
                state.look_id,
                encode(&state.overrides)?,
                state.by_hand,
                state.pin_state.as_str(),
                state.pins.baseline_rev,
                state.pins.look_rev,
                state.pins.session_rev,
                state.engine,
                state.resolved_json,
                state.resolved_hash,
                state.analysis_key,
                state.render_key
            ],
        )
        .map_err(db)?;
    if changed == 0 {
        return Err(Error::NotFound(format!("develop row of photo {photo_id}")));
    }
    Ok(())
}

pub(super) fn bump(
    conn: &Connection,
    photo_id: i64,
    bumps: Bumps,
    queue_native: bool,
    at: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE photo_develop SET adjusted_gen=adjusted_gen+?2,retouch_gen=retouch_gen+?3,updated_at=?4 WHERE photo_id=?1",
        params![photo_id, i64::from(bumps.adjusted), i64::from(bumps.retouch), at],
    )
    .map_err(db)?;
    if queue_native {
        let generation: i64 = conn
            .query_row(
                "SELECT adjusted_gen FROM photo_develop WHERE photo_id=?1",
                [photo_id],
                |r| r.get(0),
            )
            .map_err(db)?;
        insert_develop_job(
            conn,
            "develop_native",
            photo_id,
            LanePurpose::Background,
            generation,
            at,
        )?;
    }
    Ok(())
}

pub(super) fn set_raw_info(conn: &Connection, photo_id: i64, info: &RawInfo) -> Result<()> {
    conn.execute(
        "UPDATE photo_develop SET raw_info=?2 WHERE photo_id=?1",
        params![photo_id, encode(info)?],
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
