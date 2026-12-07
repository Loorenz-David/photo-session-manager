//! CR3·U3 (rows CR3·C10(a)–(d); corrections master plan §5 EK2): the evidence kind of a research
//! value through the wired app — what `form_get` shows after a run, Keep previous restoring it, a
//! person's edit clearing it, and the store's `ai_evidence` column on rows written before it.

use std::fs;

use psm_core::{
    domain::{
        attribute::{AiConfidence, AiEvidence, AiPrior, AiStatus, EvidenceKind, Provenance, Value},
        photo::{Classification as C, NewPhoto, Photo, PhotoSource},
    },
    mechanisms::hash::sha256_file,
    ports::{clock::Clock, store::Store},
};
use psm_infra::sqlite::store::SqliteStore;
use psm_research::{domain::RunState, domain::Stage, stages::OBSERVE_UNIT, store as rstore};
use psm_testkit::{RESEARCH_INTEGRATION, TestApp, fixtures::synthetic_jpeg::SyntheticJpeg};
use serde_json::json;

const NOW_MS: i64 = 1_764_300_000_000;
const DESIGNER: &str = "custom.designer";

/// A RAW on disk known to the fake Capture One document, classified, with its adjusted preview.
fn photo(a: &TestApp, session_id: i64, name: &str, class: C) -> Photo {
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{name}.ARW"));
    fs::write(&raw, format!("raw bytes of {name}")).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.review().classify(photo.id, class).unwrap();
    a.store().adjusted_event(&photo.raw_path, false).unwrap();
    let generation = a.store().adjusted_gen(&photo.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
    fs::write(&path, SyntheticJpeg::rgb(1600, 1200, [120, 90, 40])).unwrap();
    a.store()
        .complete_preview(
            &photo.raw_path,
            generation,
            path.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
    a.store().photo(photo.id).unwrap()
}

fn evidence(kind: EvidenceKind, ids: &[i64]) -> Option<AiEvidence> {
    Some(AiEvidence::new(kind, ids.to_vec()))
}

/// The designer field's value as `form_get` shows it.
fn form_value(a: &TestApp, item: i64) -> Option<Value> {
    a.attributes(Some(RESEARCH_INTEGRATION))
        .form_get(item)
        .unwrap()
        .groups
        .into_iter()
        .flat_map(|g| g.fields)
        .find(|f| f.definition.key == DESIGNER)
        .and_then(|f| f.value)
}

fn new_item(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, session) = a
        .items()
        .create_local(sku, "Extension table", "Chair", None)
        .unwrap();
    (item.id, session.session.id)
}

fn ai_row(item: i64, value: &str, status: AiStatus, evidence: Option<AiEvidence>) -> Value {
    Value {
        item_id: item,
        key: DESIGNER.into(),
        value: json!(value).to_string(),
        valid: true,
        provenance: Provenance::Ai,
        ai_confidence: Some(AiConfidence::Medium),
        ai_status: Some(status),
        ai_reason: Some(format!("Why {value}")),
        ai_sources: Some(Vec::new()),
        ai_prior: None,
        ai_evidence: evidence,
        updated_at: NOW_MS,
    }
}

fn put(a: &TestApp, row: &Value) {
    a.store()
        .transaction(&mut |tx| tx.put_attribute_value(row))
        .unwrap();
}

#[test]
fn cr3_c10a_form_get_shows_the_evidence_of_a_run() {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    let (item, s) = new_item(&a, "CR3-EV-A");
    let main = photo(&a, s, "cr3-main", C::Main);
    a.research_fakes().model.reply(
        Stage::Observe,
        OBSERVE_UNIT,
        json!({"reads": {DESIGNER: {"value": "Kai Kristiansen", "sure": true, "photos": ["1"]}},
               "marking_photos": [], "note": []}),
    );
    assert!(a.app.research.as_ref().unwrap().arranged(s).unwrap());
    a.tick(1_100).unwrap();
    let runs = a
        .app
        .store
        .research_transaction(|tx| rstore::runs(tx.conn(), Some(s)))
        .unwrap();
    assert_eq!(runs.last().unwrap().state, RunState::Finished);
    let value = form_value(&a, item).expect("the designer suggestion");
    assert_eq!(value.value, json!("Kai Kristiansen").to_string());
    assert_eq!(
        value.ai_evidence,
        evidence(EvidenceKind::Photos, &[main.id])
    );
}

#[test]
fn cr3_c10b_keep_previous_restores_the_priors_evidence() {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    let (item, s) = new_item(&a, "CR3-EV-B");
    let p10 = photo(&a, s, "cr3-p10", C::Main);
    let reviewed = ai_row(
        item,
        "Kai Kristiansen",
        AiStatus::Accepted,
        evidence(EvidenceKind::Photos, &[p10.id]),
    );
    let mut suggestion = ai_row(
        item,
        "Arne Vodder",
        AiStatus::Suggested,
        evidence(EvidenceKind::Listings, &[]),
    );
    suggestion.ai_prior = Some(AiPrior::of(&reviewed));
    put(&a, &suggestion);
    let restored = a
        .attributes(Some(RESEARCH_INTEGRATION))
        .keep_previous(item, DESIGNER)
        .unwrap();
    assert_eq!(restored.value, json!("Kai Kristiansen").to_string());
    assert_eq!(
        restored.ai_evidence,
        evidence(EvidenceKind::Photos, &[p10.id])
    );
    assert_eq!(
        form_value(&a, item).unwrap().ai_evidence,
        evidence(EvidenceKind::Photos, &[p10.id])
    );
}

#[test]
fn cr3_c10c_a_persons_edit_clears_the_evidence() {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    let (item, s) = new_item(&a, "CR3-EV-C");
    let main = photo(&a, s, "cr3-edit", C::Main);
    put(
        &a,
        &ai_row(
            item,
            "Kai Kristiansen",
            AiStatus::Suggested,
            evidence(EvidenceKind::Photos, &[main.id]),
        ),
    );
    let edited = a
        .attributes(Some(RESEARCH_INTEGRATION))
        .set_value(item, DESIGNER, json!("Hans Wegner"), Provenance::Human)
        .unwrap();
    assert_eq!(edited.ai_evidence, None);
    assert_eq!(form_value(&a, item).unwrap().ai_evidence, None);
}

#[test]
fn cr3_c10d_rows_written_before_read_no_evidence_and_the_column_is_added_once() {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    let (item, _) = new_item(&a, "CR3-EV-D");
    // A row as a build before this track wrote it: no `ai_evidence` value.
    a.app
        .store
        .research_transaction(|tx| {
            tx.conn()
                .execute(
                    "INSERT INTO attribute_values(item_id,key,value,valid,provenance,ai_confidence,\
                     ai_status,ai_reason,ai_sources,updated_at) \
                     VALUES (?1,?2,?3,1,'ai','medium','suggested','Old reason','[]',?4)",
                    rusqlite::params![item, DESIGNER, json!("Old").to_string(), NOW_MS],
                )
                .map(|_| ())
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))
        })
        .unwrap();
    // The store opened twice more (each open runs the ensure steps).
    for _ in 0..2 {
        let store = SqliteStore::open(&a.app.paths).unwrap();
        let mut rows = Vec::new();
        store
            .transaction(&mut |tx| {
                rows = tx.attribute_values(item)?;
                Ok(())
            })
            .unwrap();
        let row = rows.into_iter().find(|v| v.key == DESIGNER).unwrap();
        assert_eq!(row.ai_reason.as_deref(), Some("Old reason"));
        assert_eq!(row.ai_evidence, None);
        let columns: i64 = store
            .research_transaction(|tx| {
                tx.conn()
                    .query_row(
                        "SELECT COUNT(*) FROM pragma_table_info('attribute_values') \
                         WHERE name='ai_evidence'",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(|e| psm_core::Error::InvalidData(e.to_string()))
            })
            .unwrap();
        assert_eq!(columns, 1);
    }
}
