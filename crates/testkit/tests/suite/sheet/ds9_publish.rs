//! DS9 (book `08D` MC-DI13 "Before freezing", MC-DI12, §32 point 11; `07A` MC-10): publishing brings
//! the drawings to the present plan and freezes those files. One test per criterion row of
//! `plans/DS9_publish_and_redo.md` (C1 to C4, C8; C5 to C7 are the research engine's
//! `ds9_redo.rs`). The product and the fake shop are DS5's (`ds5_files.rs`), with a depth where a
//! row needs one; nothing leaves the machine.

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Provenance},
        dimension_guide::GuideLineSpec,
        illustration::DeliveredFormat,
        publish::PublishPreviewItem,
        session::PublishStep,
    },
    services::{
        attributes::AttributesService, dimension_guide::DimensionGuideService,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use serde_json::{Value as Json, json};

use super::{
    ds5_files::{DRAWINGS, Files, H, TYPE, W, definition, setup},
    fixtures::confirm,
};

const D: &str = "custom.depth";
const PRICE: &str = "custom.price";

impl Files {
    fn guides(&self) -> DimensionGuideService<'_> {
        DimensionGuideService::new(self.a.store())
    }
    /// A value of the item; nothing looks at it yet (no research turn).
    fn put(&self, key: &str, cm: &str) {
        self.a
            .attributes(Some("shopify"))
            .set_value(
                self.sessions[0].1,
                key,
                json!({"value": cm, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    fn preview(&self) -> PublishPreviewItem {
        let publish = self.a.app.publish.as_ref().unwrap();
        publish.preview(&[self.session()]).unwrap().items.remove(0)
    }
    /// (sent, not ready) of the confirmation.
    fn counts(&self) -> (usize, usize) {
        let item = self.preview();
        (item.drawings_sent, item.drawings_not_ready)
    }
    /// Every paid call the fakes received.
    fn calls(&self) -> usize {
        let fakes = self.a.research_fakes();
        fakes.image.requests().len() + fakes.model.requests().len()
    }
    /// The files the publish froze, in order.
    fn frozen(&self) -> Vec<(String, DeliveredFormat)> {
        self.latest()
            .frozen_illustrations
            .into_iter()
            .map(|f| (f.webp_sha, f.format))
            .collect()
    }
    /// The bytes the shop received for the drawings, by their sha, in order.
    fn sent(&self) -> Vec<String> {
        self.drawings_staged()
            .into_iter()
            .map(|(_, _, sha)| sha.expect("uploaded"))
            .collect()
    }
    fn shop_list(&self) -> Option<Json> {
        let link = self.a.store().item_link(self.sessions[0].1, "shopify");
        let external = link.unwrap().unwrap().external_id;
        self.a.fake_shop().file_list(&external, DRAWINGS)
    }
    fn done(&self) {
        self.drain();
        let item = self.latest();
        assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    }
    fn sheet(&self, sha: &str) -> image::RgbaImage {
        let path = self.files().delivered_path(sha, DeliveredFormat::Png);
        image::open(path).unwrap().to_rgba8()
    }
    /// The item has a depth (45 cm) and the side is drawn at it.
    fn with_depth(&self) {
        let shop = self.a.fake_shop();
        shop.state.lock().unwrap().definitions.push(definition(
            D,
            CoreType::Dimension,
            AttributeGroup::Details,
        ));
        AttributesService::new(self.a.store(), self.a.clock.as_ref(), Some("shopify"))
            .refresh_schema(shop)
            .unwrap();
        self.guides().dimension_add(TYPE, D).unwrap();
        confirm(&self.a, self.views[1], &[D], &[H]);
        self.put(D, "45");
    }
    /// One more view with a shot of its own and no lines.
    fn add_view(&mut self, name: &str, detail_of: Option<i64>, across: &str, down: &str) {
        let templates = TemplatesService::new(
            self.a.store(),
            self.a.clock.as_ref(),
            &ImageOpsImpl,
            self.a.app.paths.root.join("templates"),
        );
        let template = templates.get(TYPE).unwrap().unwrap().id;
        let containers = templates.container_add(template, None).unwrap().containers;
        let guides = DimensionGuideService::new(self.a.store());
        let guide = guides
            .view_add(TYPE, name, containers.last().map(|c| c.id), detail_of)
            .unwrap();
        let view = guide.views.last().unwrap().id;
        for line in guide.lines.iter().filter(|l| l.view_id == view) {
            guides.line_remove(line.id).unwrap();
        }
        confirm(&self.a, view, &[across], &[down]);
        self.views.push(view);
    }
}

/// How high the piece stands on its sheet, read in the sheet's middle (its lines are around it).
fn stands(sheet: &image::RgbaImage) -> u32 {
    let top = (0..1600).find(|y| sheet.get_pixel(800, *y)[3] > 127);
    1360 - top.unwrap()
}

/// Front, side and top (180 × 75 × 45 cm) and a detail of the front, all drawn and ready.
fn front_side_top_and_detail() -> Files {
    let mut f = setup();
    f.with_depth();
    f.add_view("Top", None, W, D);
    let front = f.views[0];
    f.add_view("Leg", Some(front), W, H);
    for n in 1..=4 {
        f.draw(0, n);
    }
    f
}

// ---- C1 --------------------------------------------------------------------------------------

#[test]
fn ds9_c1_a_height_changed_just_before_publishing_is_what_the_shop_gets() {
    let f = setup();
    f.draw(0, 1);
    f.draw(0, 2);
    let before = [f.row(0, 0).1, f.row(0, 1).1];
    // 1020 px over 180 cm: 75 cm are 425 px high.
    assert!(stands(&f.sheet(&before[0])).abs_diff(425) <= 1);
    let calls = f.calls();
    f.put(H, "90");
    f.confirm();
    let now = [f.row(0, 0).1, f.row(0, 1).1];
    assert!(now[0] != before[0] && now[1] != before[1]);
    assert_eq!(
        f.frozen(),
        now.clone().map(|sha| (sha, DeliveredFormat::Png)),
        "frozen: the files made now"
    );
    f.done();
    assert_eq!(f.sent(), now, "the bytes of those files");
    assert!(stands(&f.sheet(&now[0])).abs_diff(510) <= 1, "90 cm high");
    assert_eq!(f.calls(), calls, "zero calls");
}

// ---- C2 --------------------------------------------------------------------------------------

#[test]
fn ds9_c2a_a_ready_detail_view_stays_here_and_the_others_go_in_guide_order() {
    let f = front_side_top_and_detail();
    assert_eq!(f.counts(), (3, 0));
    let shas: Vec<String> = (0..3).map(|v| f.row(0, v).1).collect();
    f.confirm();
    f.done();
    assert_eq!(f.sent(), shas, "front, side, top");
    let listed = f.shop_list().unwrap();
    assert_eq!(listed.as_array().map(Vec::len), Some(3), "{listed}");
}

#[test]
fn ds9_c2b_a_detail_view_that_is_not_ready_is_not_counted() {
    let f = front_side_top_and_detail();
    f.db()
        .execute(
            "UPDATE illustrations SET state='needs_points' WHERE view_id=?1",
            [f.views[3]],
        )
        .unwrap();
    assert_eq!(f.counts(), (3, 0));
}

// ---- C3 --------------------------------------------------------------------------------------

/// The confirmation says one sent and one not ready, and the front alone reaches the shop.
fn only_the_front_is_sent(f: &Files) {
    assert_eq!(f.counts(), (1, 1));
    f.confirm();
    f.done();
    assert_eq!(f.sent(), [f.row(0, 0).1]);
}

#[test]
fn ds9_c3a_a_view_whose_depth_was_cleared_is_not_ready_and_not_sent() {
    let f = setup();
    f.with_depth();
    f.draw(0, 1);
    f.draw(0, 2);
    assert_eq!(f.counts(), (2, 0));
    f.a.attributes(Some("shopify"))
        .clear(f.sessions[0].1, D)
        .unwrap();
    only_the_front_is_sent(&f);
}

/// The side has a new line whose place only the model can tell: no call is made for a publish, and
/// a drawing that is not what the plan says is not sent (M-DI15).
#[test]
fn ds9_c3b_a_view_whose_line_waits_for_an_answer_is_not_ready_and_not_sent() {
    let f = setup();
    f.with_depth();
    f.draw(0, 1);
    f.draw(0, 2);
    let guide = f.guides().get(TYPE).unwrap();
    let depth = guide.dimensions.iter().find(|d| d.attribute_key == D);
    let spec: GuideLineSpec = serde_json::from_value(json!({
        "rule": "spots", "a": {"spot": "the top of the plinth"}, "b": "floor", "side": "left",
        "direction": "straight"
    }))
    .unwrap();
    f.guides()
        .line_set(f.views[1], depth.unwrap().id, spec)
        .unwrap();
    let calls = f.calls();
    only_the_front_is_sent(&f);
    assert_eq!(f.calls(), calls, "zero calls");
}

// ---- C4 --------------------------------------------------------------------------------------

/// Front and side published by a build before the sheet.
fn published_before_the_sheet() -> (Files, [String; 2]) {
    let f = setup();
    f.draw(0, 1);
    f.draw(0, 2);
    let shas = f.confirm_with_webp([0, 1]);
    f.done();
    assert_eq!(f.sent(), shas);
    (f, shas)
}

#[test]
fn ds9_c4a_a_changed_price_sends_the_old_drawings_as_they_are() {
    let (f, shas) = published_before_the_sheet();
    for view in &f.views {
        f.guides().view_drawn_at_set(*view, None).unwrap();
    }
    let rows = [f.row(0, 0), f.row(0, 1)];
    let listed = f.shop_list();
    let shop = f.a.fake_shop();
    let price = definition(PRICE, CoreType::Money, AttributeGroup::Details);
    shop.state.lock().unwrap().definitions.push(price);
    AttributesService::new(f.a.store(), f.a.clock.as_ref(), Some("shopify"))
        .refresh_schema(shop)
        .unwrap();
    f.a.attributes(Some("shopify"))
        .set_value(
            f.sessions[0].1,
            PRICE,
            json!({"amount": "120.00", "currency": "EUR"}),
            Provenance::Human,
        )
        .unwrap();
    f.confirm();
    assert_eq!(
        f.frozen(),
        shas.clone().map(|sha| (sha, DeliveredFormat::Webp))
    );
    f.done();
    assert_eq!([f.row(0, 0), f.row(0, 1)], rows, "nothing recomposed");
    assert_eq!(f.sent(), shas, "no new upload");
    assert_eq!(f.shop_list(), listed);
    assert_eq!(listed.unwrap().as_array().map(Vec::len), Some(2));
}

#[test]
fn ds9_c4b_a_changed_height_puts_the_whole_product_on_the_sheet_first() {
    let (f, old) = published_before_the_sheet();
    f.put(H, "90");
    f.confirm();
    let now = [f.row(0, 0).1, f.row(0, 1).1];
    assert_eq!(
        f.frozen(),
        now.clone().map(|sha| (sha, DeliveredFormat::Png))
    );
    f.done();
    assert_eq!(f.sent(), [old, now.clone()].concat());
    for sha in &now {
        assert!(stands(&f.sheet(sha)).abs_diff(510) <= 1, "90 cm high");
    }
}

// ---- C8 --------------------------------------------------------------------------------------

#[test]
fn ds9_c8_a_retry_sends_the_frozen_file_and_the_session_stays_changed() {
    let f = setup();
    f.draw(0, 1);
    let frozen = f.row(0, 0).1;
    f.confirm();
    f.a.fake_shop().fail_before_effect("staged_uploads_create");
    f.drain();
    let item = f.latest();
    assert_eq!(
        (item.step, item.failed_step),
        (PublishStep::Failed, Some(PublishStep::Upload))
    );
    f.put(H, "90");
    f.research_tick(1_100);
    let now = f.row(0, 0).1;
    assert_ne!(now, frozen, "composed again");
    f.a.app.publish.as_ref().unwrap().retry(item.id).unwrap();
    f.done();
    assert_eq!(f.sent(), [frozen], "byte for byte");
    assert_eq!(f.row(0, 0).1, now);
    let (seq, published): (i64, i64) = f
        .db()
        .query_row(
            "SELECT change_seq,published_seq FROM sessions WHERE id=?1",
            [f.session()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert!(seq > published, "changed after publishing");
}
