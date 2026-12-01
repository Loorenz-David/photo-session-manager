//! CR17·U1 C4 — research reads the item's shop values again at a run's start
//! (`master_plan_corrections.md` §5 SH4; book 08A §7 (b) amendment 2026-12-01). The shop field is
//! the harness's Condition choice `custom.scratches` (the Chair layout's field the fake model's
//! condition stage proposes; it stands in for the suite's `EXT`): stored from the shop as "None",
//! the shop then holds "Moderate", the model proposes "Minor". Boundaries: the run's form
//! snapshot, the stored row and the `research.shop_read` line.
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

use psm_core::domain::attribute::{AiStatus, Provenance};
use psm_research::service::FormSnapshot;
use serde_json::{Value as Json, json};

use crate::harness::{Harness, INTEGRATION, SCRATCHES};

/// The item linked to a shop product whose `SCRATCHES` is "None", read once (stored as the
/// shop's value); the shop's value then becomes "Moderate". Returns the product id.
fn linked_and_changed(h: &Harness) -> String {
    let shop = h.app.fake_shop();
    let id = shop.add_product("R4-1", "Oak chair", None);
    shop.state
        .lock()
        .unwrap()
        .values
        .insert(id.clone(), vec![(SCRATCHES.to_owned(), json!("None"))]);
    h.app.items().link(h.item_id, "shopify", &id, None).unwrap();
    h.app
        .attributes(Some(INTEGRATION))
        .read_integration_values(Some(shop), h.item_id)
        .unwrap();
    let stored = h.row(SCRATCHES).unwrap();
    assert_eq!(
        (stored.json(), stored.provenance),
        (Some(json!("None")), Provenance::Integration)
    );
    shop.state
        .lock()
        .unwrap()
        .values
        .insert(id.clone(), vec![(SCRATCHES.to_owned(), json!("Moderate"))]);
    id
}

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    (value, text)
}

/// Queues a run for the session and starts it through the service's own start; the run id
/// and the log lines the start wrote.
fn queue_and_start(h: &Harness) -> (i64, String) {
    crate::stages::full_script(h);
    h.service.run_again(h.session_id).unwrap();
    let (started, text) = logged(|| h.service.tick().unwrap());
    (started.expect("the queued run did not start"), text)
}

/// The value the run's form snapshot holds for `key`.
fn snapshot_value(h: &Harness, run: i64, key: &str) -> Option<Json> {
    let form = FormSnapshot::from_text(h.run_row(run).form_snapshot.as_deref()).unwrap();
    form.fields
        .into_iter()
        .find(|f| f.definition.key == key)
        .and_then(|f| f.value)
        .map(|v| serde_json::from_str(&v).unwrap())
}

fn shop_read_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.contains("research.shop_read"))
        .collect()
}

#[test]
fn cr17_c4a_a_run_starts_from_the_shops_values() {
    let h = Harness::chair();
    linked_and_changed(&h);
    let (run, text) = queue_and_start(&h);
    assert_eq!(snapshot_value(&h, run, SCRATCHES), Some(json!("Moderate")));
    let lines = shop_read_lines(&text);
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0].contains(&format!("research.shop_read run={run} outcome=read")),
        "{text}"
    );
}

#[test]
fn cr17_c4b_a_failed_read_starts_on_the_local_values() {
    let h = Harness::chair();
    linked_and_changed(&h);
    h.app.fake_shop().fail_before_effect("product_values");
    let (run, text) = queue_and_start(&h);
    assert!(h.run_row(run).started_at.is_some());
    assert_eq!(snapshot_value(&h, run, SCRATCHES), Some(json!("None")));
    let lines = shop_read_lines(&text);
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0].contains(&format!("research.shop_read run={run} outcome=failed")),
        "{text}"
    );
}

#[test]
fn cr17_c4c_the_proposals_before_is_the_shops_value() {
    let h = Harness::chair();
    linked_and_changed(&h);
    let (run, _) = queue_and_start(&h);
    h.execute(run);
    let row = h.row(SCRATCHES).unwrap();
    assert_eq!(
        (row.json(), row.provenance, row.ai_status),
        (
            Some(json!("Minor")),
            Provenance::Ai,
            Some(AiStatus::Suggested)
        )
    );
    let prior = row.ai_prior.unwrap();
    assert_eq!(
        (
            serde_json::from_str::<Json>(&prior.value).unwrap(),
            prior.provenance
        ),
        (json!("Moderate"), Provenance::Integration)
    );
}
