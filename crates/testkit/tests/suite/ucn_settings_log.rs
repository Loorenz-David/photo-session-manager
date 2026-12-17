//! UCn C4: settings saves leave one value-free outcome in the process log.
use psm_testkit::{isolation::in_own_process, test_app::TestApp};
use serde_json::json;
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

#[derive(Clone)]
struct Writer(Arc<Mutex<Vec<u8>>>);
impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn log() -> Arc<Mutex<Vec<u8>>> {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .unwrap();
    bytes
}
fn saved_lines(log: &Arc<Mutex<Vec<u8>>>) -> Vec<String> {
    String::from_utf8(log.lock().unwrap().clone())
        .unwrap()
        .lines()
        .filter(|s| s.contains("settings.saved"))
        .map(str::to_owned)
        .collect()
}
#[test]
fn ucn_c4a_valid_research_logs_one_save() {
    in_own_process(
        module_path!(),
        "ucn_c4a_valid_research_logs_one_save",
        || {
            let log = log();
            let mut app = TestApp::with_research().unwrap();
            let before = saved_lines(&log).len();
            let mut research = psm_testkit::research_test_settings();
            research["trusted_keys"] = json!(["country"]);
            app.settings_set(&json!({"research": research})).unwrap();
            let lines = saved_lines(&log);
            assert_eq!(&lines[before..].len(), &1);
            assert!(lines[before].contains("settings.saved blocks=research outcome=saved"));
        },
    );
}
#[test]
fn ucn_c4b_invalid_research_logs_one_refusal() {
    in_own_process(
        module_path!(),
        "ucn_c4b_invalid_research_logs_one_refusal",
        || {
            let log = log();
            let mut app = TestApp::with_research().unwrap();
            let before_value = app.app.settings_get().unwrap()["research"]["record_days"].clone();
            let before = saved_lines(&log).len();
            let mut research = psm_testkit::research_test_settings();
            research["record_days"] = json!(1);
            let error = app
                .settings_set(&json!({"research": research}))
                .unwrap_err();
            let lines = saved_lines(&log);
            assert_eq!(lines.len() - before, 1);
            assert!(lines[before].contains(&format!(
                "settings.saved blocks=research outcome=refused code={}",
                error.code_and_data().0
            )));
            assert_eq!(
                app.app.settings_get().unwrap()["research"]["record_days"],
                before_value
            );
        },
    );
}
#[test]
fn ucn_c4c_multiple_blocks_log_names_only() {
    in_own_process(
        module_path!(),
        "ucn_c4c_multiple_blocks_log_names_only",
        || {
            let log = log();
            let mut app = TestApp::new().unwrap();
            let before = saved_lines(&log).len();
            let _ = app.settings_set(
                &json!({"document_id": "capture", "integration": {"client_secret": "s3cr3t-ucn"}}),
            );
            let lines = saved_lines(&log);
            assert_eq!(lines.len() - before, 1);
            assert!(lines[before].contains("blocks=document_id,integration"));
            assert!(
                !String::from_utf8(log.lock().unwrap().clone())
                    .unwrap()
                    .contains("s3cr3t-ucn")
            );
        },
    );
}
