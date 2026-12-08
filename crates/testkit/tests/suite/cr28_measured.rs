use std::{
    io::Write,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use psm_core::domain::session::ListFilter;
use psm_infra::sqlite::timing;
use psm_integrations::{instant, views};
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};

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
fn global_log() -> Arc<Mutex<Vec<u8>>> {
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
fn text(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8(bytes.lock().unwrap().clone()).unwrap()
}
fn lines<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    text.lines().filter(|line| line.contains(needle)).collect()
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, "Chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id
}

fn contended() -> (String, String) {
    let log = global_log();
    let a = TestApp::new().unwrap();
    let store = a.app.store.as_ref();
    thread::scope(|scope| {
        let (ready, wait) = mpsc::channel();
        let holder = thread::Builder::new()
            .name("cr28-holder".into())
            .spawn_scoped(scope, move || {
                timing::scope("cr28-holder", || {
                    store.research_transaction(|_| {
                        ready.send(()).unwrap();
                        thread::sleep(Duration::from_millis(300));
                        Ok(())
                    })
                })
                .unwrap();
            })
            .unwrap();
        wait.recv().unwrap();
        let waiter = thread::Builder::new()
            .name("cr28-waiter".into())
            .spawn_scoped(scope, || {
                a.store().active_session_id().unwrap();
            })
            .unwrap();
        holder.join().unwrap();
        waiter.join().unwrap();
    });
    let output = text(&log);
    let holder = lines(&output, "store.slow")
        .into_iter()
        .find(|line| line.contains("thread=cr28-holder"))
        .unwrap()
        .to_owned();
    let waiter = lines(&output, "store.slow")
        .into_iter()
        .find(|line| line.contains("thread=cr28-waiter"))
        .unwrap()
        .to_owned();
    (holder, waiter)
}
fn number(line: &str, name: &str) -> u64 {
    line.split_whitespace()
        .find_map(|part| part.strip_prefix(name).and_then(|v| v.parse().ok()))
        .unwrap()
}

#[test]
fn cr28_c1a_waiter_line() {
    in_own_process(module_path!(), "cr28_c1a_waiter_line", || {
        let (_, waiter) = contended();
        assert!(
            waiter.contains("at=") && waiter.contains("thread=cr28-waiter"),
            "{waiter}"
        );
        assert!(number(&waiter, "wait_ms=") >= 200, "{waiter}");
        assert!(number(&waiter, "work_ms=") < 50, "{waiter}");
    });
}
#[test]
fn cr28_c1b_holder_line() {
    in_own_process(module_path!(), "cr28_c1b_holder_line", || {
        let (holder, _) = contended();
        assert!(
            holder.contains("scope=cr28-holder") && number(&holder, "work_ms=") >= 280,
            "{holder}"
        );
    });
}
#[test]
fn cr28_c1c_quiet_when_quick() {
    in_own_process(module_path!(), "cr28_c1c_quiet_when_quick", || {
        let log = global_log();
        let a = TestApp::new().unwrap();
        log.lock().unwrap().clear();
        a.store().active_session_id().unwrap();
        assert!(lines(&text(&log), "store.slow").is_empty());
    });
}
#[test]
fn cr28_c1d_tally_three_acquisitions() {
    let a = TestApp::new().unwrap();
    let (_, tally) = timing::measured(|| {
        for _ in 0..3 {
            a.store().active_session_id().unwrap();
        }
    });
    assert_eq!(tally.locks, 3);
}

fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    (value, text(&bytes))
}
fn assert_read(log: &str, kind: &str, id: &str) {
    let found = lines(log, &format!("view.read kind={kind} id={id} from=store"));
    assert_eq!(found.len(), 1, "{log}");
    let line = found[0];
    for field in ["ms=", "wait_ms=", "work_ms=", "locks="] {
        assert!(line.contains(field), "{line}");
    }
    assert!(number(line, "locks=") >= 1, "{line}");
}
#[test]
fn cr28_c2a_session_read_line() {
    let a = TestApp::new().unwrap();
    let s = session(&a, "CR28-M1");
    let ((view, _), log) = logged(|| instant::session_view(&a.app.handles(), s).unwrap());
    assert_eq!(view.session.session.id, s);
    assert_read(&log, "session", &s.to_string());
}
#[test]
fn cr28_c2b_template_read_line() {
    let a = TestApp::new().unwrap();
    let s = session(&a, "CR28-M2");
    let (_, log) = logged(|| instant::template_view(&a.app.handles(), s).unwrap());
    assert_read(&log, "template", &s.to_string());
}
#[test]
fn cr28_c2c_drawings_read_line() {
    let a = TestApp::with_research().unwrap();
    let s = session(&a, "CR28-M3");
    let (answer, log) = logged(|| views::drawings(&a.app.handles(), s).unwrap());
    assert_eq!(
        answer.cards.len(),
        a.app
            .handles()
            .illustrator
            .unwrap()
            .list(s)
            .unwrap()
            .cards
            .len()
    );
    assert_read(&log, "drawings", &s.to_string());
}
#[test]
fn cr28_c2d_page_and_form_lines() {
    let a = TestApp::new().unwrap();
    let s = session(&a, "CR28-M4");
    session(&a, "CR28-M5");
    let h = a.app.handles();
    let item = a.store().session(s).unwrap().session.item_id.unwrap();
    let ((page, form), log) = logged(|| {
        (
            views::sessions_page(&h, ListFilter::Open, None, None, None, 1).unwrap(),
            views::form(&h, item).unwrap(),
        )
    });
    assert_eq!(page.groups.iter().map(|g| g.rows.len()).sum::<usize>(), 2);
    assert_eq!(form.item_id, item);
    assert_read(&log, "sessions_page", "-");
    assert_read(&log, "form", &item.to_string());
}
#[test]
fn cr28_c3a_screen_line_and_refusals() {
    let (_, log) = logged(|| {
        views::screen_shown("session", Some(42), 412, "kept").unwrap();
        assert_eq!(
            views::screen_shown("nope", None, 1, "read")
                .unwrap_err()
                .code(),
            "invalid_value"
        );
        assert_eq!(
            views::screen_shown("details", Some(42), 5, "cached")
                .unwrap_err()
                .code(),
            "invalid_value"
        );
    });
    let found = lines(&log, "screen.shown");
    assert_eq!(found.len(), 1, "{log}");
    assert!(found[0].contains("screen=session id=42 ms=412 from=kept"));
}
#[test]
fn cr28_c3b_phone_sessions_line() {
    in_own_process(module_path!(), "cr28_c3b_phone_sessions_line", || {
        let log = global_log();
        let a = TestApp::new().unwrap();
        session(&a, "CR28-P1");
        session(&a, "CR28-P2");
        let phone = TestPhone::start(&a);
        let token = phone.pair(&a);
        let response = tokio::runtime::Runtime::new().unwrap().block_on(async {
            reqwest::Client::new()
                .get(phone.url("/api/phone/v1/sessions"))
                .bearer_auth(token)
                .send()
                .await
                .unwrap()
        });
        assert!(response.status().is_success());
        assert_eq!(
            lines(&text(&log), "screen.shown screen=phone_sessions id=-").len(),
            1
        );
    });
}
#[test]
fn cr28_c3c_phone_open_line() {
    in_own_process(module_path!(), "cr28_c3c_phone_open_line", || {
        let log = global_log();
        let a = TestApp::with_camera().unwrap();
        let s = session(&a, "CR28-P3");
        let phone = TestPhone::start(&a);
        let token = phone.pair(&a);
        let response = tokio::runtime::Runtime::new().unwrap().block_on(async {
            reqwest::Client::new()
                .post(phone.url(&format!("/api/phone/v1/sessions/{s}/open")))
                .bearer_auth(token)
                .send()
                .await
                .unwrap()
        });
        assert!(response.status().is_success());
        assert_eq!(
            lines(
                &text(&log),
                &format!("screen.shown screen=phone_session id={s}")
            )
            .len(),
            1
        );
    });
}
