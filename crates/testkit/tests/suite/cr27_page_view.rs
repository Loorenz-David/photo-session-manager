//! CR27·U1 (PV1): the page view's photos are the publish rule's own derivation (`frozen_main`).
use psm_core::{
    domain::photo::{Classification as C, NewPhoto, PhotoSource},
    mechanisms::hash::sha256_file,
    ports::clock::Clock,
};
use psm_testkit::TestApp;
use std::fs;

fn app() -> TestApp {
    let a = TestApp::with_fake_shop().unwrap();
    a.clock.advance(1_761_350_400_000);
    a
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, "Oak chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id
}
/// A photo stored through the store, then classified through the review service.
fn photo(a: &TestApp, session_id: i64, name: &str, captured_at: i64, class: C) -> i64 {
    let folder = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(format!("{name}.ARW"));
    fs::write(&path, name.as_bytes()).unwrap();
    let p = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: path.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&path).unwrap()),
            captured_at: Some(captured_at),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    if class != C::Unreviewed {
        a.review().classify(p.id, class).unwrap();
    }
    p.id
}

/// The session of C1(a): Main M1 (position 2), M2 (1), M3 (3); unreviewed U1 (t = 10), U2
/// (t = 20); condition K1, K2; a deleted D1. Returns (session, [M1, M2, M3, U1, U2]).
fn fixture(a: &TestApp) -> (i64, [i64; 5]) {
    let s = session(a, "S27");
    // U2 is stored before U1 so the id order differs from the capture order.
    let u2 = photo(a, s, "u2", 20, C::Unreviewed);
    let m1 = photo(a, s, "m1", 1, C::Main);
    let m2 = photo(a, s, "m2", 2, C::Main);
    let m3 = photo(a, s, "m3", 3, C::Main);
    let u1 = photo(a, s, "u1", 10, C::Unreviewed);
    photo(a, s, "k1", 4, C::Condition);
    photo(a, s, "k2", 5, C::Condition);
    let d1 = photo(a, s, "d1", 6, C::Main);
    a.review().delete(d1).unwrap();
    // M2 to position 1: M2 (1), M1 (2), M3 (3).
    a.review().reorder(m2, 1).unwrap();
    (s, [m1, m2, m3, u1, u2])
}

#[test]
fn cr27_c1a_page_photos_are_main_in_order_then_unreviewed() {
    let a = app();
    let (s, [m1, m2, m3, u1, u2]) = fixture(&a);
    let page = a.app.publish.as_ref().unwrap().page_photos(s).unwrap();
    assert_eq!(page, vec![m2, m1, m3, u1, u2]);
}

#[test]
fn cr27_c1b_page_photos_equal_the_confirmations_main() {
    let a = app();
    let (s, _) = fixture(&a);
    let publish = a.app.publish.as_ref().unwrap();
    let preview = publish.preview(&[s]).unwrap();
    assert!(!preview.items[0].details_only);
    assert_eq!(publish.page_photos(s).unwrap(), preview.items[0].main);
}

#[test]
fn cr27_c1c_no_page_photos_without_main_or_unreviewed() {
    let a = app();
    let only_condition = session(&a, "S28");
    photo(&a, only_condition, "k1", 1, C::Condition);
    photo(&a, only_condition, "k2", 2, C::Condition);
    let empty = session(&a, "S29");
    let publish = a.app.publish.as_ref().unwrap();
    assert_eq!(
        publish.page_photos(only_condition).unwrap(),
        Vec::<i64>::new()
    );
    assert_eq!(publish.page_photos(empty).unwrap(), Vec::<i64>::new());
}
