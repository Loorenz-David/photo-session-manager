//! UCn C5: setup and missing-item runs have stable folders in a research export.
use crate::harness::Harness;
use chrono::TimeZone;
use psm_research::{
    api::ExportSelection,
    domain::{RunState, RunTrigger},
    store::{self, NewRun},
};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

fn at() -> i64 {
    chrono::Local
        .with_ymd_and_hms(2026, 12, 17, 12, 0, 0)
        .single()
        .unwrap()
        .timestamp_millis()
}
fn dest(h: &Harness, name: &str) -> PathBuf {
    let path = h.app.dir.path().join(name);
    fs::create_dir_all(&path).unwrap();
    path
}
fn bytes(zip: &Path, name: &str) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(fs::File::open(zip).unwrap()).unwrap();
    let full = archive
        .file_names()
        .find(|entry| entry.ends_with(name))
        .unwrap()
        .to_owned();
    let mut out = Vec::new();
    archive
        .by_name(&full)
        .unwrap()
        .read_to_end(&mut out)
        .unwrap();
    out
}
fn names(zip: &Path) -> Vec<String> {
    zip::ZipArchive::new(fs::File::open(zip).unwrap())
        .unwrap()
        .file_names()
        .map(str::to_owned)
        .collect()
}
fn run_files(zip: &Path) -> Vec<String> {
    let mut runs: Vec<_> = names(zip)
        .into_iter()
        .filter(|name| name.ends_with("/run.json"))
        .map(|name| name.split_once('/').unwrap().1.to_owned())
        .collect();
    runs.sort();
    runs
}
fn fixture() -> (Harness, i64, i64, String) {
    let h = Harness::chair();
    let time = at();
    let r = h.insert_run_for(h.item_id, h.session_id, RunState::Finished, None, None);
    h.query(|c| {
        c.execute(
            "UPDATE research_runs SET started_at=?1 WHERE id=?2",
            rusqlite::params![time, r],
        )
        .unwrap()
    });
    let s = h
        .store()
        .research_transaction(|tx| {
            store::insert_run(
                tx.conn(),
                &NewRun {
                    item_id: 0,
                    session_id: 0,
                    trigger: RunTrigger::Setup,
                    state: RunState::Finished,
                    queued_at: time,
                    started_at: Some(time),
                    settings_snapshot: None,
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )
        })
        .unwrap();
    let key = h.query(|c| store::folder_key(c, h.item_id).unwrap().unwrap());
    (h, r, s, key)
}
#[test]
fn ucn_c5a_range_has_item_and_setup_folders() {
    let (h, r, s, key) = fixture();
    let zip = h
        .service
        .export(
            ExportSelection::Range {
                from: 20261217,
                to: 20261217,
            },
            &dest(&h, "range"),
        )
        .unwrap();
    let mut expected = vec![
        format!("{}-{key}/run-{r}/run.json", h.item_id),
        format!("setup/run-{s}/run.json"),
    ];
    expected.sort();
    assert_eq!(run_files(&zip), expected);
}
#[test]
fn ucn_c5b_setup_identity_and_item_bytes_stay() {
    let (h, r, s, key) = fixture();
    let zip = h
        .service
        .export(
            ExportSelection::Range {
                from: 20261217,
                to: 20261217,
            },
            &dest(&h, "range"),
        )
        .unwrap();
    let setup: Value =
        serde_json::from_slice(&bytes(&zip, &format!("setup/run-{s}/run.json"))).unwrap();
    assert_eq!(setup["run"]["item_id"], 0);
    assert_eq!(setup["run"]["trigger"], "setup");
    let item_path = format!("{}-{key}/run-{r}/run.json", h.item_id);
    let item = h
        .service
        .export(ExportSelection::Items(vec![h.item_id]), &dest(&h, "item"))
        .unwrap();
    assert_eq!(bytes(&zip, &item_path), bytes(&item, &item_path));
}
#[test]
fn ucn_c5c_deleted_item_uses_numeric_folder() {
    let (h, r, _, _) = fixture();
    let c = rusqlite::Connection::open(h.app.app.paths.db()).unwrap();
    c.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
    c.execute("DELETE FROM items WHERE id=?1", [h.item_id])
        .unwrap();
    let zip = h
        .service
        .export(
            ExportSelection::Range {
                from: 20261217,
                to: 20261217,
            },
            &dest(&h, "deleted"),
        )
        .unwrap();
    assert!(
        names(&zip)
            .iter()
            .any(|e| e.ends_with(&format!("{}/run-{r}/run.json", h.item_id)))
    );
}
#[test]
fn ucn_c5d_item_selection_excludes_setup() {
    let (h, r, s, key) = fixture();
    let zip = h
        .service
        .export(ExportSelection::Items(vec![h.item_id]), &dest(&h, "item"))
        .unwrap();
    assert_eq!(
        run_files(&zip),
        vec![format!("{}-{key}/run-{r}/run.json", h.item_id)]
    );
    assert!(
        !names(&zip)
            .iter()
            .any(|e| e.contains(&format!("setup/run-{s}")))
    );
}
