//! DS12 (book 10I MC-MT15, MC-MT16, MC-MT18, MC-MT19, MC-MT20): the sequence New session starts,
//! what stays on Properties, what Open session needs, and the "Dimensions to take" of a session.
use std::sync::{Arc, Mutex};

use super::{counted, put, stored, table, table_in};
use crate::sheet::fixtures::confirm;
use psm_core::{
    Error,
    domain::{
        attribute::CoreType,
        measuring::{
            Page, PhaseName, Position, RunOrigin, RunView, SequenceFrom, SequencePage, StepView,
            View,
        },
        property_rule::TestKind,
    },
    events::AppEvent,
    ports::events::EventSink,
    services::{
        dimension_guide::DimensionGuideService,
        requests::RequestOrigin,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::{
    AppHandles, instant, item_pick, kept,
    session_actions::{self, Sequence},
};
use psm_testkit::{TestApp, phone::TestPhone, tape::TestTape};
use serde_json::{Value as Json, json};

/// `tape::table`'s item type `table` (guide Width, Depth, Height, Extensions) and its session.
struct Rig {
    a: TestApp,
    t: TestTape,
    session: i64,
    item: i64,
}

impl Rig {
    fn new() -> Self {
        Self::of(table())
    }
    fn of((a, t, session, item): (TestApp, TestTape, i64, i64)) -> Self {
        Self {
            a,
            t,
            session,
            item,
        }
    }
    /// The rig with `values` stored first.
    fn with(values: &[(&str, Json)]) -> Self {
        let r = Self::new();
        r.put(values);
        r
    }
    fn put(&self, values: &[(&str, Json)]) {
        for (key, value) in values {
            put(&self.a, self.item, key, value.clone());
        }
    }
    fn handles(&self) -> AppHandles {
        let mut handles = self.a.app.handles();
        handles.settings.integration = Some(json!({"kind": "shopify"}));
        handles
    }
    fn templates(&self) -> TemplatesService<'_> {
        TemplatesService::new(
            self.a.store(),
            self.a.clock.as_ref(),
            &ImageOpsImpl,
            self.a.app.paths.root.join("templates"),
        )
    }
    /// A new shot of `table`'s template: (template, container).
    fn shot(&self) -> (i64, i64) {
        let template = match self.a.store().template_get("table").unwrap() {
            Some(template) => template,
            None => self.templates().create("table").unwrap(),
        };
        let template = self.templates().container_add(template.id, None).unwrap();
        let shot = template.containers.iter().map(|c| c.id).max().unwrap();
        (template.id, shot)
    }
    /// A set of `table` with these conditions, in this order.
    fn set(&self, when: &[(&str, TestKind, &str)]) {
        let rules = TemplateRulesService::new(
            self.a.store(),
            self.a.clock.as_ref(),
            &ImageOpsImpl,
            self.a.app.paths.root.join("templates"),
            Some("shopify"),
        );
        let set = rules.rule_add(self.shot().0).unwrap()[0].id;
        let conditions = when
            .iter()
            .map(|(key, test, value)| ConditionInput {
                key: (*key).into(),
                test: *test,
                values: vec![(*value).into()],
                unit: None,
            })
            .collect();
        rules.rule_conditions_set(set, conditions).unwrap();
    }
    /// A view of the guide with a shot of its own (an exported one), its size not confirmed.
    fn view(&self, name: &str) -> i64 {
        DimensionGuideService::new(self.a.store())
            .view_add("table", name, Some(self.shot().1), None)
            .unwrap()
            .views
            .iter()
            .find(|v| v.name == name)
            .unwrap()
            .id
    }
    /// The field became a text field in the shop: the run can no longer write it.
    fn becomes_text(&self, key: &str) {
        let mut definitions = Vec::new();
        self.a
            .store()
            .transaction(&mut |tx| {
                definitions = tx.attribute_definitions("shopify")?;
                Ok(())
            })
            .unwrap();
        for definition in definitions.iter_mut().filter(|d| d.key == key) {
            definition.core_type = CoreType::Text;
        }
        self.a
            .attributes(Some("shopify"))
            .import_definitions("shopify", definitions)
            .unwrap();
    }
    fn begin_for(&self, session: i64, from: SequenceFrom) -> Sequence {
        session_actions::sequence_begin(
            &self.handles(),
            RequestOrigin::Mac,
            None,
            Some(&self.t.runtime),
            session,
            from,
        )
        .unwrap()
    }
    fn begin(&self) -> Sequence {
        self.begin_for(self.session, SequenceFrom::NewSession)
    }
    fn new_run(&self) -> RunView {
        self.begin().measuring.unwrap().run.unwrap()
    }
    fn run(&self) -> RunView {
        self.t.runtime.snapshot().run.unwrap()
    }
    fn typed(&self, key: &str, text: &str) -> RunView {
        let id = self.run().run_id;
        let answer = self.t.runtime.type_value(id, key, None, text).unwrap();
        answer.run.unwrap()
    }
    fn to_take(&self) -> Vec<String> {
        let (_, labels, _) = instant::session_open_view(&self.handles(), self.session).unwrap();
        labels
    }
    /// A value written by the product form's own path: the write and its notice, nothing else.
    fn form(&self, key: &str, value: Json) {
        put(&self.a, self.item, key, value);
        self.handles().kept.item_changed(self.item);
    }
}

fn step<'a>(run: &'a RunView, key: &str) -> &'a StepView {
    run.steps.iter().find(|s| s.key == key).unwrap()
}
/// What a sequence opened: its page, and the page of the run it armed.
fn opened(sequence: &Sequence) -> (SequencePage, Option<Page>) {
    let run = sequence.measuring.as_ref().unwrap().run.as_ref();
    (sequence.page, run.map(|r| r.page))
}
const PROPERTIES: (SequencePage, Option<Page>) = (SequencePage::Properties, Some(Page::Properties));
const DIMENSIONS: (SequencePage, Option<Page>) = (SequencePage::Dimensions, Some(Page::Dimensions));
const SESSION: (SequencePage, Option<Page>) = (SequencePage::Session, None);
/// Every dimension of the guide measured (the list without a count field).
fn all_filled() -> Vec<(&'static str, Json)> {
    vec![
        ("width", json!("160")),
        ("depth", json!("45")),
        ("height", json!("71")),
        ("extension_lengths", json!(["45", "45"])),
    ]
}

struct Phone {
    phone: TestPhone,
    token: String,
}
impl Phone {
    fn on(r: &Rig) -> Self {
        let phone = TestPhone::start_following(&r.a, Arc::new(Mutex::new(r.handles())));
        phone.server.set_measuring(r.t.runtime.clone());
        let token = phone.pair(&r.a);
        Self { phone, token }
    }
    fn send(&self, path: &str, body: Option<Json>) -> (u16, Json) {
        let url = self.phone.url(&format!("/api/phone/v1{path}"));
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let client = reqwest::Client::new();
                let request = match &body {
                    Some(body) => client.post(url).json(body),
                    None => client.get(url),
                };
                let answer = request.bearer_auth(&self.token).send().await.unwrap();
                (answer.status().as_u16(), answer.json().await.unwrap())
            })
    }
    fn get(&self, path: &str) -> Json {
        let (status, body) = self.send(path, None);
        assert_eq!(status, 200, "{body}");
        body
    }
    fn post(&self, path: &str, body: Json) -> Json {
        let (status, body) = self.send(path, Some(body));
        assert_eq!(status, 200, "{body}");
        body
    }
}

// ---- DS12·C1: one list of property fields ----

/// Sets that ask for Width, Material and Height, which the shop made a text field; Extensions with
/// its count field.
fn with_property_fields() -> Rig {
    let r = Rig::new();
    counted(&r.a);
    r.becomes_text("height");
    r.set(&[
        ("width", TestKind::GreaterThan, "180"),
        ("material", TestKind::AnyOf, "oak"),
        ("height", TestKind::AnyOf, "tall"),
    ]);
    r
}

#[test]
fn ds12_c1a_properties_ask_for_what_the_run_cannot_measure() {
    let r = with_property_fields();
    let view = r.t.runtime.properties(r.session).unwrap();
    assert_eq!(view.item_type, "table");
    let keys: Vec<_> = view.fields.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, vec!["material", "height", "extensions"]);
    let run = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    let refused =
        r.t.runtime
            .field_set(run.run_id, "width", Some(json!("200")))
            .unwrap_err();
    assert_eq!(refused.code(), "invalid_value");
    assert_eq!(stored(&r.a, r.item, "width"), None);
}

#[test]
fn ds12_c1b_the_phones_fields_are_the_same_list() {
    let r = with_property_fields();
    let phone = Phone::on(&r);
    let path = format!("/sessions/{}/fields", r.session);
    let mac = serde_json::to_value(r.t.runtime.properties(r.session).unwrap()).unwrap();
    assert_eq!(phone.get(&path)["fields"], mac["fields"]);
    let (status, body) = phone.send(&format!("{path}/width"), Some(json!({"value": "200"})));
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (400, Some("invalid_value"))
    );
    assert_eq!(stored(&r.a, r.item, "width"), None);
    phone.post(&format!("{path}/extensions"), json!({"value": 2}));
    assert_eq!(stored(&r.a, r.item, "extensions"), Some(json!(2)));
}

// ---- DS12·C2, C3: which page comes first ----

#[test]
fn ds12_c2a_a_missing_type_or_property_opens_properties() {
    let r = Rig::new();
    let (_, untyped) =
        r.a.items()
            .create_local("T-2", "Untyped", "", None)
            .unwrap();
    let begun = r.begin_for(untyped.session.id, SequenceFrom::NewSession);
    assert_eq!(opened(&begun), PROPERTIES);

    // Only Material is empty, every dimension is measured.
    let r = Rig::with(&all_filled());
    r.set(&[("material", TestKind::AnyOf, "oak")]);
    assert_eq!(opened(&r.begin()), PROPERTIES);
}

#[test]
fn ds12_c2b_a_missing_dimension_opens_dimensions_also_one_a_set_asks_for() {
    let r = Rig::with(&all_filled()[1..]);
    r.set(&[
        ("width", TestKind::GreaterThan, "180"),
        ("material", TestKind::AnyOf, "oak"),
    ]);
    r.put(&[("material", json!("pine"))]);
    let begun = r.begin();
    assert_eq!(opened(&begun), DIMENSIONS);
    let run = begun.measuring.unwrap().run.unwrap();
    assert_eq!(run.origin, RunOrigin::NewSession);
    assert_eq!(run.position.unwrap().key, "width");
}

#[test]
fn ds12_c2c_an_empty_count_alone_opens_nothing() {
    // The list is measured: only its count field is empty.
    let r = Rig::with(&all_filled());
    counted(&r.a);
    assert_eq!(opened(&r.begin()), SESSION);
    // The list itself is empty too: that is an empty step.
    let r = Rig::with(&all_filled()[..3]);
    counted(&r.a);
    assert_eq!(opened(&r.begin()), DIMENSIONS);
}

#[test]
fn ds12_c2d_nothing_to_ask_opens_the_session_without_a_run() {
    let r = Rig::with(&all_filled());
    assert_eq!(opened(&r.begin()), SESSION);
    assert_eq!(
        r.a.store().active_session_id().unwrap(),
        Some(r.session),
        "the session is open"
    );
    // A type with neither a guide nor set fields.
    let (_, chair) =
        r.a.items()
            .create_local("C-1", "Chair", "chair", None)
            .unwrap();
    let begun = r.begin_for(chair.session.id, SequenceFrom::NewSession);
    assert_eq!(opened(&begun), SESSION);
    assert_eq!(
        r.a.store().active_session_id().unwrap(),
        Some(chair.session.id)
    );
}

#[test]
fn ds12_c3_an_optional_dimension_opens_dimensions_and_holds_nothing() {
    let r = Rig::with(&all_filled());
    let guide = DimensionGuideService::new(r.a.store());
    for dimension in guide.get("table").unwrap().dimensions {
        guide
            .dimension_update(dimension.id, dimension.label, None, false)
            .unwrap();
    }
    r.a.attributes(Some("shopify"))
        .clear(r.item, "depth")
        .unwrap();
    let begun = r.begin();
    assert_eq!(opened(&begun), DIMENSIONS);
    let run = begun.measuring.unwrap().run.unwrap();
    assert_eq!(run.position.as_ref().unwrap().key, "depth");
    assert!(!step(&run, "depth").required);
    assert_eq!(run.blocking, Vec::<String>::new());
    r.t.runtime.done(run.run_id).unwrap();
    assert_eq!(r.t.runtime.snapshot().run, None);
}

// ---- DS12·C4: the shop is read before the page is decided ----

/// A shop product of type `table` picked before it had a width; the shop has one since. Its item
/// holds `stored` as its width on the Mac. Answers the rig on that item's session.
fn shop_item(stored: Option<&str>) -> Rig {
    let mut r = Rig::of(table_in(TestApp::with_fake_shop().unwrap()));
    let product = r.a.fake_shop().add_product("S-1", "Shop table", None);
    {
        let mut shop = r.a.fake_shop().state.lock().unwrap();
        let listed = shop.products.iter_mut();
        listed
            .filter(|p| p.external_id == product)
            .for_each(|p| p.item_type = Some("table".into()));
    }
    let h = r.handles();
    r.item = item_pick::adopt(&h, &product).unwrap().id;
    r.session = session_actions::create_session(&h, r.item)
        .unwrap()
        .session
        .id;
    if let Some(width) = stored {
        r.put(&[("width", json!(width))]);
    }
    let mut shop = r.a.fake_shop().state.lock().unwrap();
    shop.values
        .insert(product, vec![("width".into(), json!("160"))]);
    drop(shop);
    r
}

#[test]
fn ds12_c4a_a_width_the_shop_has_is_not_asked() {
    let r = shop_item(None);
    let begun = r.begin();
    assert_eq!(opened(&begun), DIMENSIONS);
    let run = begun.measuring.unwrap().run.unwrap();
    assert_eq!(step(&run, "width").value.as_deref(), Some("160"));
    assert_eq!(run.position.unwrap().key, "depth");
}

#[test]
fn ds12_c4b_without_an_answer_from_the_shop_the_stored_values_decide() {
    for stored in [Some("140"), None] {
        for late in [false, true] {
            let r = shop_item(stored);
            {
                let mut shop = r.a.fake_shop().state.lock().unwrap();
                let read = Some("product_values".to_owned());
                if late {
                    shop.times_out = read;
                } else {
                    shop.fail_before = read;
                }
            }
            let begun = r.begin();
            let shop = r.a.fake_shop().state.lock().unwrap();
            assert_eq!((&shop.times_out, &shop.fail_before), (&None, &None), "read");
            drop(shop);
            assert_eq!(opened(&begun), DIMENSIONS);
            assert_eq!(r.a.store().active_session_id().unwrap(), Some(r.session));
            let run = begun.measuring.unwrap().run.unwrap();
            assert_eq!(step(&run, "width").value.as_deref(), stored);
            let first = if stored.is_some() { "depth" } else { "width" };
            assert_eq!(run.position.unwrap().key, first, "late={late}");
        }
    }
}

// ---- DS12·C5: what the run was started for ----

#[test]
fn ds12_c5a_new_session_raises_the_run_of_the_tape_button_and_nothing_lowers_it() {
    let r = Rig::new();
    let tool = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    assert_eq!(tool.origin, RunOrigin::Tool);
    let raised = r.new_run();
    assert_eq!(
        (raised.run_id, raised.origin),
        (tool.run_id, RunOrigin::NewSession)
    );
    let again = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    assert_eq!(
        (again.run_id, again.origin),
        (tool.run_id, RunOrigin::NewSession)
    );
}

#[test]
fn ds12_c5b_the_phone_joins_the_macs_run_the_same_way() {
    let r = Rig::new();
    let tool = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    let phone = Phone::on(&r);
    let begun = phone.post(
        &format!("/sessions/{}/sequence", r.session),
        json!({"from": "new_session"}),
    );
    assert_eq!(begun["page"], json!("dimensions"));
    let run = &begun["measuring"]["run"];
    assert_eq!(run["run_id"], json!(tool.run_id));
    assert_eq!(run["origin"], json!("new_session"));
    assert_eq!(run["views"]["mac"], json!(true));
    assert_eq!(run["views"]["phones"].as_array().unwrap().len(), 1);
    let again = phone.post("/measuring/open", json!({"session_id": r.session}));
    assert_eq!(again["measuring"]["run"]["origin"], json!("new_session"));
}

#[test]
fn ds12_c5c_the_session_is_the_active_one_before_its_run_starts() {
    let r = Rig::new();
    let (_, other) =
        r.a.items()
            .create_local("T-3", "Other", "table", None)
            .unwrap();
    let other = other.session.id;
    r.t.runtime.open(View::Mac, r.session).unwrap();
    r.a.events.0.lock().unwrap().clear();
    // Started on the phone for an item, as its Sessions screen will.
    let phone = Phone::on(&r);
    let item = r.a.store().session(other).unwrap().session.item_id.unwrap();
    let started = phone.post(
        "/sessions/start",
        json!({"from": {"kind": "item", "item_id": item}}),
    );
    assert_eq!(started["session_id"], json!(other));
    assert_eq!(started["page"], json!("dimensions"));
    assert_eq!(started["measuring"]["run"]["session_id"], json!(other));
    let events = r.a.events.0.lock().unwrap().clone();
    let switched = events.iter().position(
        |e| matches!(e, AppEvent::ActiveSessionChanged { session_id } if *session_id == Some(other)),
    );
    let armed = events.iter().position(|e| {
        matches!(e, AppEvent::MeasuringChanged { snapshot }
            if snapshot.run.as_ref().is_some_and(|run| run.session_id == other))
    });
    assert!(switched.is_some() && switched < armed, "{events:?}");
    // The Mac's window follows the phone; the message about the switch does not close the run.
    let followed = |e: &AppEvent| matches!(e, AppEvent::PhoneOpenedSession { session_id } if *session_id == Some(other));
    assert!(events.iter().any(followed));
    r.t.runtime.pump().unwrap();
    assert_eq!(r.run().session_id, other);
}

// ---- DS12·C6: Open session is refused while a required value is missing ----

/// Width and height measured, not the depth that the side view's Drawn at uses.
fn without_depth() -> Rig {
    let r = Rig::with(&[("width", json!("160")), ("height", json!("71"))]);
    confirm(&r.a, r.view("Front"), &["width"], &["height"]);
    confirm(&r.a, r.view("Side"), &["depth"], &["height"]);
    r
}

#[test]
fn ds12_c6a_open_session_is_refused_until_the_depth_is_there() {
    let r = without_depth();
    let run = r.new_run();
    assert_eq!(run.blocking, vec!["Depth"]);
    let refused = r.t.runtime.done(run.run_id).unwrap_err();
    assert!(
        matches!(&refused, Error::ValuesMissing { labels } if *labels == ["Depth"]),
        "{refused:?}"
    );
    assert_eq!(refused.to_string(), "Still needed: Depth");
    assert_eq!(r.run(), run);
    assert_eq!(r.typed("depth", "45").blocking, Vec::<String>::new());
    r.t.runtime.done(run.run_id).unwrap();
    assert_eq!(r.t.runtime.snapshot().run, None);
}

#[test]
fn ds12_c6b_the_phone_is_refused_the_same_way() {
    let r = without_depth();
    let phone = Phone::on(&r);
    let begun = phone.post(
        &format!("/sessions/{}/sequence", r.session),
        json!({"from": "new_session"}),
    );
    let run_id = begun["measuring"]["run"]["run_id"].clone();
    let (status, body) = phone.send("/measuring/done", Some(json!({"run_id": run_id})));
    assert_eq!(status, 409);
    assert_eq!(body["error"]["code"], json!("values_missing"));
    assert_eq!(body["error"]["message"], json!("Still needed: Depth"));
    assert_eq!(phone.get("/measuring")["run"], begun["measuring"]["run"]);
    phone.post(
        "/measuring/type",
        json!({"run_id": run_id, "key": "depth", "text": "45"}),
    );
    let done = phone.post("/measuring/done", json!({"run_id": run_id}));
    assert_eq!(done["measuring"]["run"], Json::Null);
    assert_eq!(done["measuring"]["closed"]["why"], json!("done"));
}

#[test]
fn ds12_c6c_a_run_from_the_tape_button_is_never_refused_and_closing_never_is() {
    let r = without_depth();
    let tool = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    assert_eq!(tool.blocking, vec!["Depth"]);
    r.t.runtime.done(tool.run_id).unwrap();
    assert_eq!(r.t.runtime.snapshot().run, None);
    // × on a New session run.
    let run = r.new_run();
    r.t.runtime.leave(View::Mac, run.run_id).unwrap();
    assert_eq!(r.t.runtime.snapshot().run, None);
}

// ---- DS12·C7: what is required, filled and blocking ----

#[test]
fn ds12_c7a_zero_fills_a_set_field_and_a_list_of_none_but_not_a_size() {
    let r = Rig::with(&[
        ("width", json!("0")),
        ("depth", json!("0")),
        ("height", json!("71")),
        ("extensions", json!(0)),
    ]);
    counted(&r.a);
    // Width chooses a set and is no size here; depth, height and the extensions are sizes.
    r.set(&[("width", TestKind::GreaterThan, "180")]);
    confirm(
        &r.a,
        r.view("Top"),
        &["depth", "extension_lengths"],
        &["height"],
    );
    let run = r.new_run();
    for key in ["width", "depth", "height", "extension_lengths"] {
        assert!(step(&run, key).required, "{key}");
    }
    assert_eq!(run.blocking, vec!["Depth"]);
}

#[test]
fn ds12_c7b_a_required_field_that_cannot_be_filled_here_is_named_not_blocking() {
    let r = Rig::with(&[("width", json!("160"))]);
    confirm(&r.a, r.view("Front"), &["width"], &["height"]);
    r.becomes_text("height");
    let run = r.new_run();
    let height = step(&run, "height");
    assert_eq!(
        (height.required, height.available, height.reason.as_deref()),
        (true, false, Some("This field is not in the shop"))
    );
    assert_eq!(run.blocking, Vec::<String>::new());
    r.t.runtime.done(run.run_id).unwrap();
}

#[test]
fn ds12_c7c_a_view_without_a_confirmed_size_requires_nothing() {
    let r = Rig::new();
    let guide = DimensionGuideService::new(r.a.store());
    for dimension in guide.get("table").unwrap().dimensions {
        guide
            .dimension_update(dimension.id, dimension.label, None, false)
            .unwrap();
    }
    confirm(&r.a, r.view("Front"), &["width"], &["height"]);
    r.view("Side");
    let run = r.new_run();
    let required: Vec<_> = run
        .steps
        .iter()
        .filter(|s| s.required)
        .map(|s| s.key.as_str())
        .collect();
    assert_eq!(required, vec!["width", "height"]);
    assert_eq!(run.blocking, vec!["Width", "Height"]);
}

#[test]
fn ds12_c7d_a_required_step_skipped_earlier_is_visited_before_the_end() {
    let mut r = without_depth();
    // The person goes on to Extensions without the depth, which blocks, and measures it.
    let at = |r: &Rig| (r.run().phase, r.run().position.map(|p| p.key));
    let run = r.new_run();
    r.t.runtime
        .choose(run.run_id, "extension_lengths", None)
        .unwrap();
    r.t.runtime
        .answer_count(run.run_id, "extension_lengths", 1)
        .unwrap();
    assert_eq!(
        r.run().position,
        Some(Position {
            key: "extension_lengths".into(),
            entry: Some(1)
        })
    );
    r.t.press(1, 450_000);
    r.a.clock.advance(500);
    r.t.wake();
    assert_eq!(at(&r), (Some(PhaseName::Ready), Some("depth".into())));
    r.t.press(2, 450_000);
    r.a.clock.advance(500);
    r.t.wake();
    assert_eq!(at(&r), (Some(PhaseName::AtDone), None));
    assert_eq!(stored(&r.a, r.item, "depth"), Some(json!("45")));

    // The same skip in a run of the tape button ends at Done.
    let mut r = without_depth();
    let tool = r.t.runtime.open(View::Mac, r.session).unwrap().run.unwrap();
    r.t.runtime
        .choose(tool.run_id, "extension_lengths", None)
        .unwrap();
    r.t.runtime
        .answer_count(tool.run_id, "extension_lengths", 1)
        .unwrap();
    r.t.press(1, 450_000);
    r.a.clock.advance(500);
    r.t.wake();
    assert_eq!(at(&r), (Some(PhaseName::AtDone), None));
}

// ---- DS12·C8: "Dimensions to take" ----

const WAIT: std::time::Duration = std::time::Duration::from_secs(5);

#[test]
fn ds12_c8a_the_session_and_the_phones_feed_name_what_is_missing_until_it_is_there() {
    let r = without_depth();
    let h = r.handles();
    let phone = Phone::on(&r);
    kept::start(&h);
    assert!(kept::wait_idle(&h, WAIT));
    let feed = |phone: &Phone| phone.get("/session")["session"]["dimensions_to_take"].clone();
    assert_eq!(r.to_take(), vec!["Depth"]);
    assert_eq!(feed(&phone), json!(["Depth"]));

    // Written in the product form: both screens are told, and both read it gone.
    r.a.events.0.lock().unwrap().clear();
    r.form("depth", json!("45"));
    assert!(kept::wait_idle(&h, WAIT));
    let told = |e: &AppEvent| matches!(e, AppEvent::SessionChanged { session_id } if *session_id == r.session);
    assert!(r.a.events.0.lock().unwrap().iter().any(told));
    assert_eq!(r.to_take(), Vec::<String>::new());
    assert_eq!(feed(&phone), json!([]));

    // Emptied again, then the guide no longer asks for it.
    r.a.attributes(Some("shopify"))
        .clear(r.item, "depth")
        .unwrap();
    h.kept.item_changed(r.item);
    assert!(kept::wait_idle(&h, WAIT));
    assert_eq!(r.to_take(), vec!["Depth"]);
    let guide = DimensionGuideService::new(r.a.store());
    let side = guide.get("table").unwrap().views[1].id;
    guide.view_drawn_at_set(side, None).unwrap();
    h.events.emit(AppEvent::GuideSaved {
        item_type: "table".into(),
    });
    assert!(kept::wait_idle(&h, WAIT));
    assert_eq!(r.to_take(), Vec::<String>::new());
    assert_eq!(feed(&phone), json!([]));
}

#[test]
fn ds12_c8b_a_published_session_and_a_type_without_a_guide_name_nothing() {
    let r = without_depth();
    assert_eq!(r.to_take(), vec!["Depth"]);
    r.a.mark_published(r.session).unwrap();
    assert_eq!(r.to_take(), Vec::<String>::new());
    let (_, chair) =
        r.a.items()
            .create_local("C-1", "Chair", "chair", None)
            .unwrap();
    let (_, labels, _) = instant::session_open_view(&r.handles(), chair.session.id).unwrap();
    assert_eq!(labels, Vec::<String>::new());
}

#[test]
fn ds12_c8c_taking_them_opens_dimensions_for_open_session() {
    let r = without_depth();
    // Material is empty, which New session would ask first.
    r.set(&[("material", TestKind::AnyOf, "oak")]);
    let begun = r.begin_for(r.session, SequenceFrom::DimensionsToTake);
    assert_eq!(opened(&begun), DIMENSIONS);
    let run = begun.measuring.unwrap().run.unwrap();
    assert_eq!(run.origin, RunOrigin::NewSession);
    assert_eq!(run.position.unwrap().key, "depth");
}
