//! "Delete session" in the database (owner correction A17): every row that names the session,
//! its item, its photos or the RAWs only it uses goes in one transaction, so nothing is left
//! pointing at a session that no longer exists. Shopify is never involved (the owner's scope).
//!
//! The research tables live in this database file but belong to the research engine
//! (`psm_research::schema`, never a numbered migration); they are cleared here when they exist,
//! by name. A new table that names a session, item, photo or research run must be added here
//! (`docs/guide/04_change_impact.md`); the suite's schema test fails until it is.
//!
//! One research table is **detached, not deleted**: the cost ledger `research_call_costs`
//! (corrections master plan §5 SP2A v2, changelog A35 follow-up (11)). It holds money only (no
//! photo, request, response, text or image), and that cost has been paid, so Settings → AI
//! spending and today's spend for the day limit keep it. Its `call_id`, `run_id` and `session_id`
//! are set NULL and `deleted_session` takes a new number (1 + the greatest so far), so afterwards
//! no column names the deleted session, its runs or its calls, and A17's rule "nothing left
//! pointing at a session that no longer exists" holds unchanged.

use std::collections::BTreeSet;

use psm_core::{Error, Result, domain::storage::DeletedRows};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

fn db(error: rusqlite::Error) -> Error {
    Error::InvalidData(error.to_string())
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool> {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
        [name],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    conn.query_row(
        "SELECT 1 FROM pragma_table_info(?1) WHERE name=?2",
        params![table, column],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

fn ids(conn: &Connection, sql: &str, id: i64) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(sql).map_err(db)?;
    stmt.query_map([id], |r| r.get(0))
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<i64>>>()
        .map_err(db)
}

/// A JSON array of ids or texts, for `IN (SELECT value FROM json_each(?))`.
fn json<T: serde::Serialize>(values: &[T]) -> Result<String> {
    serde_json::to_string(values).map_err(|e| Error::InvalidData(e.to_string()))
}

/// ID2 (KG.3): the `illustrations` and `illustration_drawings` rows of `sessions` go; returns
/// the files (SHA-256 names) they named that no remaining row names. The dimension guide's rows
/// and files are never touched.
pub fn delete_illustration_rows(conn: &Connection, sessions: &[i64]) -> Result<Vec<String>> {
    if !table_exists(conn, "illustrations")? || !table_exists(conn, "illustration_drawings")? {
        return Ok(Vec::new());
    }
    let sessions = json(sessions)?;
    let mut shas: BTreeSet<String> = BTreeSet::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT webp_sha FROM illustrations WHERE session_id IN \
                 (SELECT value FROM json_each(?1)) AND webp_sha IS NOT NULL \
                 UNION SELECT drawing_sha FROM illustration_drawings WHERE session_id IN \
                 (SELECT value FROM json_each(?1)) \
                 UNION SELECT other_sha FROM illustration_drawings WHERE session_id IN \
                 (SELECT value FROM json_each(?1)) AND other_sha IS NOT NULL",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([&sessions], |r| r.get::<_, String>(0))
            .map_err(db)?;
        for sha in rows {
            shas.insert(sha.map_err(db)?);
        }
    }
    // ID4 (PB.4): the upload records of those illustrations go with them.
    if table_exists(conn, "illustration_links")? {
        conn.execute(
            "DELETE FROM illustration_links WHERE illustration_id IN (SELECT id FROM \
             illustrations WHERE session_id IN (SELECT value FROM json_each(?1)))",
            [&sessions],
        )
        .map_err(db)?;
    }
    // IC4 (KG.3 amended, TP1): the photographer's taps on the sessions' photos go with them.
    if table_exists(conn, "illustration_taps")? {
        conn.execute(
            "DELETE FROM illustration_taps WHERE photo_id IN (SELECT id FROM photos WHERE \
             session_id IN (SELECT value FROM json_each(?1)))",
            [&sessions],
        )
        .map_err(db)?;
    }
    for table in ["illustrations", "illustration_drawings"] {
        conn.execute(
            &format!("DELETE FROM {table} WHERE session_id IN (SELECT value FROM json_each(?1))"),
            [&sessions],
        )
        .map_err(db)?;
    }
    let mut unused = Vec::new();
    for sha in shas {
        let used: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM illustrations WHERE webp_sha=?1) \
                 OR EXISTS(SELECT 1 FROM illustration_drawings WHERE drawing_sha=?1 OR other_sha=?1)",
                [&sha],
                |r| r.get(0),
            )
            .map_err(db)?;
        if !used {
            unused.push(sha);
        }
    }
    Ok(unused)
}

pub fn research_running(conn: &Connection, session_id: i64) -> Result<bool> {
    if !table_exists(conn, "research_runs")? {
        return Ok(false);
    }
    conn.query_row(
        "SELECT 1 FROM research_runs WHERE session_id=?1 AND state='running' LIMIT 1",
        [session_id],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

pub fn delete_session_rows(tx: &Transaction<'_>, session_id: i64) -> Result<DeletedRows> {
    let item_id: Option<i64> = tx
        .query_row(
            "SELECT item_id FROM sessions WHERE id=?1",
            [session_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?
        .ok_or_else(|| Error::NotFound(format!("session {session_id}")))?;
    let Some(item_id) = item_id else {
        return Err(Error::DeleteRefused(
            "The Unassigned session cannot be deleted.".into(),
        ));
    };
    // An item has one session (`SessionsService::create`); should another session ever name it,
    // the item and its rows stay.
    let item_shared: bool = tx
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE item_id=?1 AND id<>?2",
            params![item_id, session_id],
            |r| r.get::<_, i64>(0),
        )
        .map_err(db)?
        > 0;
    let photos = ids(tx, "SELECT id FROM photos WHERE session_id=?1", session_id)?;
    let photos_json = json(&photos)?;
    // RAWs no other session uses: their state and jobs go with the session.
    let own_raws: Vec<String> = {
        let mut stmt = tx
            .prepare(
                "SELECT DISTINCT p.raw_path FROM photos p WHERE p.session_id=?1 AND NOT EXISTS \
                 (SELECT 1 FROM photos o WHERE o.raw_path=p.raw_path AND o.session_id<>?1)",
            )
            .map_err(db)?;
        stmt.query_map([session_id], |r| r.get(0))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?
    };
    let raws_json = json(&own_raws)?;
    let publish_items = ids(
        tx,
        "SELECT id FROM publish_items WHERE session_id=?1",
        session_id,
    )?;
    let publish_json = json(&publish_items)?;

    let research = table_exists(tx, "research_runs")?;
    let runs = if research {
        ids(
            tx,
            "SELECT id FROM research_runs WHERE session_id=?1",
            session_id,
        )?
    } else {
        Vec::new()
    };
    let runs_json = json(&runs)?;

    // Jobs: the RAWs only this session uses, the session's export runs, its publish items, its
    // research runs, and any job whose payload names one of its photos.
    let session_target = format!("session:{session_id}");
    tx.execute(
        "DELETE FROM jobs WHERE target IN (SELECT value FROM json_each(?1))",
        [&raws_json],
    )
    .map_err(db)?;
    tx.execute("DELETE FROM jobs WHERE target=?1", [&session_target])
        .map_err(db)?;
    tx.execute("DELETE FROM jobs WHERE kind='publish_step' AND target IN (SELECT CAST(value AS TEXT) FROM json_each(?1))", [&publish_json]).map_err(db)?;
    tx.execute("DELETE FROM jobs WHERE kind='research' AND target IN (SELECT CAST(value AS TEXT) FROM json_each(?1))", [&runs_json]).map_err(db)?;
    tx.execute("DELETE FROM jobs WHERE (CASE WHEN json_valid(payload) THEN json_extract(payload,'$.photo_id') END) IN (SELECT value FROM json_each(?1))", [&photos_json]).map_err(db)?;

    if research
        && table_exists(tx, "research_call_costs")?
        && has_column(tx, "research_call_costs", "deleted_session")?
    {
        // SP2A v2 (b): the session's paid cost stays, detached (see the header).
        let number: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(deleted_session), 0) + 1 FROM research_call_costs",
                [],
                |r| r.get(0),
            )
            .map_err(db)?;
        tx.execute(
            "UPDATE research_call_costs SET call_id=NULL, run_id=NULL, session_id=NULL, \
             deleted_session=?1 \
             WHERE run_id IN (SELECT value FROM json_each(?2)) OR session_id=?3",
            params![number, runs_json, session_id],
        )
        .map_err(db)?;
    }
    if research {
        for table in [
            "research_steps",
            "research_calls",
            "research_outbound",
            "research_stage_outputs",
        ] {
            if table_exists(tx, table)? {
                tx.execute(
                    &format!(
                        "DELETE FROM {table} WHERE run_id IN (SELECT value FROM json_each(?1))"
                    ),
                    [&runs_json],
                )
                .map_err(db)?;
            }
        }
        if table_exists(tx, "research_stage_outputs")? {
            // Another run's output reused from a deleted run keeps its content, not the link.
            tx.execute(
                "UPDATE research_stage_outputs SET reused_from_run_id=NULL \
                 WHERE reused_from_run_id IN (SELECT value FROM json_each(?1))",
                [&runs_json],
            )
            .map_err(db)?;
        }
        tx.execute(
            "DELETE FROM research_runs WHERE id IN (SELECT value FROM json_each(?1))",
            [&runs_json],
        )
        .map_err(db)?;
    }
    if !item_shared && table_exists(tx, "research_feedback")? {
        tx.execute("DELETE FROM research_feedback WHERE item_id=?1", [item_id])
            .map_err(db)?;
    }
    // ID2 (KG.3): the session's illustrations and drawings.
    let illustration_files = delete_illustration_rows(tx, &[session_id])?;
    // W2: the publication writer's findings and questions of the session.
    if table_exists(tx, "writer_findings")? {
        tx.execute(
            "DELETE FROM writer_findings WHERE session_id=?1",
            [session_id],
        )
        .map_err(db)?;
    }

    // CR8 RU2: the rule the session's template was read with.
    if table_exists(tx, "session_template_rules")? {
        tx.execute(
            "DELETE FROM session_template_rules WHERE session_id=?1",
            [session_id],
        )
        .map_err(db)?;
    }

    // The photos and what hangs off them.
    for table in ["compositions", "photo_places", "photo_denials"] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE photo_id IN (SELECT value FROM json_each(?1))"),
            [&photos_json],
        )
        .map_err(db)?;
    }
    // NE4 (PC-1): each photo's develop row. Its native preview files live under the photo's
    // previews folder, which the storage service already sends to the Trash.
    tx.execute(
        "DELETE FROM photo_develop WHERE photo_id IN (SELECT value FROM json_each(?1))",
        [&photos_json],
    )
    .map_err(db)?;
    tx.execute(
        "DELETE FROM photo_links WHERE photo_id IN (SELECT value FROM json_each(?1)) \
         OR (?3=0 AND item_id=?2)",
        params![photos_json, item_id, item_shared as i64],
    )
    .map_err(db)?;
    tx.execute(
        "DELETE FROM raw_state WHERE raw_path IN (SELECT value FROM json_each(?1))",
        [&raws_json],
    )
    .map_err(db)?;
    let photo_count = tx
        .execute("DELETE FROM photos WHERE session_id=?1", [session_id])
        .map_err(db)? as i64;

    // Publishing records of the session (Shopify itself is not touched).
    tx.execute(
        "DELETE FROM publish_item_stock WHERE publish_item_id IN (SELECT value FROM json_each(?1))",
        [&publish_json],
    )
    .map_err(db)?;
    for id in &publish_items {
        tx.execute(
            "DELETE FROM settings WHERE key=?1",
            [format!("publish_export:{id}")],
        )
        .map_err(db)?;
    }
    tx.execute(
        "DELETE FROM publish_items WHERE session_id=?1",
        [session_id],
    )
    .map_err(db)?;
    tx.execute(
        "DELETE FROM notifications WHERE session_id=?1",
        [session_id],
    )
    .map_err(db)?;
    tx.execute(
        "DELETE FROM session_changes WHERE session_id=?1",
        [session_id],
    )
    .map_err(db)?;
    // The capture ledger keeps its history; a delivery or exposure of this session now has none
    // (a late file is filed to Unassigned, never into a deleted session's folder).
    for table in ["camera_exposures", "camera_deliveries"] {
        tx.execute(
            &format!("UPDATE {table} SET session_id=NULL WHERE session_id=?1"),
            [session_id],
        )
        .map_err(db)?;
    }
    tx.execute(
        "DELETE FROM settings WHERE key='active_session_id' AND value=?1",
        [session_id.to_string()],
    )
    .map_err(db)?;

    // MG7 (master plan §5 ST.3): a completion still owed to the work tracker outlives the
    // session: pending and held rows are detached (their references kept); final rows go.
    tx.execute(
        "DELETE FROM work_completions WHERE state='final' AND session_id=?1",
        [session_id],
    )
    .map_err(db)?;
    tx.execute(
        "UPDATE work_completions SET session_id=NULL, item_id=NULL \
         WHERE state IN ('pending','held') AND session_id=?1",
        [session_id],
    )
    .map_err(db)?;
    tx.execute("DELETE FROM sessions WHERE id=?1", [session_id])
        .map_err(db)?;
    // The item and what hangs off it.
    let mut item = false;
    if !item_shared {
        for table in [
            "attribute_values",
            "item_links",
            "item_stock",
            "item_remote_titles",
            "item_retention",
            "archived_images",
            "saved_pages",
            // MG3 (`master_plan_manager.md` §4.4): the item's accepted task work.
            "work_items",
        ] {
            tx.execute(&format!("DELETE FROM {table} WHERE item_id=?1"), [item_id])
                .map_err(db)?;
        }
        item = tx
            .execute("DELETE FROM items WHERE id=?1", [item_id])
            .map_err(db)?
            > 0;
    }
    Ok(DeletedRows {
        photos: photo_count,
        item,
        research_runs: runs.len() as i64,
        illustration_files,
    })
}
