//! CR3·U3 (corrections master plan §5 EK1–EK3; changelog A35 (6)): each research value records the
//! kind of evidence it rests on, and the Decide call is told it. Runs on the research harness's
//! Chair item (designer: attribution; woods: visible; width: measured; scratches: condition) with
//! scripted fakes. Values and confidences are MC-A4's, unchanged.

use psm_core::domain::{
    attribute::{AiConfidence, AiEvidence, EvidenceKind},
    photo::Classification,
};
use psm_research::{
    browse::{AskMode, AskRequest},
    domain::Stage,
    ports::SearchCandidate,
    rules::sites::page_identity,
    stages::{ExecuteOutcome, OBSERVE_UNIT},
};
use psm_testkit::fixtures::synthetic_jpeg::SyntheticJpeg;
use serde_json::{Value as Json, json};

use crate::harness::{DESIGNER, Harness, SCRATCHES, WIDTH, WOOD, WOODS};

const P_E1: &str = "https://www.e1.example/p/1";
const P_E2: &str = "https://e2.example/item/2";
const P_OTHER: &str = "https://other.example/x";

/// The EK3 sentence the Decide instructions add (corrections master plan §5 EK3).
const EK3: &str = "`evidence` says where the value comes from. A value whose evidence is `photos` \
    or `label_photo` was read from those photos: say so, and treat `sources` only as agreeing \
    listings; never say such a value was found on the web or in the listings.";

fn u(url: &str) -> String {
    page_identity(url).unwrap()
}

/// The photos of C9(a): Main 11 (position 1), Main 10 (position 2), unreviewed 21. Observe sends
/// them in that order; their PN1 labels are "1", "2", "3" (CR4: the reads name them by label).
struct Photos {
    p11: i64,
    p10: i64,
    p21: i64,
}

fn photos(h: &Harness) -> Photos {
    let s = h.session_id;
    Photos {
        p11: h.add_photo_with_preview(s, Classification::Main),
        p10: h.add_photo_with_preview(s, Classification::Main),
        p21: h.add_photo_with_preview(s, Classification::Unreviewed),
    }
}

/// Search results ranked 1, 2, … each a readable page with one image.
fn pages(h: &Harness, urls: &[&str]) {
    h.search.set_results(
        urls.iter()
            .enumerate()
            .map(|(i, url)| SearchCandidate {
                url: (*url).to_owned(),
                rank: u32::try_from(i + 1).unwrap(),
                title: String::new(),
            })
            .collect(),
    );
    for (n, url) in urls.iter().enumerate() {
        let n = u8::try_from(n + 1).unwrap() * 40;
        h.reader.set_page(
            url,
            psm_research::fakes::PageScript::page(
                &format!("Page {n}"),
                vec![SyntheticJpeg::rgb(32, 24, [n, 255 - n, n / 2])],
            ),
        );
    }
}

/// The page states `keys` (key → stated value) and its comparison says `verdict`.
fn listing(h: &Harness, url: &str, keys: Json, verdict: &str) {
    h.model.reply(Stage::Read, &u(url), json!({ "keys": keys }));
    h.model
        .reply(Stage::Compare, &u(url), json!({ "verdict": verdict }));
}

fn woods(value: &str) -> Json {
    json!({"stated": value, "value": [value]})
}

fn observe(h: &Harness, reads: Json, marking: Json) {
    h.model.reply(
        Stage::Observe,
        OBSERVE_UNIT,
        json!({"reads": reads, "marking_photos": marking, "note": []}),
    );
}

fn run(h: &Harness) -> i64 {
    h.model
        .reply(Stage::Decide, "decide", json!({"reasons": {}}));
    let run = h.start_run(&h.stage_config());
    assert_eq!(h.execute(run), ExecuteOutcome::Finished);
    run
}

/// (value, confidence, evidence) of the stored row of `key`, if any.
fn stored(h: &Harness, key: &str) -> Option<(Json, AiConfidence, Option<AiEvidence>)> {
    h.row(key).map(|row| {
        (
            serde_json::from_str(&row.value).unwrap(),
            row.ai_confidence.unwrap(),
            row.ai_evidence,
        )
    })
}

fn evidence(kind: EvidenceKind, ids: &[i64]) -> Option<AiEvidence> {
    Some(AiEvidence::new(kind, ids.to_vec()))
}

/// C9(a)'s run: the visible read names photos 2 and 3; two trusted pages state Teak and match;
/// two trusted pages also state a width (the listings-only field of C11).
fn c9a(read_photos: Json) -> (Harness, Photos, i64) {
    let h = Harness::chair();
    let p = photos(&h);
    pages(&h, &[P_E1, P_E2]);
    let width = json!({"stated": "120 cm", "value": {"value": 120, "unit": "cm"}});
    for url in [P_E1, P_E2] {
        listing(
            &h,
            url,
            json!({WOODS: woods("Teak"), WIDTH: width.clone()}),
            "match",
        );
    }
    observe(
        &h,
        json!({WOODS: {"value": ["Teak"], "sure": true, "photos": read_photos}}),
        json!([]),
    );
    let run = run(&h);
    (h, p, run)
}

#[test]
fn cr3_c9a_a_visible_value_read_from_photos_names_them() {
    let (h, p, _) = c9a(json!(["2", "3"]));
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Teak"]),
            AiConfidence::High,
            evidence(EvidenceKind::Photos, &[p.p10, p.p21])
        ))
    );
    assert_eq!(
        h.row(WOODS).unwrap().ai_sources,
        Some(vec![u(P_E1), u(P_E2)])
    );
    let _ = p.p11;
}

/// One visible row of MC-A4's table on a fresh harness: the observe read (or none, its photo label
/// "1" = photo 11) and the pages (url, stated woods, verdict).
fn visible_row(read: Option<Json>, listings: &[(&str, &str, &str)]) -> (Harness, Photos) {
    let h = Harness::chair();
    let p = photos(&h);
    let urls: Vec<&str> = listings.iter().map(|(url, _, _)| *url).collect();
    pages(&h, &urls);
    for (url, value, verdict) in listings {
        listing(&h, url, json!({WOODS: woods(value)}), verdict);
    }
    let reads = match read {
        Some(read) => json!({ WOODS: read }),
        None => json!({}),
    };
    observe(&h, reads, json!([]));
    run(&h);
    (h, p)
}

#[test]
fn cr3_c9b_the_other_visible_rows_keep_their_values_and_levels() {
    let sure = json!({"value": ["Teak"], "sure": true, "photos": ["1"]});
    let unsure = json!({"value": ["Teak"], "sure": false, "photos": ["1"]});
    let strong_oak = [(P_E1, "Oak", "match"), (P_E2, "Oak", "match")];
    let weak_teak = [(P_OTHER, "Teak", "similar")];
    // Row 2: sure, strong listings disagreeing → the read at low.
    let (h, p) = visible_row(Some(sure.clone()), &strong_oak);
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Teak"]),
            AiConfidence::Low,
            evidence(EvidenceKind::Photos, &[p.p11])
        ))
    );
    // Row 3: sure, listings low or none → medium.
    let (h, p) = visible_row(Some(sure), &weak_teak);
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Teak"]),
            AiConfidence::Medium,
            evidence(EvidenceKind::Photos, &[p.p11])
        ))
    );
    // Row 4: unsure → low.
    let (h, p) = visible_row(Some(unsure), &[]);
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Teak"]),
            AiConfidence::Low,
            evidence(EvidenceKind::Photos, &[p.p11])
        ))
    );
    // Row 5: no read, `w` from listings → w's value at low.
    let (h, _) = visible_row(None, &strong_oak);
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Oak"]),
            AiConfidence::Low,
            evidence(EvidenceKind::Listings, &[])
        ))
    );
    // Row 6: no read, no listings → nothing written, no evidence.
    let (h, _) = visible_row(None, &[]);
    assert_eq!(stored(&h, WOODS), None);
}

#[test]
fn cr3_c9c_an_attribution_value_from_a_label_names_its_photo() {
    let h = Harness::chair();
    let p = photos(&h);
    observe(&h, json!({}), json!(["3"]));
    h.model.reply(
        Stage::Labels,
        &format!("photo:{}", p.p21),
        json!({"labels": {DESIGNER: {"stated": "Designer A", "value": "Designer A"}}, "text": "Designer A"}),
    );
    run(&h);
    assert_eq!(
        stored(&h, DESIGNER),
        Some((
            json!("Designer A"),
            AiConfidence::High,
            evidence(EvidenceKind::LabelPhoto, &[p.p21])
        ))
    );
}

#[test]
fn cr3_c9d_a_condition_value_names_its_photo() {
    let h = Harness::chair();
    let s = h.session_id;
    let p31 = h.add_photo_with_preview(s, Classification::Condition);
    let _p30 = h.add_photo_with_preview(s, Classification::Condition);
    h.model.reply(
        Stage::Condition,
        "condition",
        json!({"reads": {SCRATCHES: {"value": "Minor", "sure": true, "photos": ["C1"]}}, "note": []}),
    );
    run(&h);
    assert_eq!(
        stored(&h, SCRATCHES),
        Some((
            json!("Minor"),
            AiConfidence::Medium,
            evidence(EvidenceKind::Photos, &[p31])
        ))
    );
}

#[test]
fn cr3_c9e_a_label_not_among_the_photos_sent_is_ignored() {
    let (h, _, _) = c9a(json!(["7"]));
    assert_eq!(
        stored(&h, WOODS),
        Some((
            json!(["Teak"]),
            AiConfidence::High,
            evidence(EvidenceKind::Photos, &[])
        ))
    );
}

#[test]
fn cr3_c9f_ask_ai_suggestions_come_from_the_selected_page() {
    let h = Harness::new();
    h.model.reply(
        Stage::Read,
        "browse",
        json!({"keys": {WOOD: {"stated": "solid teak", "value": "Teak"}}}),
    );
    let answer = h
        .service
        .browse_ask(&AskRequest {
            session_id: h.session_id,
            page_url: "https://e1.example/sideboards/kai-k-teak".to_owned(),
            page_title: "Kai K teak sideboard".to_owned(),
            text: "Sideboard in solid teak".to_owned(),
            instruction: "what wood".to_owned(),
            mode: AskMode::Suggest,
        })
        .unwrap();
    assert_eq!(answer.suggested.len(), 1);
    assert_eq!(
        h.row(WOOD).unwrap().ai_evidence,
        evidence(EvidenceKind::SelectedPage, &[])
    );
}

/// The recorded Decide request of the run.
fn decide_request(h: &Harness, run: i64) -> Json {
    let call = h
        .calls(run)
        .into_iter()
        .find(|c| c.stage == "decide")
        .expect("a decide call");
    serde_json::from_str(&call.request).unwrap()
}

fn entry<'a>(request: &'a Json, key: &str) -> &'a Json {
    request["input"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["key"] == key)
        .unwrap_or_else(|| panic!("no {key} entry"))
}

#[test]
fn cr3_c11a_the_decide_input_says_where_each_value_comes_from() {
    let (h, _, run) = c9a(json!(["2", "3"]));
    let request = decide_request(&h, run);
    assert_eq!(
        entry(&request, WOODS)["evidence"],
        json!({"kind": "photos", "photos": ["2", "3"]})
    );
    assert_eq!(
        entry(&request, WIDTH)["evidence"],
        json!({"kind": "listings", "photos": []})
    );
}

#[test]
fn cr3_c11b_the_decide_instructions_carry_the_evidence_rule() {
    let (h, _, run) = c9a(json!(["2", "3"]));
    let request = decide_request(&h, run);
    assert!(
        request["instructions"].as_str().unwrap().contains(EK3),
        "{}",
        request["instructions"]
    );
}
