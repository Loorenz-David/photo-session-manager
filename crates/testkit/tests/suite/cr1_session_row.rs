use psm_core::domain::{photo::Classification, session::ListFilter};
use psm_testkit::TestApp;

fn list_row(app: &TestApp, id: i64) -> psm_core::domain::session::SessionRow {
    app.sessions()
        .list(ListFilter::All, None)
        .unwrap()
        .groups
        .into_iter()
        .flat_map(|group| group.rows)
        .find(|row| row.id == id)
        .unwrap()
}

#[test]
fn cr1_c1a_arranged_main_row_matches_list() {
    let app = TestApp::new().unwrap();
    let id = app
        .items()
        .create_local("C1", "Chair", "object", None)
        .unwrap()
        .1
        .session
        .id;
    let photo = app.add_photo(id, "chair.arw").unwrap();
    app.review()
        .classify(photo.id, Classification::Main)
        .unwrap();
    app.sessions().arrange(id).unwrap();
    assert_eq!(app.sessions().row(id).unwrap().unwrap(), list_row(&app, id));
}

#[test]
fn cr1_c1d_unassigned_and_missing_have_no_row() {
    let app = TestApp::new().unwrap();
    assert_eq!(app.sessions().row(1).unwrap(), None);
    assert_eq!(app.sessions().row(999_999).unwrap(), None);
}

#[test]
fn cr1_c1b_late_photo_changes_match_list() {
    let app = TestApp::new().unwrap();
    let id = app
        .items()
        .create_local("C2", "Table", "object", None)
        .unwrap()
        .1
        .session
        .id;
    app.mark_published(id).unwrap();
    app.add_photo(id, "late.arw").unwrap();
    let list = list_row(&app, id);
    let one = app.sessions().row(id).unwrap().unwrap();
    assert!(one.changes.is_some());
    assert_eq!(one.changes, list.changes);
    assert_eq!(one, list);
}

#[test]
fn cr1_c1c_shop_only_archived_row_matches_list() {
    use psm_core::{domain::storage::ArchivedImage, ports::clock::Clock};
    use psm_testkit::fake_commerce::fake_image_url;
    let app = TestApp::with_fake_shop().unwrap();
    let product = app.fake_shop().add_product("S3", "Sideboard", None);
    let item = psm_core::services::items::ItemsService::new(app.store(), app.clock.as_ref())
        .with_commerce(Some(app.fake_shop()))
        .adopt(&product)
        .unwrap();
    let session = app.sessions().create(item.id).unwrap();
    let image = ArchivedImage {
        role: "gallery".into(),
        position: 1,
        media_id: "cover-3".into(),
        url: fake_image_url("cover-3"),
        bytes: None,
    };
    app.store()
        .set_remote_record(item.id, &[image], app.clock.now_ms(), false)
        .unwrap();
    let id = session.session.id;
    let list = app
        .sessions()
        .with_remote(app.remote())
        .list(ListFilter::All, None)
        .unwrap()
        .groups
        .into_iter()
        .flat_map(|group| group.rows)
        .find(|row| row.id == id)
        .unwrap();
    let one = app
        .sessions()
        .with_remote(app.remote())
        .row(id)
        .unwrap()
        .unwrap();
    assert_eq!(one.label, psm_core::domain::session::RowLabel::Archived);
    assert_eq!(
        one.status,
        psm_core::domain::session::SessionStatus::Published
    );
    assert_eq!(one.cover_preview_path, list.cover_preview_path);
    assert_eq!(one, list);
}
