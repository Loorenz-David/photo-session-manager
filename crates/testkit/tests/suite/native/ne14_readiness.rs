//! NE14: the report and the deliberate Re-develop action at their service/lane boundaries.
use psm_core::{
    domain::{
        composition::{CompositionState, Origin},
        develop::{
            Calibration, CameraBaseline, DevelopMeasure, DevelopSource, EngineIdentity,
            FinishRequest, Finished, LanePurpose, LaneRequest, Layer, LayerName, LinearFrame,
            PinState, RawInfo, RecipeLayers,
        },
        photo::{Classification, NewPhoto, Photo, PhotoSource},
    },
    events::AppEvent,
    mechanisms::composition::{default_rect, turned_frame},
    ports::{
        clock::Clock,
        develop::{DevelopEngine, DevelopLane, DevelopStore},
    },
    services::{develop::DevelopService, looks::LooksService},
};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use rusqlite::Connection;
use serde_json::json;
use std::{path::Path, sync::Arc, thread, time::Duration};

fn app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Chair", None)
        .unwrap()
        .1
        .session
        .id
}
fn shoot(a: &TestApp, sku: &str, name: &str) -> Photo {
    let raw = SyntheticScene::new(600, 400)
        .write(&a.capture_root().join(sku), name)
        .unwrap();
    let canonical = psm_core::mechanisms::canon::canon(&raw).unwrap();
    a.fake.add_image(&canonical, &[name], true);
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let id: i64 = db(a)
        .query_row(
            "SELECT id FROM photos WHERE raw_path=?1",
            [canonical],
            |r| r.get(0),
        )
        .unwrap();
    a.review().classify(id, Classification::Main).unwrap();
    a.store().photo(id).unwrap()
}
fn measures(a: &TestApp, kind: &str) -> Vec<DevelopMeasure> {
    a.app
        .store
        .develop_measures()
        .unwrap()
        .into_iter()
        .filter(|m| m.kind == kind)
        .collect()
}
fn exposure(n: i64) -> Layer {
    let mut v = Layer::new();
    v.insert("exposure".into(), json!(n));
    v
}

fn direct_photo(a: &TestApp, session_id: i64, name: &str) -> Photo {
    let raw = SyntheticScene::new(600, 400)
        .write(&a.dir.path().join("manual"), name)
        .unwrap();
    a.store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap()
}

struct NewDecoder {
    inner: Arc<psm_testkit::fake_develop::FakeDevelopEngine>,
}
impl DevelopEngine for NewDecoder {
    fn identity(&self) -> psm_core::Result<EngineIdentity> {
        let mut v = self.inner.identity()?;
        v["raw_decoder"] = json!("fake-2");
        Ok(v)
    }
    fn warm_up(&self) -> psm_core::Result<()> {
        self.inner.warm_up()
    }
    fn raw_info(&self, raw: &Path) -> psm_core::Result<RawInfo> {
        self.inner.raw_info(raw)
    }
    fn develop(
        &self,
        req: &psm_core::domain::develop::DevelopRequest,
    ) -> psm_core::Result<LinearFrame> {
        self.inner.develop(req)
    }
    fn finish(&self, frame: LinearFrame, req: &FinishRequest) -> psm_core::Result<Finished> {
        self.inner.finish(frame, req)
    }
}
fn change_decoder(a: &TestApp) {
    a.app
        .develop
        .set_engine(
            Arc::new(NewDecoder {
                inner: a.fake_engine.clone(),
            }),
            a.fake_analysis.clone(),
        )
        .unwrap();
}

#[test]
fn c1a_first_native_preview_records_arrival_delay_once() {
    let a = app();
    let s = session(&a, "NE14A");
    let photo = direct_photo(&a, s, "first.arw");
    a.app.develop_service.resolve(photo.id).unwrap();
    a.clock.advance(1300);
    while a.app.develop.pump().unwrap() {}
    let recorded = measures(&a, "arrival_preview");
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].ms, 1300);
    a.app.develop_service.resolve(photo.id).unwrap();
    a.tick(0).unwrap();
    assert_eq!(measures(&a, "arrival_preview").len(), 1);
}

#[test]
fn c1b_interactive_and_output_render_timings_are_recorded() {
    let a = app();
    let s = session(&a, "NE14T");
    let photo = shoot(&a, "NE14T", "timed.arw");
    let spec = match a.app.develop_service.shadow_start(photo.id).unwrap() {
        psm_core::services::develop::ShadowStart::Render { spec, .. } => *spec,
        _ => panic!("expected render"),
    };
    a.fake_engine.hold();
    let lane = a.app.develop.clone();
    let id = photo.id;
    let wanted = a.fake_engine.started().len() + 1;
    let worker =
        thread::spawn(move || lane.render_now(id, LanePurpose::Interactive, spec).unwrap());
    for _ in 0..200 {
        if a.fake_engine.started().len() >= wanted {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    a.clock.advance(90);
    a.fake_engine.release();
    worker.join().unwrap();
    assert_eq!(measures(&a, "interactive")[0].ms, 90);
    a.app.export.run(s).unwrap();
    a.fake_engine.hold();
    let wanted = a.fake_engine.started().len() + 1;
    thread::scope(|scope| {
        let worker = scope.spawn(|| a.tick(0).unwrap());
        for _ in 0..200 {
            if a.fake_engine.started().len() >= wanted {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        a.clock.advance(2100);
        a.fake_engine.release();
        worker.join().unwrap();
    });
    assert_eq!(measures(&a, "output")[0].ms, 2100);
    assert_eq!(measures(&a, "interactive").len(), 1);
    assert_eq!(measures(&a, "output").len(), 1);
}

#[test]
fn c1c_terminal_native_failure_is_counted_once_and_health_names_file() {
    let a = app();
    let s = session(&a, "NE14F");
    let photo = shoot(&a, "NE14F", "broken.arw");
    a.app
        .store
        .enqueue_develop_job(
            "develop_native",
            photo.id,
            LanePurpose::Background,
            1,
            a.clock.now_ms(),
        )
        .unwrap();
    for _ in 0..8 {
        a.fake_engine
            .fail_next(psm_core::Error::InvalidData("engine failure".into()));
        a.tick(60_000).unwrap();
    }
    let status: String = db(&a)
        .query_row(
            "SELECT status FROM jobs WHERE kind='develop_native' ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "failed");
    assert_eq!(measures(&a, "develop_failed").len(), 1);
    let health = a.app.health.report("", true, true);
    assert!(health.items.iter().any(|item| !item.ok
        && item.code == format!("develop_failed.{}", photo.id)
        && item.detail.contains("broken.arw")));
    let _ = s;
}

#[test]
fn c1c_a_failure_stays_counted_after_more_than_5000_interactive_renders() {
    let a = app();
    a.app.readiness.record("develop_failed", 0).unwrap();
    for _ in 0..5001 {
        a.clock.advance(1);
        a.app
            .store
            .record_develop_measure(&DevelopMeasure {
                kind: "interactive".into(),
                ms: 90,
                at: a.clock.now_ms(),
            })
            .unwrap();
    }
    assert_eq!(a.app.readiness.get().unwrap().nd1.failed, 1);
}

#[test]
fn c4a_session_redevelop_refreshes_following_look_pinned_and_pinned() {
    let mut a = app();
    let s = session(&a, "NE14P");
    let mut layers = RecipeLayers::default();
    layers.global.insert("contrast".into(), json!(10));
    let look = LooksService::new(a.app.store.as_ref())
        .create("Old look", &layers, None, a.clock.now_ms())
        .unwrap();
    a.settings_set(&json!({"development":{"main_look":look.id}}))
        .unwrap();
    let photos = ["follow.arw", "look.arw", "pinned.arw"].map(|name| shoot(&a, "NE14P", name));
    for photo in &photos[1..] {
        a.app
            .develop_service
            .adjust(photo.id, LayerName::Global, &exposure(10), None)
            .unwrap();
    }
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, photos[2].id))
        .unwrap();
    assert_eq!(
        photos
            .iter()
            .map(|p| a.app.develop_service.get(p.id).unwrap().pin_state)
            .collect::<Vec<_>>(),
        vec![PinState::Following, PinState::LookPinned, PinState::Pinned]
    );
    layers.global.insert("contrast".into(), json!(20));
    a.app
        .develop_service
        .save_look(look.id, &layers, None)
        .unwrap();
    a.app
        .develop_service
        .put_baseline(&CameraBaseline {
            camera_key: "FAKE|SCENE-1".into(),
            rev: 0,
            calibration: Calibration {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                lut_digest: None,
            },
            tone_curve: vec![],
            chart_edition: "test".into(),
            delta_e_mean: None,
            delta_e_max: None,
            created_at: None,
        })
        .unwrap();
    a.app.develop_service.set_session_layer(s, &layers).unwrap();
    a.fake_engine.set_os_build("new-os");
    a.app.develop_service.redevelop(Some(s), &[]).unwrap();
    let rows = photos.map(|p| a.app.develop_service.get(p.id).unwrap());
    assert!(
        rows.iter()
            .all(|r| r.engine.as_deref().is_some_and(|s| s.contains("new-os")))
    );
    assert_eq!(rows[1].look_rev, Some(2));
    assert_eq!(rows[2].look_rev, Some(2));
    assert!(
        rows.iter()
            .all(|r| r.baseline_rev == Some(1) && r.session_rev == Some(1))
    );
    assert_eq!(rows[2].pin_state, PinState::Pinned);
}

#[test]
fn c3a_mark_changes_report_and_event_without_switching_source() {
    let a = app();
    let _s = session(&a, "NE14READY");
    let _photo = shoot(&a, "NE14READY", "camera.arw");
    let settings = std::fs::read(a.app.paths.settings()).unwrap();
    let events = || {
        a.events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, AppEvent::ReadinessChanged))
            .count()
    };
    let initial = events();
    assert!(!a.app.readiness.get().unwrap().ready);
    for day in 0..14 {
        if day > 0 {
            a.clock.advance(86_400_000);
        }
        for _ in 0..36 {
            a.app.readiness.record("arrival_preview", 1000).unwrap();
        }
    }
    let r = a.app.readiness.get().unwrap();
    assert!(r.nd1.passed && !r.ready);
    assert_eq!(events(), initial + 1);
    a.app
        .develop_service
        .put_baseline(&CameraBaseline {
            camera_key: "FAKE|SCENE-1".into(),
            rev: 0,
            calibration: Calibration {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                lut_digest: None,
            },
            tone_curve: vec![],
            chart_edition: "test".into(),
            delta_e_mean: Some(2.0),
            delta_e_max: Some(4.0),
            created_at: None,
        })
        .unwrap();
    let r = a.app.readiness.get().unwrap();
    assert!(r.nd2.passed && !r.ready);
    assert_eq!(events(), initial + 2);
    for _ in 0..20 {
        a.app.readiness.record("interactive", 90).unwrap();
        a.app.readiness.record("output", 2100).unwrap();
    }
    let r = a.app.readiness.get().unwrap();
    assert!(r.nd4.passed && !r.ready);
    assert_eq!(events(), initial + 3);
    let r = a.app.readiness.mark_look_approved(true).unwrap();
    assert!(r.ready);
    assert_eq!(events(), initial + 4);
    assert_eq!(std::fs::read(a.app.paths.settings()).unwrap(), settings);
    assert_eq!(a.app.settings.development.source, DevelopSource::Native);
}

#[test]
fn c4c_capture_one_photo_in_selection_is_untouched() {
    let a = app();
    let _session = session(&a, "NE14C");
    let photo = shoot(&a, "NE14C", "c.arw");
    db(&a)
        .execute(
            "UPDATE photo_develop SET source='capture_one' WHERE photo_id=?1",
            [photo.id],
        )
        .unwrap();
    let before = a.app.develop_service.get(photo.id).unwrap();
    assert!(
        a.app
            .develop_service
            .redevelop(None, &[photo.id])
            .unwrap()
            .is_empty()
    );
    assert_eq!(a.app.develop_service.get(photo.id).unwrap(), before);
}

#[test]
fn c4b_changed_pinned_hash_dirties_its_session_but_equal_following_does_not() {
    let mut a = app();
    let s = session(&a, "NE14B");
    let mut layers = RecipeLayers::default();
    layers.global.insert("contrast".into(), json!(10));
    let look = LooksService::new(a.app.store.as_ref())
        .create("Old look", &layers, None, a.clock.now_ms())
        .unwrap();
    a.settings_set(&json!({"development":{"main_look":look.id}}))
        .unwrap();
    let pinned = shoot(&a, "NE14B", "p.arw");
    let following = shoot(&a, "NE14B", "f.arw");
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, pinned.id))
        .unwrap();
    layers.global.insert("contrast".into(), json!(20));
    a.app
        .develop_service
        .save_look(look.id, &layers, None)
        .unwrap();
    let before = a.app.develop_service.get(pinned.id).unwrap();
    let following_before = a.app.develop_service.get(following.id).unwrap();
    let seq = a.store().session(s).unwrap().session.change_seq;
    a.app.develop_service.redevelop(Some(s), &[]).unwrap();
    let after = a.app.develop_service.get(pinned.id).unwrap();
    assert_eq!(after.retouch_gen, before.retouch_gen + 1);
    assert_eq!(a.store().session(s).unwrap().session.change_seq, seq + 1);
    assert_eq!(
        a.app.develop_service.get(following.id).unwrap().retouch_gen,
        following_before.retouch_gen
    );
}

#[test]
fn c4d_visible_preview_precedes_redevelop_background_batch() {
    let a = app();
    let s = session(&a, "NE14Q");
    let batch = ["a.arw", "b.arw", "c.arw"].map(|name| shoot(&a, "NE14Q", name));
    let _other = session(&a, "NE14V");
    let visible = shoot(&a, "NE14V", "visible.arw");
    let spec = match a.app.develop_service.shadow_start(visible.id).unwrap() {
        psm_core::services::develop::ShadowStart::Render { spec, .. } => *spec,
        _ => panic!(),
    };
    a.fake_engine.set_os_build("new-os");
    a.app.develop_service.redevelop(Some(s), &[]).unwrap();
    let before = a.fake_engine.started().len();
    a.app.develop.request(LaneRequest::new(
        visible.id,
        LanePurpose::VisiblePreview,
        spec,
        Box::new(|result| {
            result.unwrap();
        }),
    ));
    assert!(a.app.develop.pump().unwrap());
    assert_eq!(
        a.fake_engine.started()[before].raw,
        std::path::PathBuf::from(&visible.raw_path)
    );
    while a.app.develop.pump().unwrap() {}
    assert_eq!(a.fake_engine.started().len() - before, 4);
    for p in batch {
        assert!(
            a.fake_engine
                .started()
                .iter()
                .skip(before + 1)
                .any(|r| r.raw.as_os_str() == std::ffi::OsStr::new(&p.raw_path))
        );
    }
}

#[test]
fn c5a_decoder_change_remakes_default_and_flags_user_framing() {
    let a = app();
    let s = session(&a, "NE14D");
    let default = shoot(&a, "NE14D", "default.arw");
    let user = shoot(&a, "NE14D", "user.arw");
    db(&a)
        .execute(
            "UPDATE compositions SET x=0.1,y=0.1,w=0.5,h=0.5 WHERE photo_id=?1",
            [default.id],
        )
        .unwrap();
    db(&a)
        .execute(
            "UPDATE compositions SET origin='user' WHERE photo_id=?1",
            [user.id],
        )
        .unwrap();
    change_decoder(&a);
    a.app.develop_service.redevelop(Some(s), &[]).unwrap();
    let d = a.store().composition(default.id).unwrap();
    let u = a.store().composition(user.id).unwrap();
    assert_eq!(d.state, CompositionState::Ok);
    assert_eq!(
        d.rect,
        Some(default_rect(
            d.kind,
            d.shape,
            d.orientation,
            turned_frame(d.frame().unwrap(), d.quarter_turns)
        ))
    );
    assert_eq!(d.fingerprint.unwrap().native.unwrap().raw_decoder, "fake-2");
    assert_eq!(u.origin, Origin::User);
    assert_eq!(u.state, CompositionState::NeedsReview);
    assert_eq!(
        u.review_reason,
        Some(psm_core::domain::composition::ReviewReason::Geometry)
    );
}

#[test]
fn c5b_decoder_change_without_redevelop_leaves_photos_and_files_alone() {
    let mut a = app();
    let _s = session(&a, "NE14R");
    let photos = ["default.arw", "user.arw"].map(|name| shoot(&a, "NE14R", name));
    db(&a)
        .execute(
            "UPDATE compositions SET origin='user' WHERE photo_id=?1",
            [photos[1].id],
        )
        .unwrap();
    let before = photos.clone().map(|p| {
        (
            a.store().composition(p.id).unwrap(),
            a.app.develop_service.get(p.id).unwrap(),
        )
    });
    a.restart_with_startup().unwrap();
    change_decoder(&a);
    a.tick(0).unwrap();
    let after = photos.map(|p| {
        (
            a.store().composition(p.id).unwrap(),
            a.app.develop_service.get(p.id).unwrap(),
        )
    });
    assert_eq!(after, before);
}

#[test]
fn c6a_redevelop_selection_is_one_undo_step_and_restores_recipe() {
    let a = app();
    let s = session(&a, "NE14U");
    let x = shoot(&a, "NE14U", "x.arw");
    let y = shoot(&a, "NE14U", "y.arw");
    let before = [x.id, y.id].map(|id| a.app.develop_service.get(id).unwrap());
    a.fake_engine.set_os_build("changed");
    a.app
        .develop_service
        .redevelop(None, &[x.id, y.id])
        .unwrap();
    assert_eq!(a.history().state(s).undo.as_deref(), Some("Re-develop"));
    a.history().undo(s).unwrap();
    let after = [x.id, y.id].map(|id| a.app.develop_service.get(id).unwrap());
    assert_eq!(
        after.clone().map(|r| r.resolved_hash),
        before.clone().map(|r| r.resolved_hash)
    );
    assert_eq!(
        after.clone().map(|r| r.engine),
        before.clone().map(|r| r.engine)
    );
    assert_eq!(after.map(|r| r.pins()), before.map(|r| r.pins()));
}
