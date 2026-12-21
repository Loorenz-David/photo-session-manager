//! NE17·C6(b) — the phone feed carries a native photo's perspective (book `10M` MC-ND13 §5, `10K`
//! ND10): the phone view service over `TestApp` and the fake engine. A photo with a saved
//! perspective gets it in `PhoneComposition.perspective`, equal to the stored one; a photo without
//! one has no `perspective` key in the JSON the phone receives.
use psm_core::{
    domain::{
        composition::{Perspective, Shape},
        photo::Classification,
    },
    mechanisms::canon::canon,
    ports::clock::Clock,
    services::phone_view::{PhoneImage, phone_view},
};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;

/// The shared case of a 1.5 : 1 rectangle seen at a tilt (`perspective_cases.json`
/// `aspect.projected`), as NE16's tests use it.
fn points() -> [[f64; 2]; 4] {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../core/src/mechanisms/perspective_cases.json"
    ))
    .unwrap();
    serde_json::from_value(cases["aspect"]["projected"]["points"].clone()).unwrap()
}

/// One untemplated native session with two Main photos, developed natively.
fn shoot_two(a: &TestApp) -> (i64, [i64; 2]) {
    let session = a
        .items()
        .create_local("K", "K", "Sideboard", None)
        .unwrap()
        .1
        .session
        .id;
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let ids = ["A", "B"].map(|name| {
        let path = SyntheticScene::new(600, 400)
            .write(&a.capture_root().join("K"), name)
            .unwrap();
        let raw = canon(&path).unwrap();
        a.fake.add_image(&raw, &[name], true);
        a.watcher_event(&path).unwrap();
        a.tick(1000).unwrap();
        let photo: i64 = conn
            .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
                r.get(0)
            })
            .unwrap();
        a.review().classify(photo, Classification::Main).unwrap();
        photo
    });
    (session, ids)
}

fn shown(a: &TestApp, session: i64, photo: i64) -> PhoneImage {
    let view = phone_view(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        Shape::Square,
        Some(session),
        a.clock.now_ms(),
    )
    .unwrap()
    .session
    .unwrap();
    view.extras
        .into_iter()
        .find(|image| image.photo_id == photo)
        .unwrap_or_else(|| panic!("photo {photo} is not among the phone's extras"))
}

#[test]
fn ne17_c6b_phone_view_carries_the_stored_perspective_and_omits_it_without_one() {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    let (session, [warped, plain]) = shoot_two(&a);
    let revision = a.composition(warped).unwrap().revision;
    a.app
        .compositions
        .set_perspective(warped, points(), 1.25, revision)
        .unwrap();
    let stored = a.composition(warped).unwrap().perspective;
    assert_eq!(
        stored,
        Some(Perspective {
            points: points(),
            aspect: 1.25
        })
    );

    let with = shown(&a, session, warped);
    let with = with
        .composition
        .expect("the native photo with a perspective reaches the phone with its composition");
    assert_eq!(with.perspective, stored);
    let json = serde_json::to_value(&with).unwrap();
    assert_eq!(
        json["perspective"],
        json!({"points": points(), "aspect": 1.25})
    );

    let without = shown(&a, session, plain)
        .composition
        .expect("the native photo without a perspective reaches the phone with its composition");
    assert_eq!(without.perspective, None);
    let json = serde_json::to_value(&without).unwrap();
    assert!(json.get("rect").is_some(), "{json}");
    assert!(json.get("perspective").is_none(), "{json}");
}
