//! UCn C6: the dev tool reads setup runs in a research export zip.
use psm_research_tool::export_reader::{self, Contents};
use std::{fs, io::Write};

#[test]
fn ucn_c6_reader_finds_setup_run() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("research-export.zip");
    let file = fs::File::create(&path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    for (name, id, item, trigger) in [
        ("42-Chair/run-7/run.json", 7, 42, "auto"),
        ("setup/run-8/run.json", 8, 0, "setup"),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            format!(r#"{{"run":{{"id":{id},"item_id":{item},"trigger":"{trigger}"}}}}"#).as_bytes(),
        )
        .unwrap();
    }
    zip.finish().unwrap();
    let opened = export_reader::open(&path).unwrap();
    let Contents::Export(runs) = &opened.contents else {
        panic!("expected research export")
    };
    assert_eq!(runs.len(), 2);
    let setup = runs.iter().find(|r| r.item_dir == "setup").unwrap();
    assert_eq!(setup.id(), 8);
}
