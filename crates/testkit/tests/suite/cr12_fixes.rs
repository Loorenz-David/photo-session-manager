//! CR12·U3 (`plans/CR12_fewer_trips_and_fixes.md`; `master_plan_corrections.md` §5 DF2, DF3,
//! DF5): rows CR12·C12–C14. C12 calls the desktop commands' code (`session_switch`) over a
//! TestApp's handles; its bodies run in their own process, since `CAPTURE_TARGET_ORDER` is one
//! order for the whole process. C13 uses p62's shop fixtures, C14 the capture ledger and arrival.
use crate::p62_retention_after_publish::{clear_all, product_of, published, shop_app};
use psm_core::{
    domain::{
        camera::{Delivery, DeliveryOutcome, Link},
        photo::Classification,
    },
    mechanisms::canon::canon,
    ports::{camera::CaptureSink, clock::Clock},
    services::storage::{Cleared, RETENTION_NOT_CLEARED, VERIFY_RETRY},
};
use psm_integrations::session_switch;
use psm_testkit::{ConfirmAsShown, TestApp, isolation::in_own_process};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const DAY: i64 = 86_400_000;

fn session(a: &TestApp, sku: &str) -> (i64, String) {
    let (item, session) = a.items().create_local(sku, sku, "object", None).unwrap();
    (session.session.id, item.folder_key)
}
fn captures(a: &TestApp) -> Vec<String> {
    a.fake
        .state
        .lock()
        .unwrap()
        .ops
        .iter()
        .filter_map(|op| op.strip_prefix("set_captures:").map(str::to_owned))
        .collect()
}
fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
/// p61's `deliver`: one completed copy of `name` handed to the capture ledger, completed now.
fn deliver(a: &TestApp, name: &str, bytes: &[u8], via: Link) -> DeliveryOutcome {
    let incoming = a.capture_root().join(".incoming");
    let written = match via {
        Link::Wireless => incoming.join(format!(".{name}.part")),
        Link::Cable => incoming.join("sdk-x").join(name),
    };
    fs::create_dir_all(written.parent().unwrap()).unwrap();
    fs::write(&written, bytes).unwrap();
    a.ledger()
        .delivery(Delivery {
            camera_filename: name.into(),
            written_path: written,
            sha256: sha(bytes),
            size: bytes.len() as u64,
            via,
            completed_at: a.clock.now_ms(),
        })
        .unwrap()
}
/// The final path the ledger filed `name` at.
fn filed(a: &TestApp, name: &str) -> PathBuf {
    let rows = a.ledger().deliveries().unwrap();
    PathBuf::from(
        &rows
            .iter()
            .rev()
            .find(|r| r.camera_filename == name)
            .expect("a delivery row")
            .final_path,
    )
}
/// The photo whose RAW is `path`: `(session, raw path)`.
fn photo_at(a: &TestApp, path: &Path) -> Option<(i64, String)> {
    let raw = canon(path).unwrap();
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT session_id, raw_path FROM photos WHERE raw_path=?1",
            [&raw],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok()
}

// ---- CR12·C12: opening a session does not wait for Capture One ----

#[test]
fn cr12_c12a_open_returns_before_capture_one_follows() {
    in_own_process(
        module_path!(),
        "cr12_c12a_open_returns_before_capture_one_follows",
        || {
            let a = TestApp::with_camera().unwrap();
            let (s, _) = session(&a, "CR12-S");
            let (t, _) = session(&a, "CR12-T");
            a.sessions().activate(s).unwrap();
            a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            let started = Instant::now();
            session_switch::open(&a.app.handles(), t).unwrap();
            let took = started.elapsed();
            assert!(took < Duration::from_millis(1_000), "open took {took:?}");
            assert_eq!(a.store().active_session_id().unwrap(), Some(t));
        },
    );
}

#[test]
fn cr12_c12b_a_photo_during_the_switch_belongs_to_the_opened_session() {
    in_own_process(
        module_path!(),
        "cr12_c12b_a_photo_during_the_switch_belongs_to_the_opened_session",
        || {
            let a = TestApp::with_camera().unwrap();
            let (s, _) = session(&a, "CR12-S");
            let (t, t_key) = session(&a, "CR12-T");
            a.sessions().activate(s).unwrap();
            a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            session_switch::open(&a.app.handles(), t).unwrap();
            assert_eq!(
                deliver(&a, "DSC07001.ARW", b"raw bytes 7001", Link::Wireless),
                DeliveryOutcome::Photo
            );
            let path = filed(&a, "DSC07001.ARW");
            a.watcher_event(&path).unwrap();
            a.app.arrival.tick().unwrap();
            let (photo_session, raw) = photo_at(&a, &path).expect("the photo");
            assert_eq!(photo_session, t);
            let folder = canon(&a.capture_root().join(&t_key)).unwrap();
            assert_eq!(
                Path::new(&raw).parent().unwrap(),
                Path::new(&folder),
                "{raw}"
            );
        },
    );
}

#[test]
fn cr12_c12c_capture_one_catches_up_with_the_last_request() {
    in_own_process(
        module_path!(),
        "cr12_c12c_capture_one_catches_up_with_the_last_request",
        || {
            let a = TestApp::with_camera().unwrap();
            let (s, _) = session(&a, "CR12-S");
            let (t, t_key) = session(&a, "CR12-T");
            a.fake.state.lock().unwrap().call_delay_ms = 300;
            let handles = a.app.handles();
            session_switch::open(&handles, s).unwrap();
            session_switch::open(&handles, t).unwrap();
            let end = Instant::now() + Duration::from_secs(10);
            while !captures(&a)
                .iter()
                .any(|c| c.ends_with(&format!("/{t_key}")))
            {
                assert!(
                    Instant::now() < end,
                    "Capture One never followed: {:?}",
                    captures(&a)
                );
                std::thread::sleep(Duration::from_millis(20));
            }
            let last = captures(&a).last().cloned().unwrap();
            assert!(last.ends_with(&format!("/{t_key}")), "{last}");
            assert_eq!(a.store().active_session_id().unwrap(), Some(t));
        },
    );
}

#[test]
fn cr12_c12d_with_a_tethered_camera_open_still_waits() {
    in_own_process(
        module_path!(),
        "cr12_c12d_with_a_tethered_camera_open_still_waits",
        || {
            let a = TestApp::new().unwrap();
            let (t, t_key) = session(&a, "CR12-T");
            a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            let started = Instant::now();
            session_switch::open(&a.app.handles(), t).unwrap();
            let took = started.elapsed();
            assert!(took >= Duration::from_millis(1_500), "open took {took:?}");
            let last = captures(&a).last().cloned().unwrap_or_default();
            assert!(last.ends_with(&format!("/{t_key}")), "{last:?}");
        },
    );
}

// ---- CR12·C13: a "not cleared" that cannot change is told once ----

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// The `storage.not_cleared` messages written on this thread while `f` runs.
fn not_cleared_lines<R>(f: impl FnOnce() -> R) -> (R, Vec<String>) {
    let buf = LogBytes(Arc::new(Mutex::new(Vec::new())));
    let writer = buf.clone();
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .finish();
    let out = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8_lossy(&buf.0.lock().unwrap()).into_owned();
    let lines = text
        .lines()
        .filter_map(|l| l.find("storage.not_cleared ").map(|i| l[i..].to_owned()))
        .collect();
    (out, lines)
}
fn health_detail(a: &TestApp) -> Option<String> {
    a.app
        .health
        .report("", false, false)
        .items
        .into_iter()
        .find(|i| i.code == RETENTION_NOT_CLEARED && !i.ok)
        .map(|i| i.detail)
}
fn readbacks(a: &TestApp) -> usize {
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .reads
        .iter()
        .filter(|op| op.as_str() == "media_readback")
        .count()
}
fn retention_cleared(cleared: &[Cleared]) -> usize {
    cleared.iter().filter(|c| c.rule == "retention").count()
}
fn remove_product(a: &TestApp, product: &str) {
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .products
        .retain(|p| p.external_id != product);
}
/// Someone removed one of the product's two gallery images in the Shopify admin; returns it.
fn remove_gallery_image(a: &TestApp, product: &str) -> psm_core::domain::publish::RemoteMedia {
    let mut shop = a.fake_shop().state.lock().unwrap();
    let p = shop
        .products
        .iter_mut()
        .find(|p| p.external_id == product)
        .unwrap();
    assert_eq!(p.media.len(), 2);
    p.media.remove(1)
}
fn drain(a: &TestApp) {
    for _ in 0..12 {
        a.tick(1100).unwrap();
        a.complete_all_renders().unwrap();
    }
}

const GONE: &str = "Not cleared: SKU-9 — the product is no longer on Shopify; its files are kept";

#[test]
fn cr12_c13a_a_product_gone_is_told_once_and_its_files_kept() {
    let a = shop_app();
    let it = published(&a, "SKU-9", 1, 0);
    remove_product(&a, &product_of(&a, &it));
    a.clock.advance(5 * DAY);
    let (cleared, lines) = not_cleared_lines(|| clear_all(&a));
    assert_eq!(retention_cleared(&cleared), 0);
    assert!(it.photos.iter().all(|p| Path::new(&p.raw_path).is_file()));
    assert_eq!(health_detail(&a).as_deref(), Some(GONE));
    assert_eq!(
        lines,
        vec!["storage.not_cleared item=SKU-9 reason=product_gone".to_owned()]
    );
}

#[test]
fn cr12_c13b_a_blocked_item_is_never_read_again_even_after_a_relaunch() {
    let mut a = shop_app();
    let it = published(&a, "SKU-9", 1, 0);
    remove_product(&a, &product_of(&a, &it));
    a.clock.advance(5 * DAY);
    clear_all(&a);
    let reads = readbacks(&a);
    assert!(reads > 0);
    a.clock.advance(VERIFY_RETRY.as_millis() as i64 + 60_000);
    let (_, later) = not_cleared_lines(|| clear_all(&a));
    assert_eq!(
        (readbacks(&a), later.len(), health_detail(&a).as_deref()),
        (reads, 0, Some(GONE))
    );
    a.kill_and_restart().unwrap();
    let (_, relaunched) = not_cleared_lines(|| clear_all(&a));
    assert_eq!(
        (
            readbacks(&a),
            relaunched.len(),
            health_detail(&a).as_deref()
        ),
        (reads, 0, Some(GONE))
    );
}

#[test]
fn cr12_c13c_a_new_publish_lifts_the_block() {
    let a = shop_app();
    let it = published(&a, "SKU-7", 2, 0);
    let product = product_of(&a, &it);
    let removed = remove_gallery_image(&a, &product);
    a.clock.advance(5 * DAY);
    clear_all(&a);
    let blocked = readbacks(&a);
    clear_all(&a);
    assert_eq!(readbacks(&a), blocked, "a blocked item was read again");
    // The image is back on Shopify (the publish flow's gallery check refuses a publish while it
    // is missing), a change to the session, then the p62 publish flow again.
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .products
        .iter_mut()
        .find(|p| p.external_id == product)
        .unwrap()
        .media
        .push(removed);
    let main = it
        .photos
        .iter()
        .find(|p| p.classification == Classification::Main)
        .unwrap()
        .id;
    a.review()
        .classify(main, Classification::Condition)
        .unwrap();
    let seq = a.store().session(it.session).unwrap().session.published_seq;
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[it.session], "Publish images")
        .unwrap();
    drain(&a);
    assert_ne!(
        a.store().session(it.session).unwrap().session.published_seq,
        seq
    );
    let published = readbacks(&a);
    a.clock.advance(5 * DAY);
    clear_all(&a);
    assert_eq!(readbacks(&a), published + 1);
}

#[test]
fn cr12_c13d_missing_images_say_why_and_block() {
    let a = shop_app();
    let it = published(&a, "SKU-7", 2, 0);
    remove_gallery_image(&a, &product_of(&a, &it));
    a.clock.advance(5 * DAY);
    let (_, lines) = not_cleared_lines(|| clear_all(&a));
    assert_eq!(
        health_detail(&a).as_deref(),
        Some("Not cleared: SKU-7 — Shopify is missing 1 image; publish it again to replace them")
    );
    assert_eq!(
        lines,
        vec![
            "storage.not_cleared item=SKU-7 reason=images_missing missing=1 not_uploaded=0 \
             no_media_id=0 not_on_shop=1"
                .to_owned()
        ]
    );
    let reads = readbacks(&a);
    a.clock.advance(VERIFY_RETRY.as_millis() as i64 + 60_000);
    let (_, later) = not_cleared_lines(|| clear_all(&a));
    assert_eq!((readbacks(&a), later.len()), (reads, 0));
}

// ---- CR12·C14: files the ledger filed are taken at once ----

#[test]
fn cr12_c14a_a_file_the_ledger_filed_is_a_photo_at_the_first_tick() {
    let a = TestApp::with_camera().unwrap();
    let (s, _) = session(&a, "CR12-ARR");
    a.sessions().activate(s).unwrap();
    assert_eq!(
        deliver(&a, "DSC07101.ARW", b"raw bytes 7101", Link::Wireless),
        DeliveryOutcome::Photo
    );
    let path = filed(&a, "DSC07101.ARW");
    a.watcher_event(&path).unwrap();
    a.app.arrival.tick().unwrap();
    assert_eq!(photo_at(&a, &path).map(|(session, _)| session), Some(s));
}

#[test]
fn cr12_c14b_a_file_written_by_hand_keeps_the_stability_look() {
    let a = TestApp::with_camera().unwrap();
    let (s, key) = session(&a, "CR12-HAND");
    a.sessions().activate(s).unwrap();
    let path = a.capture_root().join(&key).join("DSC07201.ARW");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"raw bytes 7201").unwrap();
    a.watcher_event(&path).unwrap();
    a.app.arrival.tick().unwrap();
    let first = photo_at(&a, &path);
    a.clock.advance(1_000);
    a.app.arrival.tick().unwrap();
    assert_eq!(
        (first, photo_at(&a, &path).map(|(session, _)| session)),
        (None, Some(s))
    );
}
