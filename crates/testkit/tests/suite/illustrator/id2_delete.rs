//! ID2·U4 (KG.3, M-DI7): what deleting a session and clearing an item do to the illustrator's rows
//! and files. The reference a view keeps (Keep as guide) belongs to the guide and stays.

use psm_integrations::session_delete;
use psm_testkit::TestApp;
use rusqlite::{Connection, params};
use std::path::PathBuf;

use crate::p62_retention_after_publish::{clear_all, published, shop_app};

const DAY: i64 = 86_400_000;

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn file(a: &TestApp, folder: &str, sha: &str, ext: &str) -> PathBuf {
    let path = a
        .app
        .paths
        .root
        .join(folder)
        .join(&sha[..2])
        .join(format!("{sha}.{ext}"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    path
}

/// A stand-in content name for `tag` (hex, unique per tag).
fn sha(tag: &str) -> String {
    let hex: String = tag.bytes().map(|b| format!("{b:02x}")).collect();
    format!("{hex:0<64}")
}

/// Two views drawn from one photo of the session: one drawing row (drawing + other attempt PNGs)
/// and two illustrations with their WebPs. Returns every file written.
fn illustrated(a: &TestApp, session: i64, item: i64, tag: &str, drawing: &str) -> Vec<PathBuf> {
    let conn = db(a);
    let other = sha(&format!("{tag}-other"));
    conn.execute(
        "INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,drawing_sha,other_sha,\
         source,check_outcome,created_at) VALUES (?1,?2,1,?3,?4,'styled','findings',1)",
        params![session, item, drawing, other],
    )
    .unwrap();
    let drawing_id = conn.last_insert_rowid();
    let mut files = vec![
        file(a, "illustrations", drawing, "png"),
        file(a, "illustrations", &other, "png"),
    ];
    for view in [1_i64, 2] {
        let webp = sha(&format!("{tag}-webp-{view}"));
        conn.execute(
            "INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,\
             webp_sha,changed_at) VALUES (?1,?2,?3,?4,1,'to_check',?5,1)",
            params![session, item, view, drawing_id, webp],
        )
        .unwrap();
        files.push(file(a, "illustrations", &webp, "webp"));
    }
    for f in &files {
        std::fs::write(f, b"illustration").unwrap();
    }
    files
}

/// A reference kept for view 1 (from one of the illustrations), its file in `GuideFiles`.
fn kept_reference(a: &TestApp) -> PathBuf {
    let drawing = sha("reference");
    db(a)
        .execute(
            "INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at,\
             from_illustration_id) VALUES (1,?1,'{}',1,1)",
            [&drawing],
        )
        .unwrap();
    let path = file(a, "dimension_guide", &drawing, "webp");
    std::fs::write(&path, b"reference").unwrap();
    path
}

fn rows(a: &TestApp, table: &str, session: i64) -> i64 {
    db(a)
        .query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE session_id=?1"),
            [session],
            |r| r.get(0),
        )
        .unwrap()
}

fn references(a: &TestApp) -> i64 {
    db(a)
        .query_row("SELECT COUNT(*) FROM dimension_guide_references", [], |r| {
            r.get(0)
        })
        .unwrap()
}

fn local_session(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, session) = a.items().create_local(sku, sku, "object", None).unwrap();
    (session.session.id, item.id)
}

#[test]
fn id2_c28a_session_delete_drops_illustrations_and_keeps_the_reference() {
    let a = TestApp::with_research().unwrap();
    let (gone, item) = local_session(&a, "ILL-1");
    let (kept, kept_item) = local_session(&a, "ILL-2");
    let files = illustrated(&a, gone, item, "gone", &sha("gone-drawing"));
    let other_files = illustrated(&a, kept, kept_item, "kept", &sha("kept-drawing"));
    let reference = kept_reference(&a);

    session_delete::delete(&a.app.handles(), gone).unwrap();

    assert_eq!(rows(&a, "illustrations", gone), 0);
    assert_eq!(rows(&a, "illustration_drawings", gone), 0);
    assert!(
        files.iter().all(|f| !f.exists()),
        "the session's files are gone"
    );
    assert_eq!(references(&a), 1, "the reference row stays");
    assert!(reference.is_file(), "the reference file stays");
    assert_eq!(rows(&a, "illustrations", kept), 2);
    assert!(
        other_files.iter().all(|f| f.is_file()),
        "the other session is untouched"
    );
}

#[test]
fn id2_c28b_retention_clears_the_items_illustrations() {
    let a = shop_app();
    let it = published(&a, "ILL-R", 1, 0);
    let files = illustrated(
        &a,
        it.session,
        it.item,
        "retained",
        &sha("retained-drawing"),
    );
    let reference = kept_reference(&a);

    a.clock.advance(4 * DAY + 60_000);
    clear_all(&a);

    assert!(
        a.store()
            .item_retention(it.item)
            .unwrap()
            .cleared_at
            .is_some(),
        "the item was cleared"
    );
    assert_eq!(rows(&a, "illustrations", it.session), 0);
    assert_eq!(rows(&a, "illustration_drawings", it.session), 0);
    assert!(
        files.iter().all(|f| !f.exists()),
        "the item's files are gone"
    );
    assert_eq!(references(&a), 1);
    assert!(reference.is_file());
}

#[test]
fn id2_c28c_a_shared_drawing_file_stays_while_referenced() {
    let a = TestApp::with_research().unwrap();
    let (gone, item) = local_session(&a, "ILL-S1");
    let (kept, kept_item) = local_session(&a, "ILL-S2");
    let shared = sha("shared-drawing");
    illustrated(&a, gone, item, "s1", &shared);
    illustrated(&a, kept, kept_item, "s2", &shared);
    let shared_png = file(&a, "illustrations", &shared, "png");
    assert!(shared_png.is_file());

    session_delete::delete(&a.app.handles(), gone).unwrap();

    assert_eq!(rows(&a, "illustration_drawings", gone), 0);
    assert!(
        shared_png.is_file(),
        "still referenced by the other session's drawing"
    );
    session_delete::delete(&a.app.handles(), kept).unwrap();
    assert!(!shared_png.exists(), "gone once no row references it");
}
