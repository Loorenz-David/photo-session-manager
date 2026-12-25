//! App-owned research columns, installed after the numbered migrations on every open.

use std::collections::BTreeSet;

use psm_core::{
    domain::dimension_guide::{GuideLineSpec, LinePlacement, LineRule},
    mechanisms::dimension_guide::SUM_SLOT_BASE,
};
use rusqlite::{Connection, OptionalExtension, params};

pub fn ensure_develop_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS camera_baselines (
            camera_key TEXT NOT NULL, rev INTEGER NOT NULL, calibration TEXT NOT NULL,
            tone_curve TEXT NOT NULL, chart_edition TEXT NOT NULL,
            delta_e_mean REAL, delta_e_max REAL, created_at INTEGER NOT NULL,
            PRIMARY KEY(camera_key,rev)
        );
        CREATE TABLE IF NOT EXISTS looks (
            id INTEGER PRIMARY KEY, name TEXT NOT NULL, reference_photo_id INTEGER,
            removed_at INTEGER, created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS look_revisions (
            look_id INTEGER NOT NULL, rev INTEGER NOT NULL, global TEXT NOT NULL,
            subject TEXT NOT NULL, background TEXT NOT NULL, matched TEXT,
            created_at INTEGER NOT NULL, PRIMARY KEY(look_id,rev)
        );
        CREATE TABLE IF NOT EXISTS session_develop (
            session_id INTEGER NOT NULL, rev INTEGER NOT NULL, overrides TEXT NOT NULL,
            created_at INTEGER NOT NULL, PRIMARY KEY(session_id,rev)
        );
        CREATE INDEX IF NOT EXISTS look_revisions_latest ON look_revisions(look_id, rev DESC);
        CREATE INDEX IF NOT EXISTS session_develop_latest ON session_develop(session_id, rev DESC);
        CREATE INDEX IF NOT EXISTS camera_baselines_latest ON camera_baselines(camera_key, rev DESC);
        CREATE TABLE IF NOT EXISTS photo_develop (
            photo_id INTEGER PRIMARY KEY, source TEXT NOT NULL DEFAULT 'capture_one', look_id INTEGER,
            overrides TEXT, by_hand INTEGER NOT NULL DEFAULT 0,
            pin_state TEXT NOT NULL DEFAULT 'following', baseline_rev INTEGER, look_rev INTEGER,
            session_rev INTEGER, engine TEXT, resolved_json TEXT, resolved_hash TEXT,
            analysis_key TEXT, adjusted_gen INTEGER NOT NULL DEFAULT 0,
            rendered_gen INTEGER NOT NULL DEFAULT 0, retouch_gen INTEGER NOT NULL DEFAULT 0,
            render_key TEXT, preview_path TEXT, thumbnail_path TEXT, raw_info TEXT,
            updated_at INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS photo_develop_look ON photo_develop(look_id, pin_state);
        CREATE INDEX IF NOT EXISTS photo_develop_pin ON photo_develop(pin_state);
        CREATE INDEX IF NOT EXISTS photo_develop_source ON photo_develop(source, pin_state);"
    )?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS develop_measures (
        id INTEGER PRIMARY KEY, kind TEXT NOT NULL, ms INTEGER NOT NULL, at INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS develop_measures_kind_at ON develop_measures(kind, at);",
    )?;
    // NE12 (book `10M` MC-ND14 §1, master plan §4.4): a session's development source, stamped at
    // creation; every existing session (Unassigned included, never read there) reads Capture One.
    if !has_column(conn, "sessions", "development_source")? {
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN development_source TEXT NOT NULL DEFAULT 'capture_one';",
        )?;
    }
    // NE16 (book `10M` MC-ND13 §2, master plan §4.4): a native photo's four-point perspective,
    // the canonical nine-number JSON array (`Perspective::canonical`); NULL = none.
    if !has_column(conn, "compositions", "perspective")? {
        conn.execute_batch("ALTER TABLE compositions ADD COLUMN perspective TEXT;")?;
    }
    Ok(())
}

fn has_column(conn: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let names = stmt.query_map([], |row| row.get::<_, String>(1))?;
    for name in names {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

/// MT1: a guide's optional list count, including an explicit set override to None.
pub fn ensure_tape_columns(conn: &Connection) -> rusqlite::Result<()> {
    for (table, column, definition) in [
        ("dimension_guide_dimensions", "count_key", "TEXT"),
        ("dimension_guide_set_dimensions", "count_key", "TEXT"),
        ("dimension_guide_set_changes", "count_key", "TEXT"),
        (
            "dimension_guide_set_changes",
            "count_changed",
            "INTEGER NOT NULL DEFAULT 0",
        ),
    ] {
        if !has_column(conn, table, column)? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
    }
    Ok(())
}

pub fn ensure_drawn_at_columns(conn: &Connection) -> rusqlite::Result<()> {
    for table in [
        "dimension_guide_views",
        "dimension_guide_set_views",
        "dimension_guide_set_changes",
    ] {
        if !has_column(conn, table, "drawn_at")? {
            conn.execute(&format!("ALTER TABLE {table} ADD COLUMN drawn_at TEXT"), [])?;
        }
    }
    Ok(())
}

/// DS5 (08D MC-DI13, master plan sheet §4.4): the format of each illustration's delivered file
/// (rows from before read `webp`) and the sheet key it was composed for (NULL = not on the sheet).
pub fn ensure_delivered_format_columns(conn: &Connection) -> rusqlite::Result<()> {
    if !has_column(conn, "illustrations", "file_format")? {
        conn.execute(
            "ALTER TABLE illustrations ADD COLUMN file_format TEXT NOT NULL DEFAULT 'webp'",
            [],
        )?;
    }
    if !has_column(conn, "illustrations", "sheet_key")? {
        conn.execute("ALTER TABLE illustrations ADD COLUMN sheet_key TEXT", [])?;
    }
    Ok(())
}

pub fn ensure_research_columns(conn: &Connection) -> rusqlite::Result<()> {
    for (table, column, definition) in [
        ("attribute_values", "ai_prior", "TEXT"),
        // CR3 (EK2): `{"kind", "photo_ids"}` beside `ai_reason`.
        ("attribute_values", "ai_evidence", "TEXT"),
        ("publish_items", "frozen_attribute_origin", "TEXT"),
        ("publish_items", "pending_conflicts", "TEXT"),
        ("publish_items", "resolved_attributes", "TEXT"),
        ("publish_items", "released_at", "INTEGER"),
        ("sessions", "arranged_at", "INTEGER"),
    ] {
        if !has_column(conn, table, column)? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS research_feedback (
        id INTEGER PRIMARY KEY,
        item_id INTEGER NOT NULL,
        key TEXT NOT NULL,
        suggested_value TEXT NOT NULL,
        confidence TEXT NOT NULL,
        final_value TEXT,
        action TEXT NOT NULL,
        at INTEGER NOT NULL,
        step_token TEXT
    );
    CREATE INDEX IF NOT EXISTS research_feedback_item_key ON research_feedback(item_id, key);
    CREATE INDEX IF NOT EXISTS research_feedback_step ON research_feedback(step_token);
    CREATE INDEX IF NOT EXISTS research_feedback_key_at ON research_feedback(key, at, id);",
    )?;
    Ok(())
}

/// CR7 FP1, FP3, FP6: a template shot's frame position and the pending one beside `pending_zoom`.
/// NULL reads as centred, so an older database opens with every crop centred.
pub fn ensure_template_columns(conn: &Connection) -> rusqlite::Result<()> {
    for (table, column) in [
        ("template_containers", "frame_x"),
        ("template_containers", "frame_y"),
        ("photo_places", "pending_frame_x"),
        ("photo_places", "pending_frame_y"),
        // NE6 (MC-ND9 §1): the look the shot names (NULL = none).
        ("template_containers", "look_id"),
    ] {
        if !has_column(conn, table, column)? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} INTEGER"),
                [],
            )?;
        }
    }
    Ok(())
}

pub fn ensure_live_columns(conn: &Connection) -> rusqlite::Result<()> {
    for table in ["camera_exposures", "photo_places"] {
        if !has_column(conn, table, "shot_bound")? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN shot_bound INTEGER NOT NULL DEFAULT 0"),
                [],
            )?;
        }
        if !has_column(conn, table, "shot_container_id")? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN shot_container_id INTEGER"),
                [],
            )?;
        }
    }
    // SC11 (book `10M` MC-SR13 §4): a shot's margin edit re-checks the photos bound to it.
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS photo_places_shot_container
            ON photo_places(shot_container_id) WHERE shot_bound=1",
    )?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS phone_pairings (
        id INTEGER PRIMARY KEY, name TEXT NOT NULL, token_sha256 TEXT NOT NULL UNIQUE,
        created_at INTEGER NOT NULL, last_seen_at INTEGER, revoked_at INTEGER
    )",
    )?;
    Ok(())
}

/// Dimension guides and delivered illustrations are app-owned tables on this branch. Keeping
/// them in an idempotent ensure step avoids colliding with numbered migrations on main.
pub fn ensure_illustrator_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS dimension_guide_dimensions (
            id INTEGER PRIMARY KEY, item_type TEXT NOT NULL, position INTEGER NOT NULL,
            attribute_key TEXT NOT NULL, label TEXT, hint TEXT, required INTEGER NOT NULL DEFAULT 1,
            UNIQUE(item_type, attribute_key)
        );
        CREATE TABLE IF NOT EXISTS dimension_guide_views (
            id INTEGER PRIMARY KEY, item_type TEXT NOT NULL, position INTEGER NOT NULL,
            name TEXT NOT NULL, container_id INTEGER, detail_of INTEGER
        );
        CREATE TABLE IF NOT EXISTS dimension_guide_lines (
            id INTEGER PRIMARY KEY, view_id INTEGER NOT NULL, dimension_id INTEGER NOT NULL,
            position INTEGER NOT NULL, spec TEXT NOT NULL, UNIQUE(view_id, dimension_id)
        );
        CREATE TABLE IF NOT EXISTS dimension_guide_references (
            view_id INTEGER PRIMARY KEY, drawing_sha TEXT NOT NULL, geometry TEXT NOT NULL,
            kept_at INTEGER NOT NULL, from_illustration_id INTEGER
        );
        CREATE TABLE IF NOT EXISTS illustration_drawings (
            id INTEGER PRIMARY KEY, session_id INTEGER NOT NULL, item_id INTEGER NOT NULL,
            source_photo_id INTEGER NOT NULL, run_id INTEGER, drawing_sha TEXT NOT NULL,
            other_sha TEXT, source TEXT NOT NULL, check_outcome TEXT NOT NULL, reason TEXT,
            findings TEXT NOT NULL DEFAULT '[]', iou REAL, created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS illustrations (
            id INTEGER PRIMARY KEY, session_id INTEGER NOT NULL, item_id INTEGER NOT NULL,
            view_id INTEGER NOT NULL, drawing_id INTEGER, source_photo_id INTEGER,
            state TEXT NOT NULL, approved INTEGER NOT NULL DEFAULT 0, reason TEXT,
            geometry TEXT NOT NULL DEFAULT '{}', human_points TEXT NOT NULL DEFAULT '{}',
            values_snapshot TEXT NOT NULL DEFAULT '{}', webp_sha TEXT, changed_at INTEGER NOT NULL,
            UNIQUE(session_id, view_id)
        );
        CREATE TABLE IF NOT EXISTS illustration_links (
            illustration_id INTEGER NOT NULL, integration TEXT NOT NULL, item_id INTEGER NOT NULL,
            role TEXT NOT NULL, webp_sha TEXT NOT NULL, external_id TEXT,
            upload_state TEXT NOT NULL, updated_at INTEGER NOT NULL,
            PRIMARY KEY(illustration_id, integration, webp_sha)
        );
        CREATE TABLE IF NOT EXISTS illustration_taps (
            photo_id INTEGER PRIMARY KEY, x REAL NOT NULL, y REAL NOT NULL,
            composition_rev INTEGER NOT NULL, tapped_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS illustration_shot_choices (
            session_id INTEGER NOT NULL, view_id INTEGER NOT NULL, photo_id INTEGER NOT NULL,
            chosen_at INTEGER NOT NULL, PRIMARY KEY(session_id, view_id)
        );
        CREATE INDEX IF NOT EXISTS items_item_type ON items(item_type);
        CREATE INDEX IF NOT EXISTS illustrations_view ON illustrations(view_id);
        CREATE INDEX IF NOT EXISTS illustrations_webp ON illustrations(webp_sha);
        CREATE INDEX IF NOT EXISTS illustration_drawings_session ON illustration_drawings(session_id);
        CREATE INDEX IF NOT EXISTS illustration_drawings_sha ON illustration_drawings(drawing_sha);
        CREATE INDEX IF NOT EXISTS illustration_drawings_other_sha ON illustration_drawings(other_sha);",
    )?;
    // ID4 (PB.3): the drawings a confirmed publish sends, `[{illustration_id, webp_sha}]`.
    if !has_column(conn, "publish_items", "frozen_illustrations")? {
        conn.execute(
            "ALTER TABLE publish_items ADD COLUMN frozen_illustrations TEXT",
            [],
        )?;
    }
    if !has_column(conn, "illustrations", "approved_by")? {
        conn.execute("ALTER TABLE illustrations ADD COLUMN approved_by TEXT", [])?;
    }
    Ok(())
}

pub fn ensure_guide_set_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS dimension_guide_set_changes (
        set_id INTEGER NOT NULL, entity TEXT NOT NULL, target_id INTEGER NOT NULL,
        left_out INTEGER NOT NULL DEFAULT 0, container_id INTEGER, spec TEXT,
        PRIMARY KEY (set_id, entity, target_id)
    );
    CREATE TABLE IF NOT EXISTS dimension_guide_set_dimensions (
        id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, position INTEGER NOT NULL,
        attribute_key TEXT NOT NULL, label TEXT, hint TEXT, required INTEGER NOT NULL DEFAULT 1,
        UNIQUE(set_id, attribute_key)
    );
    CREATE TABLE IF NOT EXISTS dimension_guide_set_views (
        id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, position INTEGER NOT NULL,
        name TEXT NOT NULL, container_id INTEGER, detail_of INTEGER
    );
    CREATE TABLE IF NOT EXISTS dimension_guide_set_lines (
        id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, view_id INTEGER NOT NULL,
        dimension_id INTEGER NOT NULL, position INTEGER NOT NULL, spec TEXT NOT NULL,
        UNIQUE(set_id, view_id, dimension_id)
    );",
    )?;
    for table in [
        "dimension_guide_set_dimensions",
        "dimension_guide_set_views",
        "dimension_guide_set_lines",
    ] {
        conn.execute(&format!("INSERT INTO sqlite_sequence(name,seq) SELECT '{table}',?1 WHERE NOT EXISTS (SELECT 1 FROM sqlite_sequence WHERE name='{table}')"), [psm_core::mechanisms::dimension_guide::GUIDE_SET_ID_BASE - 1])?;
    }
    if !has_column(conn, "illustrations", "lines_snapshot")? {
        conn.execute(
            "ALTER TABLE illustrations ADD COLUMN lines_snapshot TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    if !has_column(conn, "illustrations", "export_shape")? {
        conn.execute(
            "ALTER TABLE illustrations ADD COLUMN export_shape TEXT NOT NULL DEFAULT 'as_drawn'",
            [],
        )?;
    }
    // LA6 (f) (CR36): the layout a stored WebP was composed with; rows from before read 0.
    if !has_column(conn, "illustrations", "layout_version")? {
        conn.execute(
            "ALTER TABLE illustrations ADD COLUMN layout_version INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    if !has_column(conn, "illustrations", "not_on_piece")? {
        conn.execute(
            "ALTER TABLE illustrations ADD COLUMN not_on_piece TEXT NOT NULL DEFAULT '{}'",
            [],
        )?;
    }
    // FR.1 (UCe, 08D §28.5): the drawing's framing (CompositionValues JSON); NULL = none.
    if !has_column(conn, "illustrations", "framing")? {
        conn.execute("ALTER TABLE illustrations ADD COLUMN framing TEXT", [])?;
    }
    Ok(())
}

pub fn ensure_view_setup_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS dimension_view_examples (
      view_id INTEGER NOT NULL, container_id INTEGER NOT NULL, state TEXT NOT NULL, drawing_sha TEXT,
      source TEXT, reason TEXT, run_id INTEGER, updated_at INTEGER NOT NULL, PRIMARY KEY(view_id, container_id));
    CREATE TABLE IF NOT EXISTS dimension_line_drafts (
      id INTEGER PRIMARY KEY, view_id INTEGER NOT NULL, set_id INTEGER, line_id INTEGER, dimension_id INTEGER,
      sum_of TEXT NOT NULL DEFAULT '[]', kind TEXT NOT NULL, placement TEXT NOT NULL, side TEXT NOT NULL, beside INTEGER NOT NULL DEFAULT 0,
      a_x REAL NOT NULL, a_y REAL NOT NULL, b_x REAL NOT NULL, b_y REAL NOT NULL, a_words TEXT, b_words TEXT,
      state TEXT NOT NULL, sentence TEXT, question TEXT, add_field TEXT, part TEXT, reason TEXT,
      history TEXT NOT NULL DEFAULT '[]', last_proposal TEXT, created_at INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS dimension_line_drafts_view ON dimension_line_drafts(view_id);")?;
    let has_proposal = conn
        .prepare("PRAGMA table_info(dimension_line_drafts)")?
        .query_map([], |r| r.get::<_, String>(1))?
        .any(|r| r.as_deref() == Ok("last_proposal"));
    if !has_proposal {
        conn.execute(
            "ALTER TABLE dimension_line_drafts ADD COLUMN last_proposal TEXT",
            [],
        )?;
    }
    if !has_column(conn, "dimension_line_drafts", "beside")? {
        conn.execute(
            "ALTER TABLE dimension_line_drafts ADD COLUMN beside INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    conn.execute("UPDATE dimension_view_examples SET state='failed', reason='interrupted' WHERE state='generating'", [])?;
    // H4: a line the assistant was reading when the app closed has no turn in flight any more; it is set up by hand
    // or asked again (a draft never stays `thinking` across a start).
    conn.execute(
        "UPDATE dimension_line_drafts SET state='unplaced', \
         reason='The app closed while the assistant was reading this line.' WHERE state='thinking'",
        [],
    )?;
    Ok(())
}

/// LA6 (d): the flag of the once-only switch below.
const LINES_SWITCHED_FLAG: &str = "guide_lines_e19";

fn parsed_spec(text: &str) -> rusqlite::Result<GuideLineSpec> {
    serde_json::from_str(text).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn spec_text(spec: &GuideLineSpec) -> rusqlite::Result<String> {
    serde_json::to_string(spec).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn shows_total(spec: &GuideLineSpec) -> bool {
    matches!(spec.rule, LineRule::Parts { total: true, .. })
}

/// LA3 (a): the next sum slot of a view, over the Original and every set (`SUM_SLOT_BASE` first).
fn next_sum_slot(tx: &Connection, view_id: i64) -> rusqlite::Result<i64> {
    let largest: Option<i64> = tx.query_row(
        "SELECT MAX(dimension_id) FROM (
            SELECT dimension_id FROM dimension_guide_lines WHERE view_id=?1 AND dimension_id>=?2
            UNION ALL
            SELECT dimension_id FROM dimension_guide_set_lines WHERE view_id=?1 AND dimension_id>=?2)",
        params![view_id, SUM_SLOT_BASE],
        |r| r.get(0),
    )?;
    Ok(largest.map_or(SUM_SLOT_BASE, |slot| slot + 1))
}

/// The specs of a view's lines: the Original's, or a set's effective ones (`set_id`): the
/// Original's it does not leave out (its line changes applied) and its own.
fn view_specs(
    tx: &Connection,
    set_id: Option<i64>,
    view_id: i64,
) -> rusqlite::Result<Vec<GuideLineSpec>> {
    let mut stmt =
        tx.prepare("SELECT id,dimension_id,spec FROM dimension_guide_lines WHERE view_id=?1")?;
    let originals = stmt
        .query_map([view_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(set_id) = set_id else {
        return originals.iter().map(|(_, _, s)| parsed_spec(s)).collect();
    };
    let left_out = |entity: &str, id: i64| -> rusqlite::Result<bool> {
        tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM dimension_guide_set_changes WHERE set_id=?1 AND entity=?2 AND target_id=?3 AND left_out=1)",
            params![set_id, entity, id],
            |r| r.get(0),
        )
    };
    let mut out = Vec::new();
    if !left_out("view", view_id)? {
        for (id, dimension_id, spec) in originals {
            if left_out("line", id)?
                || (dimension_id < SUM_SLOT_BASE && left_out("dimension", dimension_id)?)
            {
                continue;
            }
            let changed: Option<String> = tx
                .query_row(
                    "SELECT spec FROM dimension_guide_set_changes WHERE set_id=?1 AND entity='line' AND target_id=?2 AND spec IS NOT NULL",
                    params![set_id, id],
                    |r| r.get(0),
                )
                .optional()?;
            out.push(parsed_spec(changed.as_deref().unwrap_or(&spec))?);
        }
    }
    let mut stmt =
        tx.prepare("SELECT spec FROM dimension_guide_set_lines WHERE set_id=?1 AND view_id=?2")?;
    for spec in stmt.query_map(params![set_id, view_id], |r| r.get::<_, String>(0))? {
        out.push(parsed_spec(&spec?)?);
    }
    Ok(out)
}

/// LA6 (a), rule 4: a sum line of one list alone, extent, Outside, on the parts line's side, at
/// the smallest row past it no Outside line of the view (the set's effective view) holds.
fn total_sum_spec(
    tx: &Connection,
    set_id: Option<i64>,
    view_id: i64,
    parts: &GuideLineSpec,
    dimension_id: i64,
) -> rusqlite::Result<GuideLineSpec> {
    let held = view_specs(tx, set_id, view_id)?;
    let mut row = parts.row + 1;
    while held
        .iter()
        .any(|s| s.side == parts.side && s.row == row && s.placement() == LinePlacement::Outside)
    {
        row += 1;
    }
    let mut spec = GuideLineSpec::extent(parts.side);
    spec.row = row;
    spec.sum_of = vec![dimension_id];
    Ok(spec)
}

/// LA6 (a)-(e) (CR36, book 08D §21 rules 2 and 4): once ever, at a store open, every parts line
/// that shows its total (the Original's, a set's change of one, a set's own) has `total` set false
/// and a sum line of that list alone beside it, so every guide shows what it showed; a set that did
/// not show the Original's total leaves the new sum line out. Gap lines are not written (an absent
/// placement reads Across). The views it changed have their lines snapshot blanked (GS.7 reads `''`
/// as equal), so only the layout version (`redraw_shape`) recomposes their drawings.
pub fn ensure_lines_across_and_sums(conn: &Connection) -> rusqlite::Result<()> {
    let tx = conn.unchecked_transaction()?;
    let done: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?1)",
        [LINES_SWITCHED_FLAG],
        |r| r.get(0),
    )?;
    if done {
        return Ok(());
    }
    let mut sums = 0usize;
    let mut views = BTreeSet::new();

    // The Original's parts lines as they were before the switch.
    let mut stmt = tx.prepare(
        "SELECT id,view_id,dimension_id,spec FROM dimension_guide_lines WHERE dimension_id<?1 ORDER BY id",
    )?;
    let originals = stmt
        .query_map([SUM_SLOT_BASE], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .map(|(id, view, dimension, spec)| Ok((id, view, dimension, parsed_spec(&spec)?)))
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(stmt);

    // (1) Each Original total: `total` false and an Original sum line; the sets that did not show
    // it (their change turned it off, or they leave the line, its dimension or its view out) leave
    // the sum line out.
    for (id, view_id, dimension_id, spec) in originals.iter().filter(|o| shows_total(&o.3)) {
        tx.execute(
            "UPDATE dimension_guide_lines SET spec=json_set(spec,'$.total',json('false')) WHERE id=?1",
            [id],
        )?;
        let sum = total_sum_spec(&tx, None, *view_id, spec, *dimension_id)?;
        let slot = next_sum_slot(&tx, *view_id)?;
        let position: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position),-1)+1 FROM dimension_guide_lines WHERE view_id=?1",
            [view_id],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT INTO dimension_guide_lines(view_id,dimension_id,position,spec) VALUES (?1,?2,?3,?4)",
            params![view_id, slot, position, spec_text(&sum)?],
        )?;
        let sum_id = tx.last_insert_rowid();
        tx.execute(
            "INSERT OR IGNORE INTO dimension_guide_set_changes(set_id,entity,target_id,left_out)
             SELECT DISTINCT set_id,'line',?1,1 FROM dimension_guide_set_changes
             WHERE (entity='line' AND target_id=?2 AND (left_out=1 OR json_extract(spec,'$.total')=0))
                OR (entity='dimension' AND target_id=?3 AND left_out=1)
                OR (entity='view' AND target_id=?4 AND left_out=1)",
            params![sum_id, id, dimension_id, view_id],
        )?;
        sums += 1;
        views.insert(*view_id);
    }

    // (2) Each set change of an Original parts line that shows the total: `total` false; when the
    // Original did not show it, the set gets its own sum line.
    let mut stmt = tx.prepare(
        "SELECT set_id,target_id,spec FROM dimension_guide_set_changes
         WHERE entity='line' AND spec IS NOT NULL ORDER BY set_id,target_id",
    )?;
    let changes = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(stmt);
    for (set_id, target_id, text) in changes {
        let spec = parsed_spec(&text)?;
        if !shows_total(&spec) {
            continue;
        }
        tx.execute(
            "UPDATE dimension_guide_set_changes SET spec=json_set(spec,'$.total',json('false')) WHERE set_id=?1 AND entity='line' AND target_id=?2",
            params![set_id, target_id],
        )?;
        let Some((_, view_id, dimension_id, original)) =
            originals.iter().find(|o| o.0 == target_id)
        else {
            continue;
        };
        views.insert(*view_id);
        if shows_total(original) {
            continue;
        }
        let sum = total_sum_spec(&tx, Some(set_id), *view_id, &spec, *dimension_id)?;
        insert_set_sum(&tx, set_id, *view_id, &sum)?;
        sums += 1;
    }

    // (3) Each set's own parts line that shows the total: `total` false and a set sum line.
    let mut stmt = tx.prepare(
        "SELECT id,set_id,view_id,dimension_id,spec FROM dimension_guide_set_lines WHERE dimension_id<?1 ORDER BY id",
    )?;
    let own = stmt
        .query_map([SUM_SLOT_BASE], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(stmt);
    for (id, set_id, view_id, dimension_id, text) in own {
        let spec = parsed_spec(&text)?;
        if !shows_total(&spec) {
            continue;
        }
        tx.execute(
            "UPDATE dimension_guide_set_lines SET spec=json_set(spec,'$.total',json('false')) WHERE id=?1",
            [id],
        )?;
        let sum = total_sum_spec(&tx, Some(set_id), view_id, &spec, dimension_id)?;
        insert_set_sum(&tx, set_id, view_id, &sum)?;
        sums += 1;
        views.insert(view_id);
    }

    // (c) GS.7 reads a blank snapshot as equal: the switch alone redraws nothing.
    for view_id in &views {
        tx.execute(
            "UPDATE illustrations SET lines_snapshot='' WHERE view_id=?1",
            [view_id],
        )?;
    }
    tx.execute(
        "INSERT INTO settings(key,value) VALUES (?1,'done')",
        [LINES_SWITCHED_FLAG],
    )?;
    tx.commit()?;
    if sums > 0 || !views.is_empty() {
        tracing::info!(
            target: "psm::guide",
            "guide.lines_switched sums={sums} views={}",
            views.len()
        );
    }
    Ok(())
}

fn insert_set_sum(
    tx: &Connection,
    set_id: i64,
    view_id: i64,
    spec: &GuideLineSpec,
) -> rusqlite::Result<()> {
    let slot = next_sum_slot(tx, view_id)?;
    let position: i64 = tx.query_row(
        "SELECT COALESCE(MAX(position),-1)+1 FROM dimension_guide_set_lines WHERE set_id=?1 AND view_id=?2",
        params![set_id, view_id],
        |r| r.get(0),
    )?;
    tx.execute(
        "INSERT INTO dimension_guide_set_lines(set_id,view_id,dimension_id,position,spec) VALUES (?1,?2,?3,?4,?5)",
        params![set_id, view_id, slot, position, spec_text(spec)?],
    )?;
    Ok(())
}

/// DF3 (CR12): why an item's clearing waits for a new publish (`product_gone` | `images_missing`),
/// the session's `published_seq` then, and the missing count the health text names.
pub fn ensure_retention_columns(conn: &Connection) -> rusqlite::Result<()> {
    for (column, definition) in [
        ("blocked_reason", "TEXT"),
        ("blocked_seq", "INTEGER"),
        ("blocked_missing", "INTEGER"),
    ] {
        if !has_column(conn, "item_retention", column)? {
            conn.execute(
                &format!("ALTER TABLE item_retention ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
    }
    Ok(())
}

/// MG3 (book 09D MC-MG10 (c), MC-MG13; master plan §4.4): the write-once shop-pictures fact on
/// `item_retention` and the `work_items` table. The fact is backfilled once, in the step that adds
/// the column: an adopted item (`origin = linked`) whose pictures were read and that has at least
/// one recorded picture. Later opens find the column and change nothing.
pub fn ensure_work_tables(conn: &Connection) -> rusqlite::Result<()> {
    if !has_column(conn, "item_retention", "shop_pictures_at")? {
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "ALTER TABLE item_retention ADD COLUMN shop_pictures_at INTEGER",
            [],
        )?;
        tx.execute(
            "UPDATE item_retention SET shop_pictures_at = remote_checked_at \
             WHERE remote_checked_at IS NOT NULL \
             AND item_id IN (SELECT id FROM items WHERE origin='linked') \
             AND EXISTS (SELECT 1 FROM archived_images a WHERE a.item_id = item_retention.item_id)",
            [],
        )?;
        tx.commit()?;
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS work_items (
            item_id INTEGER PRIMARY KEY,
            task_first_at INTEGER,
            task_last_at INTEGER,
            work_ref TEXT,
            work_ref_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS work_instance (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            instance_id TEXT NOT NULL,
            launched_at INTEGER NOT NULL
        );",
    )?;
    // MG7 (MC-MG12 §2–§3, R-MG8): the photographer frozen at confirmation, and the completion
    // outbox (the id is the delivery order).
    if !has_column(conn, "publish_items", "frozen_worker")? {
        conn.execute(
            "ALTER TABLE publish_items ADD COLUMN frozen_worker TEXT",
            [],
        )?;
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS work_completions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER,
            item_id INTEGER,
            session_ref TEXT NOT NULL,
            worker_id TEXT NOT NULL,
            item_ref TEXT NOT NULL,
            work_ref TEXT,
            untracked INTEGER NOT NULL,
            state TEXT NOT NULL,
            attempts INTEGER NOT NULL DEFAULT 0,
            next_at INTEGER NOT NULL,
            held_reason TEXT,
            result TEXT,
            final_at INTEGER,
            created_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS work_completions_due ON work_completions(state, id);
        CREATE INDEX IF NOT EXISTS work_completions_final ON work_completions(state, final_at);",
    )
}

/// CR8 ET1, ET3: the property rules of shooting templates (five tables, `IF NOT EXISTS`, on every
/// open; no numbered migration). An older build never reads them. `template_rule_shots` ids start
/// at `RULE_SHOT_ID_BASE` (2^40): `sqlite_sequence` is seeded once, so an added shot's id is never
/// reused and never equals a type container's rowid.
pub fn ensure_template_rule_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS template_rules (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        template_id INTEGER NOT NULL,
        position INTEGER NOT NULL,
        name TEXT,
        auto_name TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS template_rule_conditions (
        id INTEGER PRIMARY KEY,
        rule_id INTEGER NOT NULL,
        position INTEGER NOT NULL,
        integration TEXT NOT NULL,
        key TEXT NOT NULL,
        kind TEXT NOT NULL,
        test TEXT NOT NULL,
        rule_values TEXT NOT NULL DEFAULT '[]',
        unit TEXT
    );
    CREATE TABLE IF NOT EXISTS template_rule_changes (
        rule_id INTEGER NOT NULL,
        container_id INTEGER NOT NULL,
        left_out INTEGER NOT NULL DEFAULT 0,
        split INTEGER,
        shape TEXT,
        zoom INTEGER,
        frame_x INTEGER,
        frame_y INTEGER,
        PRIMARY KEY (rule_id, container_id)
    );
    CREATE TABLE IF NOT EXISTS template_rule_shots (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        rule_id INTEGER NOT NULL,
        example_file TEXT,
        name TEXT,
        description TEXT,
        split INTEGER NOT NULL DEFAULT 0,
        shape TEXT,
        zoom INTEGER NOT NULL DEFAULT 0,
        frame_x INTEGER,
        frame_y INTEGER,
        final_after INTEGER,
        final_rank INTEGER NOT NULL DEFAULT 0,
        shoot_after INTEGER,
        shoot_rank INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS session_template_rules (
        session_id INTEGER PRIMARY KEY,
        rule_id INTEGER,
        slots TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS template_comparisons (
        template_id INTEGER NOT NULL,
        rule_id INTEGER NOT NULL DEFAULT 0,
        container_id INTEGER NOT NULL,
        other_template_id INTEGER NOT NULL,
        other_rule_id INTEGER NOT NULL DEFAULT 0,
        other_container_id INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        PRIMARY KEY (template_id, rule_id, container_id)
    );",
    )?;
    conn.execute(
        "INSERT INTO sqlite_sequence(name, seq) SELECT 'template_rule_shots', ?1 \
         WHERE NOT EXISTS (SELECT 1 FROM sqlite_sequence WHERE name='template_rule_shots')",
        [psm_core::mechanisms::template::RULE_SHOT_ID_BASE - 1],
    )?;
    // CR10 ET6: a set's own final and shooting order (JSON arrays of shot ids; NULL = follows
    // the Original), added to an older database's table.
    for column in ["final_order", "shoot_order"] {
        if !has_column(conn, "template_rules", column)? {
            conn.execute(
                &format!("ALTER TABLE template_rules ADD COLUMN {column} TEXT"),
                [],
            )?;
        }
    }
    // NC8 (CR19): the exact test when `test` holds an older build's readable stand-in (NULL = `test`
    // is exact), added to an older database's table.
    if !has_column(conn, "template_rule_conditions", "test_exact")? {
        conn.execute(
            "ALTER TABLE template_rule_conditions ADD COLUMN test_exact TEXT",
            [],
        )?;
    }
    // OP1 (CR20): a set's own example file, name and description of a type shot (NULL = the
    // Original's), added to an older database's table.
    for column in ["example_file", "name", "description"] {
        if !has_column(conn, "template_rule_changes", column)? {
            conn.execute(
                &format!("ALTER TABLE template_rule_changes ADD COLUMN {column} TEXT"),
                [],
            )?;
        }
    }
    // NE6 (MC-ND9 §1): a set's look of a type shot (NULL = the type shot's, 0 = no look) and of
    // an added shot (NULL = none).
    for table in ["template_rule_changes", "template_rule_shots"] {
        if !has_column(conn, table, "look_id")? {
            conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN look_id INTEGER"),
                [],
            )?;
        }
    }
    Ok(())
}

/// QP2 (CR14): the quick pictures kept at exposures (additive, `IF NOT EXISTS` on every open; no
/// numbered migration). Each row's file is `<data root>/quick/<exposure_id>.jpg`.
pub fn ensure_quick_pictures(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS quick_pictures (
        exposure_id INTEGER PRIMARY KEY,
        file TEXT NOT NULL,
        width INTEGER NOT NULL,
        height INTEGER NOT NULL,
        seq INTEGER NOT NULL,
        age_ms INTEGER NOT NULL,
        created_at INTEGER NOT NULL
    )",
    )
}

/// QF1 (CR16): the framings held on exposures' quick pictures (additive, `IF NOT EXISTS` on every
/// open; no numbered migration). `values_json` is the serde form of `CompositionValues`.
pub fn ensure_held_framings(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS held_framings (
        exposure_id INTEGER PRIMARY KEY,
        values_json TEXT NOT NULL,
        revision INTEGER NOT NULL,
        photo_id INTEGER,
        photo_revision INTEGER,
        updated_at INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS held_framings_updated_at ON held_framings(updated_at);",
    )
}

/// SC1 (master plan §4.4; book `10M` MC-SR7): the studio's sets, the plates and their sources, the
/// arms; `camera_exposures.kind` (`plate` or NULL); and `camera_deliveries.outcome` accepting
/// `plate`. SQLite cannot widen a CHECK list in place, so the table is rebuilt once, inside one
/// transaction: every row is copied as it is (the column order of 006 is kept) and the six indexes
/// of 006 and 023 are made again. The rebuild runs only while the stored definition does not name
/// `'plate'`, so a second open changes nothing.
pub fn ensure_studio_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS studio_sets (
            id INTEGER PRIMARY KEY, name TEXT NOT NULL, active INTEGER NOT NULL DEFAULT 0,
            rev INTEGER NOT NULL DEFAULT 1, set_region TEXT, reference_white TEXT,
            even_background INTEGER NOT NULL DEFAULT 0,
            methods TEXT NOT NULL DEFAULT '[\"surround\"]', created_at INTEGER NOT NULL
        );
        CREATE UNIQUE INDEX IF NOT EXISTS studio_sets_one_active ON studio_sets(active) WHERE active=1;
        CREATE TABLE IF NOT EXISTS plates (
            id INTEGER PRIMARY KEY, set_id INTEGER NOT NULL, shot_key TEXT,
            kind TEXT NOT NULL CHECK (kind IN ('wide', 'shot')), file TEXT NOT NULL,
            raw_hash TEXT NOT NULL, camera_key TEXT, focal_mm REAL, captured_at INTEGER NOT NULL,
            superseded_by INTEGER
        );
        CREATE INDEX IF NOT EXISTS plates_set ON plates(set_id, kind, superseded_by);
        CREATE TABLE IF NOT EXISTS plate_sources (
            path TEXT PRIMARY KEY, raw_hash TEXT NOT NULL, plate_id INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS plate_sources_plate ON plate_sources(plate_id);
        CREATE TABLE IF NOT EXISTS plate_arms (
            id INTEGER PRIMARY KEY, set_id INTEGER NOT NULL, session_id INTEGER NOT NULL,
            armed_at INTEGER NOT NULL, ended_at INTEGER,
            ended_by TEXT CHECK (ended_by IN ('exposure', 'expired', 'cancel', 'session'))
        );
        CREATE INDEX IF NOT EXISTS plate_arms_open ON plate_arms(ended_at, id);
        CREATE INDEX IF NOT EXISTS plate_arms_ended_by ON plate_arms(ended_by, id);",
    )?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS plate_registrations (
            photo_id INTEGER NOT NULL, plate_id INTEGER NOT NULL, key TEXT NOT NULL,
            outcome TEXT NOT NULL CHECK (outcome IN ('registered','stale','unregistrable')),
            h TEXT, rms REAL, inliers INTEGER NOT NULL, matches INTEGER NOT NULL,
            at INTEGER NOT NULL, PRIMARY KEY(photo_id,plate_id)
        );
        CREATE INDEX IF NOT EXISTS plate_registrations_plate ON plate_registrations(plate_id,photo_id);",
    )?;
    for column in ["plate_w", "plate_h", "photo_w", "photo_h"] {
        if !has_column(conn, "plate_registrations", column)? {
            conn.execute(
                &format!("ALTER TABLE plate_registrations ADD COLUMN {column} INTEGER"),
                [],
            )?;
        }
    }
    if !has_column(conn, "camera_exposures", "kind")? {
        conn.execute_batch(
            "ALTER TABLE camera_exposures ADD COLUMN kind TEXT CHECK (kind IN ('plate'));",
        )?;
    }
    let deliveries: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name='camera_deliveries'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if deliveries.is_some_and(|sql| !sql.contains("'plate'")) {
        conn.execute_batch(
            "SAVEPOINT studio_deliveries;
            CREATE TABLE camera_deliveries_sc1 (
                id INTEGER PRIMARY KEY,
                exposure_id INTEGER,
                camera_filename TEXT NOT NULL,
                file_key TEXT NOT NULL,
                sha256 TEXT NOT NULL,
                size INTEGER NOT NULL,
                via TEXT NOT NULL CHECK (via IN ('cable', 'wireless')),
                completed_at INTEGER NOT NULL,
                association TEXT NOT NULL CHECK (association IN ('filename', 'stem', 'fifo', 'none')),
                outcome TEXT NOT NULL CHECK (outcome IN ('photo', 'duplicate', 'renamed_photo', 'plate')),
                session_id INTEGER,
                written_path TEXT NOT NULL,
                final_path TEXT NOT NULL,
                state TEXT NOT NULL CHECK (state IN ('pending', 'done')),
                created_at INTEGER NOT NULL
            );
            INSERT INTO camera_deliveries_sc1(id,exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at)
                SELECT id,exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at FROM camera_deliveries;
            DROP TABLE camera_deliveries;
            ALTER TABLE camera_deliveries_sc1 RENAME TO camera_deliveries;
            CREATE INDEX IF NOT EXISTS camera_deliveries_file_key ON camera_deliveries(file_key);
            CREATE INDEX IF NOT EXISTS camera_deliveries_final_path ON camera_deliveries(final_path);
            CREATE INDEX IF NOT EXISTS camera_deliveries_written_path ON camera_deliveries(written_path);
            CREATE INDEX IF NOT EXISTS camera_deliveries_exposure ON camera_deliveries(exposure_id);
            CREATE INDEX IF NOT EXISTS camera_deliveries_session ON camera_deliveries(session_id);
            CREATE INDEX IF NOT EXISTS camera_deliveries_state_completed ON camera_deliveries(state, completed_at);
            RELEASE studio_deliveries;",
        )?;
    }
    // SC3 (master plan §4.4; book `10L` §Domain model, `10M` MC-SR9): the set's roller kinds and
    // each photo's clean-up row (here: its set, switch, marks and revision; later phases add the
    // decision columns), and the shot clean-up presets (JSON `CleanupPreset`; NULL = all on, and
    // on a set's change of a type shot NULL = the type shot's, `null` = all on).
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS roller_kinds (
            id INTEGER PRIMARY KEY, set_id INTEGER NOT NULL, name TEXT NOT NULL,
            role TEXT NOT NULL DEFAULT 'roller' CHECK (role IN ('roller')),
            height_mm REAL NOT NULL, finders TEXT NOT NULL DEFAULT '[]',
            params TEXT NOT NULL DEFAULT '{}', threshold REAL NOT NULL DEFAULT 0.8,
            rev INTEGER NOT NULL DEFAULT 1
        );
        CREATE INDEX IF NOT EXISTS roller_kinds_set ON roller_kinds(set_id, id);
        CREATE TABLE IF NOT EXISTS photo_cleanup (
            photo_id INTEGER PRIMARY KEY, set_id INTEGER, enabled INTEGER NOT NULL DEFAULT 1,
            marks TEXT NOT NULL DEFAULT '[]', rev INTEGER NOT NULL DEFAULT 1
        );",
    )?;
    for table in [
        "template_containers",
        "template_rule_changes",
        "template_rule_shots",
    ] {
        if !has_column(conn, table, "cleanup")? {
            conn.execute(&format!("ALTER TABLE {table} ADD COLUMN cleanup TEXT"), [])?;
        }
    }
    // SC4 (master plan §4.4; book `10M` MC-SR10 §1): the photo's decisions — their key, the
    // decision file's SHA-256, status and reasons (MC-SR12), the accepted regions as shown, the
    // methods chosen, the plates and calibration used, the engine, and when they were written.
    for (column, definition) in [
        ("decision_key", "TEXT"),
        ("result_hash", "TEXT"),
        (
            "status",
            "TEXT CHECK (status IN ('none_found','applied','check'))",
        ),
        ("reasons", "TEXT NOT NULL DEFAULT '[]'"),
        ("found", "TEXT NOT NULL DEFAULT '[]'"),
        ("methods", "TEXT NOT NULL DEFAULT '[]'"),
        ("plate_id", "INTEGER"),
        ("wide_plate_id", "INTEGER"),
        ("calibration_rev", "INTEGER"),
        ("engine", "TEXT"),
        ("updated_at", "INTEGER"),
    ] {
        if !has_column(conn, "photo_cleanup", column)? {
            conn.execute(
                &format!("ALTER TABLE photo_cleanup ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
    }
    if !has_column(conn, "photo_cleanup", "even_override")? {
        conn.execute(
            "ALTER TABLE photo_cleanup ADD COLUMN even_override INTEGER",
            [],
        )?;
    }
    // SC6 (master plan §4.4; book `10M` MC-SR11 §5–§6): pinned at a publish confirmation with the
    // effective evening then; the following rows of a set are found by `(set_id, pinned)`.
    for (column, definition) in [
        ("pinned", "INTEGER NOT NULL DEFAULT 0"),
        ("pinned_evening", "INTEGER"),
    ] {
        if !has_column(conn, "photo_cleanup", column)? {
            conn.execute(
                &format!("ALTER TABLE photo_cleanup ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
    }
    conn.execute(
        "CREATE INDEX IF NOT EXISTS photo_cleanup_following ON photo_cleanup(set_id, pinned)",
        [],
    )?;
    // SC7 (master plan §4.4; book `10L` §Domain model, MC-SR5): each set's contact-shadow
    // calibration, one row per revision (JSON `ContactShadow`, radius at analysis size).
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS studio_calibration (
            set_id INTEGER NOT NULL, rev INTEGER NOT NULL, contact_shadow TEXT NOT NULL,
            PRIMARY KEY(set_id, rev)
        );",
    )?;
    Ok(())
}
