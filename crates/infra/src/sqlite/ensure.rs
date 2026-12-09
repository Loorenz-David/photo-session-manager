//! App-owned research columns, installed after the numbered migrations on every open.

use rusqlite::Connection;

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
    CREATE INDEX IF NOT EXISTS research_feedback_step ON research_feedback(step_token);",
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
