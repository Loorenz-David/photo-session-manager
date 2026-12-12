//! MG3·U1 (`plans/MG3_activity_tracker.md`): the tracker's inputs and the desired value D on
//! `TestApp::with_manager()` over the fake Manager: the tracked session (MC-MG8), idle (MC-MG9),
//! published? and the shop-pictures fact (MC-MG10, ST.2), Off (MC-MG11 §1). Rows MG3·C1–C5
//! (C3(a) is a unit test of `mechanisms::work`). The helpers here are shared by the other MG3
//! files.
use super::mg3_sender::{launched, sent, set, shape};
use crate::h3_bring_back::adopted;
use psm_core::{
    domain::{
        storage::ArchivedImage,
        work::{Desired, ItemRef, OffReason, PauseReasonChoice, Photographer},
    },
    mechanisms::work::item_ref,
    ports::clock::Clock,
    services::{
        items::ItemsService,
        requests::RequestOrigin,
        work::{Cause, WorkSettingsPatch},
    },
};
use psm_testkit::{
    TestApp,
    fake_commerce::fake_image_url,
    fake_manager::{
        FakeCall, MANAGER_KEY, REASON, REASON_NAME, SERVER, WAKE, WORKER_A, WORKER_A_NAME,
        WORKER_B, WORKER_B_NAME,
    },
};
use rusqlite::Connection;
use std::path::PathBuf;

pub(crate) const MINUTE: i64 = 60_000;

pub(crate) fn reason() -> PauseReasonChoice {
    PauseReasonChoice {
        id: REASON.into(),
        name: REASON_NAME.into(),
    }
}

pub(crate) fn photographers() -> Vec<Photographer> {
    vec![
        Photographer {
            worker_id: WORKER_A.into(),
            username: WORKER_A_NAME.into(),
        },
        Photographer {
            worker_id: WORKER_B.into(),
            username: WORKER_B_NAME.into(),
        },
    ]
}

/// Settings → Manager filled in and switched on: the fake's addresses, the key, both
/// photographers, `wrk-a` shooting, the pause reason.
pub(crate) fn configure(a: &TestApp) {
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            server: Some(SERVER.into()),
            wake_server: Some(WAKE.into()),
            photographers: Some(photographers()),
            current: Some(Some(WORKER_A.into())),
            pause_reason: Some(Some(reason())),
            enabled: Some(true),
            ..Default::default()
        })
        .unwrap();
}

/// `TestApp::with_manager()`, configured.
pub(crate) fn configured() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    configure(&a);
    a
}

/// A local item `sku` (barcode `barcode`) and its session: (session id, item id).
pub(crate) fn session(a: &TestApp, sku: &str, barcode: Option<&str>) -> (i64, i64) {
    let (item, dto) = a
        .items()
        .create_local(sku, &format!("{sku} title"), "Chair", barcode)
        .unwrap();
    (dto.session.id, item.id)
}

pub(crate) fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

/// The window reports `session` as its capture target.
pub(crate) fn report(a: &TestApp, session: Option<i64>) {
    a.app.work.target(session, Cause::Window).unwrap();
}

/// `Task` D for a local item without barcode or link.
pub(crate) fn task(session_id: i64, sku: &str) -> Desired {
    Desired::Task {
        session_id,
        item: item_ref(sku, None, None),
    }
}

/// A RAW filed into `<capture root>/<folder>/` and seen by the watcher (A10's arrival).
pub(crate) fn capture_into(a: &TestApp, folder: &str, name: &str) {
    let file: PathBuf = a
        .dir
        .path()
        .join("Capture One Session/Capture")
        .join(folder)
        .join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("raw bytes of {name}")).unwrap();
    a.watcher_event(&file).unwrap();
    a.tick(1_000).unwrap();
}

/// The activity calls the fake received (`PUT` and `GET` on `…/workers/{id}/activity`).
pub(crate) fn activity_calls(a: &TestApp) -> Vec<FakeCall> {
    a.fake_manager()
        .calls()
        .into_iter()
        .filter(|c| c.path.ends_with("/activity"))
        .collect()
}

fn shop_pictures_at(a: &TestApp, item: i64) -> Option<i64> {
    db(a)
        .query_row(
            "SELECT shop_pictures_at FROM item_retention WHERE item_id=?1",
            [item],
            |r| r.get(0),
        )
        .ok()
        .flatten()
}

/// The fake shop's gallery of `product` becomes `ids` (ready media).
fn set_gallery(a: &TestApp, product: &str, ids: &[&str]) {
    use psm_core::domain::publish::{RemoteMedia, RemoteMediaStatus};
    let mut s = a.fake_shop().state.lock().unwrap();
    let p = s
        .products
        .iter_mut()
        .find(|p| p.external_id == product)
        .unwrap();
    p.media = ids
        .iter()
        .enumerate()
        .map(|(i, id)| RemoteMedia {
            id: (*id).into(),
            filename: Some(format!("{id}.jpg")),
            status: RemoteMediaStatus::Ready,
            position: i as i64 + 1,
        })
        .collect();
}

fn product_of(a: &TestApp, item: i64) -> String {
    a.store()
        .item_link(item, "shopify")
        .unwrap()
        .unwrap()
        .external_id
}

#[test]
fn mg3_c1a_the_windows_target_is_tracked() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
}

#[test]
fn mg3_c1b_an_archived_item_on_screen_is_published_item_work() {
    let a = configured();
    let (s8, item) = session(&a, "PSMT-02", None);
    a.store()
        .mark_item_cleared(item, a.clock.now_ms(), &[])
        .unwrap();
    let camera_target = a.store().active_session_id().unwrap();
    report(&a, Some(s8));
    a.app.work.input().unwrap();
    assert_eq!(
        a.app.work.desired(),
        Desired::Published {
            session_id: s8,
            item: item_ref("PSMT-02", None, None),
        }
    );
    assert_eq!(a.store().active_session_id().unwrap(), camera_target);
}

#[test]
fn mg3_c1c_reports_and_phone_actions_apply_in_arrival_order() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    let (s8, _) = session(&a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    psm_integrations::session_actions::open(&a.app.handles(), RequestOrigin::Phone(1), None, s8)
        .unwrap();
    assert_eq!(a.app.work.desired(), task(s8, "PSMT-02"));
    report(&a, Some(s7));
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
}

#[test]
fn mg3_c1d_no_item_reports_nothing() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    // Session 1 (Unassigned) is the one session without an item (`sessions_one_unassigned`).
    report(&a, Some(1));
    assert_eq!(
        a.app.work.desired(),
        Desired::Nothing,
        "Unassigned: no item"
    );
    report(&a, Some(s7));
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    report(&a, None);
    assert_eq!(a.app.work.desired(), Desired::Nothing, "no session");
}

#[test]
fn mg3_c1e_deleting_the_tracked_session_tracks_nothing() {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    a.tick(1_000).unwrap();
    a.app.storage.delete_session(s7, "test").unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing);
    // The cause is `Deleted`, a photographer action: its `set` takes over.
    assert_eq!(
        shape(&sent(&a)).last().cloned(),
        Some(set(true, "null", None))
    );
}

#[test]
fn mg3_c2a_a_launch_starts_idle() {
    let mut a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    a.kill_and_restart().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing);
}

#[test]
fn mg3_c2b_idle_by_the_timer() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    a.tick(9 * MINUTE + 59_000).unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"), "at 9:59");
    a.tick(1_000).unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "at 10:00");
}

#[test]
fn mg3_c2c_lock_or_sleep_is_idle_until_the_next_input() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    a.app.work.idle_now().unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "at once");
    a.tick(1_000).unwrap();
    assert_eq!(
        a.app.work.desired(),
        Desired::Nothing,
        "unlock does not clear"
    );
    a.app.work.input().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
}

#[test]
fn mg3_c2d_phone_actions_and_new_photos_end_idle() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    session(&a, "PSMT-09", None);
    report(&a, Some(s7));
    assert_eq!(a.app.work.desired(), Desired::Nothing, "idle at launch");
    a.app.work.phone_action().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"), "a phone action");
    a.app.work.idle_now().unwrap();
    capture_into(&a, "PSMT-01", "DSC00001.ARW");
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"), "a photo of S7");
    a.app.work.idle_now().unwrap();
    capture_into(&a, "PSMT-09", "DSC00002.ARW");
    assert_eq!(a.app.work.desired(), Desired::Nothing, "a photo of S9");
}

/// A publish of `session` to the fake shop, ticked until done (one Main photo, rendered).
pub(crate) fn publish(a: &TestApp, session: i64) {
    use psm_core::domain::{
        photo::{Classification, NewPhoto, PhotoSource},
        session::PublishStep,
    };
    use psm_testkit::{ConfirmAsShown, fixtures::synthetic_jpeg::SyntheticJpeg};
    let item = a.store().session(session).unwrap().session.item_id.unwrap();
    let folder = a.store().item(item).unwrap().folder_key;
    let dir = a.capture_root().join(&folder);
    std::fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{folder}_M{}.ARW", a.clock.now_ms()));
    std::fs::write(&raw, format!("raw bytes {}", raw.display())).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.app.previews.request_initial(&photo.raw_path).unwrap();
    let issued = a
        .fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone();
    a.complete_render_with(&issued, &SyntheticJpeg::rgb(600, 400, [200, 100, 50]))
        .unwrap();
    a.review().classify(photo.id, Classification::Main).unwrap();
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[session], "Publish images")
        .unwrap();
    for _ in 0..12 {
        a.tick(1_100).unwrap();
        a.complete_all_renders().unwrap();
    }
    assert_eq!(
        a.store().latest_publish(session).unwrap().map(|l| l.step),
        Some(PublishStep::Done)
    );
}

#[test]
fn mg3_c3b_a_publish_commit_makes_it_published_item_work() {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    a.tick(1_000).unwrap();
    publish(&a, s7);
    a.tick(0).unwrap();
    assert_eq!(
        a.app.work.desired(),
        Desired::Published {
            session_id: s7,
            item: item_ref("PSMT-01", None, None),
        }
    );
    // Not a photographer action: the `set` does not take over.
    assert_eq!(
        shape(&sent(&a)).last().cloned(),
        Some(set(false, "non_task", Some("PSMT-01")))
    );
}

#[test]
fn mg3_c3c_a_pending_first_read_reports_nothing_then_corrects() {
    for (pictures, published) in [(&["g1", "g2"][..], true), (&[][..], false)] {
        let a = configured();
        let r = adopted(&a, "PSMT-03", pictures, &[]);
        report(&a, Some(r.session));
        a.app.work.input().unwrap();
        a.tick(0).unwrap();
        assert_eq!(a.app.work.desired(), Desired::Nothing, "the read is held");
        a.remote().ensure_record(r.session).unwrap();
        a.tick(0).unwrap();
        let item = item_ref("PSMT-03", None, None);
        let expected = if published {
            Desired::Published {
                session_id: r.session,
                item,
            }
        } else {
            Desired::Task {
                session_id: r.session,
                item,
            }
        };
        assert_eq!(
            a.app.work.desired(),
            expected,
            "{} pictures",
            pictures.len()
        );
    }
}

#[test]
fn mg3_c4a_the_fact_is_written_by_the_first_read_only() {
    let a = configured();
    let with = adopted(&a, "PSMT-03", &["g1", "g2"], &[]);
    let without = adopted(&a, "PSMT-04", &[], &[]);
    let (_, local) = session(&a, "PSMT-05", None);
    a.clock.advance(5_000);
    let checked_at = a.clock.now_ms();
    a.remote().ensure_record(with.session).unwrap();
    a.remote().ensure_record(without.session).unwrap();
    // The store's own guard: a local item never gets the fact, even from a first read.
    let image = ArchivedImage {
        role: "gallery".into(),
        position: 1,
        media_id: "m-local".into(),
        url: fake_image_url("m-local"),
        bytes: None,
    };
    a.store()
        .set_remote_record(local, &[image], checked_at, true)
        .unwrap();
    assert_eq!(shop_pictures_at(&a, with.item), Some(checked_at));
    assert_eq!(shop_pictures_at(&a, without.item), None);
    assert_eq!(shop_pictures_at(&a, local), None);
}

#[test]
fn mg3_c4b_the_fact_is_never_cleared() {
    let a = configured();
    let refreshed = adopted(&a, "PSMT-03", &["g1", "g2"], &[]);
    let brought = adopted(&a, "PSMT-04", &["h1", "h2"], &[]);
    a.remote().ensure_record(refreshed.session).unwrap();
    a.remote().ensure_record(brought.session).unwrap();
    let fact = shop_pictures_at(&a, refreshed.item);
    let other = shop_pictures_at(&a, brought.item);
    assert!(fact.is_some() && other.is_some());
    let published_item = |session: i64, sku: &str| Desired::Published {
        session_id: session,
        item: item_ref(sku, None, None),
    };
    report(&a, Some(refreshed.session));
    a.app.work.input().unwrap();
    // Refresh from Shopify answering no pictures.
    a.clock.advance(1_000);
    set_gallery(&a, &product_of(&a, refreshed.item), &[]);
    a.remote().refresh(refreshed.session).unwrap();
    a.tick(0).unwrap();
    assert_eq!(shop_pictures_at(&a, refreshed.item), fact, "refresh");
    assert_eq!(
        a.app.work.desired(),
        published_item(refreshed.session, "PSMT-03")
    );
    // Bring back.
    a.remote().bring_back(brought.session).unwrap();
    assert_eq!(shop_pictures_at(&a, brought.item), other, "bring back");
    // Clearing (10F) and a SKU edit.
    a.clock.advance(1_000);
    a.store()
        .mark_item_cleared(refreshed.item, a.clock.now_ms(), &[])
        .unwrap();
    assert_eq!(shop_pictures_at(&a, refreshed.item), fact, "clearing");
    db(&a)
        .execute(
            "UPDATE item_retention SET cleared_at=NULL WHERE item_id=?1",
            [refreshed.item],
        )
        .unwrap();
    ItemsService::new(a.store(), a.clock.as_ref())
        .update_identity(refreshed.item, Some("PSMT-33"), None)
        .unwrap();
    a.tick(0).unwrap();
    assert_eq!(shop_pictures_at(&a, refreshed.item), fact, "SKU edit");
    assert_eq!(
        a.app.work.desired(),
        published_item(refreshed.session, "PSMT-33")
    );
}

#[test]
fn mg3_c4c_the_fact_is_backfilled_once() {
    let mut a = configured();
    let first = adopted(&a, "PSMT-03", &[], &[]);
    let second = adopted(&a, "PSMT-04", &[], &[]);
    let (_, local) = session(&a, "PSMT-05", None);
    {
        let conn = db(&a);
        for item in [first.item, second.item, local] {
            conn.execute(
                "INSERT INTO item_retention(item_id,remote_checked_at) VALUES (?1,4242) \
                 ON CONFLICT(item_id) DO UPDATE SET remote_checked_at=4242",
                [item],
            )
            .unwrap();
        }
        for item in [first.item, local] {
            conn.execute(
                "INSERT INTO archived_images(item_id,role,position,media_id,url) \
                 VALUES (?1,'gallery',1,'m1','https://img.test/m1')",
                [item],
            )
            .unwrap();
        }
        conn.execute(
            "ALTER TABLE item_retention DROP COLUMN shop_pictures_at",
            [],
        )
        .unwrap();
    }
    a.kill_and_restart().unwrap();
    assert_eq!(shop_pictures_at(&a, first.item), Some(4242));
    assert_eq!(shop_pictures_at(&a, second.item), None);
    assert_eq!(shop_pictures_at(&a, local), None);
    // A later open finds the column and backfills nothing more.
    db(&a)
        .execute(
            "INSERT INTO archived_images(item_id,role,position,media_id,url) \
             VALUES (?1,'gallery',1,'m2','https://img.test/m2')",
            [second.item],
        )
        .unwrap();
    a.kill_and_restart().unwrap();
    assert_eq!(shop_pictures_at(&a, first.item), Some(4242));
    assert_eq!(shop_pictures_at(&a, second.item), None);
}

#[test]
fn mg3_c5a_off_sends_nothing() {
    type Case = (&'static str, fn(&TestApp), OffReason);
    let cases: [Case; 4] = [
        (
            "switched off",
            |a| {
                a.app
                    .work
                    .save(WorkSettingsPatch {
                        enabled: Some(false),
                        ..Default::default()
                    })
                    .unwrap();
            },
            OffReason::Disabled,
        ),
        (
            "no key",
            |a| {
                a.app.work.key_clear().unwrap();
            },
            OffReason::NotConfigured,
        ),
        (
            "no photographer",
            |a| {
                a.app.work.photographer(None).unwrap();
            },
            OffReason::NotConfigured,
        ),
        (
            "no pause reason",
            |a| {
                a.app
                    .work
                    .save(WorkSettingsPatch {
                        pause_reason: Some(None),
                        ..Default::default()
                    })
                    .unwrap();
            },
            OffReason::NotConfigured,
        ),
    ];
    for (case, off, reason) in cases {
        let a = configured();
        let (s7, _) = session(&a, "PSMT-01", None);
        off(&a);
        report(&a, Some(s7));
        a.app.work.input().unwrap();
        for _ in 0..10 {
            a.tick(1_000).unwrap();
        }
        assert_eq!(a.app.work.desired(), Desired::Off(reason), "{case}");
        assert_eq!(activity_calls(&a), vec![], "{case}");
    }
}

#[test]
fn mg3_c5b_the_item_reference_is_built_now() {
    let a = launched();
    let (s7, item) = session(&a, "PSMT-01", None);
    db(&a)
        .execute(
            "UPDATE items SET sku=' PSMT-01 ', barcode='' WHERE id=?1",
            [item],
        )
        .unwrap();
    a.items().link(item, "manager", "itm_1", None).unwrap();
    report(&a, Some(s7));
    a.app.work.input().unwrap();
    assert_eq!(
        a.app.work.desired(),
        Desired::Task {
            session_id: s7,
            item: ItemRef {
                supplier_id: Some("itm_1".into()),
                barcode: None,
                sku: Some("PSMT-01".into()),
            },
        }
    );
    a.tick(0).unwrap();
    let body = sent(&a).last().unwrap().body.clone();
    assert_eq!(
        body["activity"]["item"],
        serde_json::json!({"itemId": "itm_1", "sku": "PSMT-01"})
    );
}
