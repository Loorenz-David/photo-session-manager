use std::{
    io::Write,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use psm_core::{
    domain::{
        camera::{Delivery, Link},
        photo::Classification,
    },
    ports::{camera::CaptureSink, clock::Clock},
    services::{current_shot::Current, requests::RequestOrigin, templates::TemplatesService},
};
use psm_infra::imaging::ImageOpsImpl;
use psm_infra::sqlite::timing;
use psm_integrations::{instant, session_actions, session_switch};
use psm_testkit::{ConfirmAsShown, TestApp, isolation::in_own_process};

#[derive(Clone)]
struct Writer(Arc<Mutex<Vec<u8>>>);
impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn global_log() -> Arc<Mutex<Vec<u8>>> {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .unwrap();
    bytes
}
fn text(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8(bytes.lock().unwrap().clone()).unwrap()
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, "Chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id
}

#[test]
fn cr28_c4a_session_view_one_acquisition() {
    in_own_process(
        module_path!(),
        "cr28_c4a_session_view_one_acquisition",
        || {
            let log = global_log();
            let a = TestApp::new().unwrap();
            let s = session(&a, "CR28-V1");
            let mut ids = Vec::new();
            for n in 0..30 {
                let p = a.add_photo(s, &format!("cr28-{n}.ARW")).unwrap();
                ids.push(p.id);
                if n < 24 {
                    a.review()
                        .classify(p.id, psm_core::domain::photo::Classification::Main)
                        .unwrap();
                } else if n < 27 {
                    a.review()
                        .classify(p.id, psm_core::domain::photo::Classification::Condition)
                        .unwrap();
                }
            }
            let (view, _) = instant::session_view(&a.app.handles(), s).unwrap();
            assert_eq!(view.photos.iter().map(|p| p.id).collect::<Vec<_>>(), ids);
            assert_eq!(
                (
                    view.upload_states.len(),
                    view.quick_previews.len(),
                    view.exposures.len()
                ),
                (30, 30, 30)
            );
            let line = text(&log)
                .lines()
                .find(|line| line.contains(&format!("view.read kind=session id={s}")))
                .unwrap()
                .to_owned();
            assert!(line.contains("locks=1"), "{line}");
        },
    );
}

#[test]
fn cr28_c4b_template_view_one_acquisition() {
    in_own_process(
        module_path!(),
        "cr28_c4b_template_view_one_acquisition",
        || {
            let log = global_log();
            let a = TestApp::new().unwrap();
            let s = session(&a, "CR28-V2");
            let templates = TemplatesService::new(
                a.store(),
                a.clock.as_ref(),
                &ImageOpsImpl,
                a.app.paths.root.join("templates"),
            );
            let template = templates.create("Chair").unwrap();
            let template = templates.container_add(template.id, None).unwrap();
            a.sessions().activate(s).unwrap();
            a.app
                .camera_runtime
                .current_shots()
                .set(
                    a.store(),
                    a.events.as_ref(),
                    s,
                    Current::Shot(template.containers[0].id),
                    a.clock.now_ms(),
                )
                .unwrap();
            let (view, _) = instant::template_view(&a.app.handles(), s).unwrap();
            assert!(view.templated);
            assert_eq!(view.next_shot, Some(1));
            let line = text(&log)
                .lines()
                .find(|line| line.contains(&format!("view.read kind=template id={s}")))
                .unwrap()
                .to_owned();
            assert!(line.contains("locks=1"), "{line}");
        },
    );
}

#[test]
fn cr28_c5a_independent_open_and_view_during_switch() {
    in_own_process(
        module_path!(),
        "cr28_c5a_independent_open_and_view_during_switch",
        || {
            let a = TestApp::with_camera().unwrap();
            let s = session(&a, "CR28-O1");
            let t = session(&a, "CR28-O2");
            a.sessions().activate(s).unwrap();
            a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            let h = a.app.handles();
            let started = Instant::now();
            session_actions::open(&h, RequestOrigin::Mac, None, t).unwrap();
            assert!(started.elapsed() < Duration::from_secs(1));
            let read = Instant::now();
            let (view, _) = instant::session_view(&h, t).unwrap();
            assert_eq!(view.session.session.id, t);
            assert!(read.elapsed() < Duration::from_millis(500));
        },
    );
}

#[test]
fn cr28_c5d_tethered_switch_does_not_hold_store() {
    in_own_process(
        module_path!(),
        "cr28_c5d_tethered_switch_does_not_hold_store",
        || {
            let a = TestApp::new().unwrap();
            let t = session(&a, "CR28-O3");
            a.fake.state.lock().unwrap().call_delay_ms = 1_500;
            let h = a.app.handles();
            thread::scope(|scope| {
                let switch = scope.spawn(|| session_switch::open(&h, t).unwrap());
                thread::sleep(Duration::from_millis(100));
                let started = Instant::now();
                assert_eq!(
                    instant::session_view(&h, t).unwrap().0.session.session.id,
                    t
                );
                assert!(started.elapsed() < Duration::from_millis(500));
                assert!(!switch.is_finished());
                switch.join().unwrap();
            });
        },
    );
}

#[test]
fn cr28_c6a_detector_reports_only_while_held() {
    in_own_process(
        module_path!(),
        "cr28_c6a_detector_reports_only_while_held",
        || {
            let log = global_log();
            let a = TestApp::new().unwrap();
            let before = timing::held_across_count();
            a.store()
                .transaction(&mut |_| {
                    timing::slow_step("capture_one");
                    Ok(())
                })
                .unwrap();
            assert_eq!(timing::held_across_count(), before + 1);
            timing::slow_step("capture_one");
            assert_eq!(timing::held_across_count(), before + 1);
            let text = text(&log);
            assert_eq!(
                text.lines()
                    .filter(|l| l.contains("store.held_across step=capture_one"))
                    .count(),
                1
            );
        },
    );
}

#[test]
fn cr28_c6b_capture_one_funnel_reaches_detector() {
    in_own_process(
        module_path!(),
        "cr28_c6b_capture_one_funnel_reaches_detector",
        || {
            let log = global_log();
            let a = TestApp::new().unwrap();
            let before = timing::held_across_count();
            a.store()
                .transaction(&mut |_| {
                    a.user_lane().editor_info()?;
                    Ok(())
                })
                .unwrap();
            assert_eq!(timing::held_across_count(), before + 1);
            assert!(text(&log).contains("store.held_across step=capture_one"));
        },
    );
}

#[test]
fn cr28_c6c_open_and_leave_never_hold_across_capture_one() {
    in_own_process(
        module_path!(),
        "cr28_c6c_open_and_leave_never_hold_across_capture_one",
        || {
            let a = TestApp::with_camera().unwrap();
            let s = session(&a, "CR28-C6S");
            let t = session(&a, "CR28-C6T");
            let before = timing::held_across_count();
            session_switch::open(&a.app.handles(), s).unwrap();
            session_switch::open(&a.app.handles(), t).unwrap();
            session_switch::leave(&a.app.handles()).unwrap();
            assert_eq!(timing::held_across_count(), before);
        },
    );
}

#[test]
fn cr28_c6h_camera_status_and_capture_do_not_hold_store() {
    in_own_process(
        module_path!(),
        "cr28_c6h_camera_status_and_capture_do_not_hold_store",
        || {
            let a = TestApp::with_camera().unwrap();
            let before = timing::held_across_count();
            let _ = a.app.camera.status();
            let _ = a.app.camera.capture();
            assert_eq!(timing::held_across_count(), before);
        },
    );
}

#[test]
fn cr28_c6d_wireless_arrival_does_not_hold_store_across_slow_steps() {
    in_own_process(
        module_path!(),
        "cr28_c6d_wireless_arrival_does_not_hold_store_across_slow_steps",
        || {
            let a = TestApp::with_camera().unwrap();
            let s = session(&a, "CR28-WIRELESS");
            a.sessions().activate(s).unwrap();
            let before = timing::held_across_count();
            let bytes = b"cr28 wireless raw";
            let name = "DSC28001.ARW";
            let written = a
                .capture_root()
                .join(".incoming")
                .join(format!(".{name}.part"));
            std::fs::create_dir_all(written.parent().unwrap()).unwrap();
            std::fs::write(&written, bytes).unwrap();
            let sha = psm_core::mechanisms::hash::sha256_file(&written).unwrap();
            a.ledger()
                .delivery(Delivery {
                    camera_filename: name.into(),
                    written_path: written,
                    sha256: sha,
                    size: bytes.len() as u64,
                    via: Link::Wireless,
                    completed_at: a.clock.now_ms(),
                })
                .unwrap();
            let filed = a
                .ledger()
                .deliveries()
                .unwrap()
                .last()
                .unwrap()
                .final_path
                .clone();
            a.watcher_event(std::path::Path::new(&filed)).unwrap();
            a.app.arrival.tick().unwrap();
            assert_eq!(timing::held_across_count(), before);
        },
    );
}

#[test]
fn cr28_c6e_publish_does_not_hold_store_across_shop() {
    in_own_process(
        module_path!(),
        "cr28_c6e_publish_does_not_hold_store_across_shop",
        || {
            let a = TestApp::with_camera_and_shop().unwrap();
            let s = session(&a, "CR28-PUBLISH");
            for n in 0..2 {
                let raw = a.dir.path().join(format!("publish-{n}.ARW"));
                std::fs::write(&raw, format!("raw-{n}")).unwrap();
                let p = a
                    .store()
                    .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
                        session_id: s,
                        raw_path: raw.to_string_lossy().into_owned(),
                        raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).unwrap()),
                        captured_at: Some(a.clock.now_ms()),
                        source: psm_core::domain::photo::PhotoSource::Capture,
                        created_at: a.clock.now_ms(),
                    })
                    .unwrap();
                a.fake
                    .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
                a.review().classify(p.id, Classification::Main).unwrap();
                a.store()
                    .set_missing_preview_paths(&p.raw_path, "preview.jpg")
                    .unwrap();
            }
            let before = timing::held_across_count();
            a.app
                .publish
                .as_ref()
                .unwrap()
                .confirm_as_shown(&[s], "Publish images")
                .unwrap();
            for _ in 0..10 {
                a.tick(1100).unwrap();
                a.complete_all_renders().unwrap();
            }
            assert_eq!(timing::held_across_count(), before);
        },
    );
}

#[test]
fn cr28_c6f_research_run_does_not_hold_store_across_network() {
    in_own_process(
        module_path!(),
        "cr28_c6f_research_run_does_not_hold_store_across_network",
        || {
            let a = TestApp::with_research().unwrap();
            let s = session(&a, "CR28-RESEARCH");
            let p = a.add_photo(s, "research.ARW").unwrap();
            a.review().classify(p.id, Classification::Main).unwrap();
            let before = timing::held_across_count();
            for _ in 0..10 {
                a.tick(1100).unwrap();
            }
            assert_eq!(timing::held_across_count(), before);
        },
    );
}

#[test]
fn cr28_c6g_pricing_check_and_labels_refresh_do_not_hold_store() {
    in_own_process(
        module_path!(),
        "cr28_c6g_pricing_check_and_labels_refresh_do_not_hold_store",
        || {
            let a = TestApp::with_pricing().unwrap();
            let before = timing::held_across_count();
            a.app
                .conversations
                .key_set(Some(psm_testkit::test_app::PRICING_KEY))
                .unwrap();
            for _ in 0..20 {
                if !a.app.conversations.tick(a.clock.now_ms()).unwrap().more {
                    break;
                }
            }
            let _ = a.app.labels.summary(true).unwrap();
            assert_eq!(timing::held_across_count(), before);
        },
    );
}
