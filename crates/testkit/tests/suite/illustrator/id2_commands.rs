//! ID2·U5: the illustrator through the wired App (master plan illustrator §4.6, §5 IS1, IS8, DI5.2,
//! DI5.7): the strip's list, the event, the cut-out and value-event wiring. The research fakes
//! (image edit, model, cut-out) stand in through `ResearchTestSeams`; nothing leaves the machine.

use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition, Provenance},
    events::AppEvent,
    ports::{clock::Clock, secrets::SecretStore},
    services::{
        dimension_guide::DimensionGuideService,
        template_placement::{HandAction, drop_on_container},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    domain::Stage,
    fakes::{FakeImageEdit, FakeModel},
    illustrate::{clear::clear_white, cutout::FakeCutout, mask::Mask},
    illustrator::api::IllustratorApi,
};
use psm_testkit::TestApp;
use serde_json::{Value as Json, json};
use std::sync::Arc;

const TYPE: &str = "Dining chairs";
const W: &str = "custom.width";
const H: &str = "custom.height";

fn fx(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}
fn drawing(name: &str) -> Vec<u8> {
    fx(&format!("drawings/{name}.png"))
}
fn silhouette(name: &str) -> Mask {
    clear_white(&image::load_from_memory(&drawing(name)).unwrap().to_rgb8()).silhouette
}
fn check_answer(name: &str) -> Json {
    let all: Json = serde_json::from_slice(&fx("responses/checks.json")).unwrap();
    let mut answer = all[name].clone();
    answer.as_object_mut().unwrap().remove("usage");
    answer
}

pub(crate) struct Ill {
    pub(crate) a: TestApp,
    pub(crate) session: i64,
    pub(crate) item: i64,
    pub(crate) front: i64,
    pub(crate) side: i64,
}

/// A Dining chairs item (width 45, height 80 cm) with a two-shot template and a guide: Front on
/// shot 1, Side on shot 2 (both with the width and height lines); the illustrator's fakes ready.
pub(crate) fn ill() -> Ill {
    let a = TestApp::with_research_fakes_only().unwrap();
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-id2-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.illustrator = Some(json!({"quiet_seconds": 1, "prices": [
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
    ]}));
    psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
    let definitions: Vec<Definition> = [(W, "Width"), (H, "Height")]
        .into_iter()
        .map(|(key, label)| Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm": {"CENTIMETERS": 100},
                                "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let containers: Vec<i64> = templates
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect();
    let guides = DimensionGuideService::new(a.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    let front = guides
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let side = guides
        .view_add(TYPE, "Side", Some(containers[1]), None)
        .unwrap()
        .views[1]
        .id;
    for view in [front, side] {
        crate::sheet::fixtures::confirm(&a, view, &[W], &[H]);
    }
    let (item, session) = a
        .items()
        .create_local("ID2-APP-1", "Dining chair", TYPE, None)
        .unwrap();
    for (key, value) in [(W, "45"), (H, "80")] {
        a.attributes(Some("shopify"))
            .set_value(
                item.id,
                key,
                json!({"value": value, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    Ill {
        a,
        session: session.session.id,
        item: item.id,
        front,
        side,
    }
}

impl Ill {
    pub(crate) fn api(&self) -> Arc<dyn IllustratorApi> {
        self.a.app.illustrator.clone().expect("the illustrator")
    }
    fn fakes(&self) -> &psm_testkit::test_app::ResearchFakes {
        self.a.research_fakes()
    }
    /// The styled pass for `name`: cut-out, the image edit's drawing, a passing check.
    pub(crate) fn styled(&self, name: &str) {
        self.fakes().cutout.set(FakeCutout::new(silhouette(name)));
        self.fakes()
            .image
            .reply(psm_research::fakes::drawing_of_crop(&drawing(name)), None);
        self.fakes()
            .model
            .reply(Stage::Check, "check:1", check_answer(name));
    }
    /// A photo dropped on shot `n` with the fixture photo `name` as its adjusted preview.
    pub(crate) fn shoot(&self, n: i64, name: &str) -> i64 {
        let photo = self
            .a
            .add_photo(self.session, &format!("IMG_{n}_{name}.ARW"))
            .unwrap();
        let hand = HandAction {
            store: self.a.store(),
            clock: self.a.clock.as_ref(),
            events: self.a.app.events.as_ref(),
            history: self.a.app.history.as_ref(),
            shots: self.a.app.camera_runtime.current_shots(),
        };
        drop_on_container(&hand, photo.id, n).unwrap();
        let store = self.a.store();
        store.adjusted_event(&photo.raw_path, false).unwrap();
        let generation = store.adjusted_gen(&photo.raw_path).unwrap();
        let path = self
            .a
            .dir
            .path()
            .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
        std::fs::write(&path, fx(&format!("photos/{name}.jpg"))).unwrap();
        store
            .complete_preview(
                &photo.raw_path,
                generation,
                path.to_str().unwrap(),
                None,
                None,
            )
            .unwrap();
        photo.id
    }
    /// `App::research_tick` after `ms` (the quiet time passes, the run starts and runs).
    fn tick(&self, ms: i64) {
        self.a.clock.advance(ms);
        self.a.app.research_tick(self.a.clock.now_ms()).unwrap();
    }
    fn changed_events(&self) -> usize {
        self.a
            .events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, AppEvent::IllustrationsChanged { session_id } if *session_id == self.session))
            .count()
    }
    fn calls(&self) -> i64 {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    }
    fn webp_sha(&self, view: i64) -> Option<String> {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT webp_sha FROM illustrations WHERE session_id=?1 AND view_id=?2",
                [self.session, view],
                |r| r.get(0),
            )
            .unwrap()
    }
    pub(crate) fn front_delivered(&self) {
        self.styled("sideboard_front");
        self.shoot(1, "sideboard_front");
        self.tick(1_100);
    }
}

// ---- C29: the list ----------------------------------------------------------------------------

#[test]
fn id2_c29a_two_cards_in_guide_order() {
    let s = ill();
    s.front_delivered();
    let view = s.api().list(s.session).unwrap();
    assert!(view.needs_approval);
    assert_eq!(view.cards.len(), 2);
    let (front, side) = (&view.cards[0], &view.cards[1]);
    assert_eq!(
        (
            front.view_id,
            front.name.as_str(),
            front.state.as_str(),
            front.shot
        ),
        (s.front, "Front", "to_check", Some(1))
    );
    let path = front.webp_path.as_ref().expect("Front's WebP");
    assert!(path.is_file(), "{path:?}");
    assert!(path.starts_with(s.a.app.paths.root.join("illustrations")));
    assert_eq!(
        (
            side.view_id,
            side.name.as_str(),
            side.state.as_str(),
            side.shot
        ),
        (s.side, "Side", "waiting", Some(2))
    );
    assert_eq!(side.webp_path, None);
    assert_eq!(side.illustration_id, None);
}

#[test]
fn id2_c29b_queued_run_is_drawing_and_no_guide_no_cards() {
    let s = ill();
    s.front_delivered();
    s.shoot(2, "dchairA_side");
    s.api().draw(s.session, s.side).unwrap();
    let view = s.api().list(s.session).unwrap();
    assert_eq!(view.cards[1].state, "queued");
    assert_eq!(view.cards[0].state, "to_check");
    let (_, other) =
        s.a.items()
            .create_local("ID2-APP-2", "Sideboard", "Sideboard", None)
            .unwrap();
    assert!(s.api().list(other.session.id).unwrap().cards.is_empty());
}

// ---- C30: the event ---------------------------------------------------------------------------

#[test]
fn id2_c30a_one_event_after_the_run_commits() {
    let s = ill();
    s.styled("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.tick(100);
    // UCl VW.6: the scan tells the window that Front is `ready` while its quiet time runs;
    // nothing committed yet.
    assert_eq!(s.changed_events(), 1, "nothing committed yet");
    s.tick(1_000);
    // UCa QS.3: one when the run is queued, one when it starts, one after its result commits.
    assert_eq!(s.changed_events(), 1 + 3);
    assert!(s.webp_sha(s.front).is_some());
}

#[test]
fn id2_c30b_approve_then_value_change_one_event_each() {
    let s = ill();
    s.front_delivered();
    let id = s.api().list(s.session).unwrap().cards[0]
        .illustration_id
        .unwrap();
    let before = s.changed_events();
    s.api().approve(id).unwrap();
    assert_eq!(s.changed_events(), before + 1);
    s.a.attributes(Some("shopify"))
        .set_value(
            s.item,
            W,
            json!({"value": "50", "unit": "CENTIMETERS"}),
            Provenance::Human,
        )
        .unwrap();
    s.tick(0);
    assert_eq!(s.changed_events(), before + 2);
}

// ---- C31: the wiring --------------------------------------------------------------------------

#[test]
fn id2_c31a_placed_photo_drawn_through_the_app() {
    let s = ill();
    s.styled("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.tick(1_100);
    let state: (String, String) = rusqlite::Connection::open(s.a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT r.state, i.state FROM research_runs r, illustrations i \
             WHERE r.trigger='illustrate' AND i.session_id=r.session_id AND i.view_id=?1",
            [s.front],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(state, ("finished".to_owned(), "to_check".to_owned()));
    assert_eq!(s.fakes().image.requests().len(), 1, "the styled pass ran");
}

#[test]
fn id2_c31b_form_save_redraws_within_one_turn_without_a_call() {
    let s = ill();
    s.front_delivered();
    let before = s.webp_sha(s.front).unwrap();
    let calls = s.calls();
    s.a.attributes(Some("shopify"))
        .set_value(
            s.item,
            W,
            json!({"value": "50", "unit": "CENTIMETERS"}),
            Provenance::Human,
        )
        .unwrap();
    s.tick(0);
    assert_ne!(s.webp_sha(s.front).unwrap(), before, "redrawn");
    assert_eq!(s.calls(), calls, "zero calls");
    let snapshot: Json = serde_json::from_str(
        &rusqlite::Connection::open(s.a.app.paths.db())
            .unwrap()
            .query_row(
                "SELECT values_snapshot FROM illustrations WHERE view_id=?1",
                [s.front],
                |r| r.get::<_, String>(0),
            )
            .unwrap(),
    )
    .unwrap();
    assert_eq!(snapshot[W]["value"], "50");
}
