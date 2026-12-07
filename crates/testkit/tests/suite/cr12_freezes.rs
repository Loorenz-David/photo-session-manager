//! CR12·U4 (`plans/CR12_fewer_trips_and_fixes.md`; `master_plan_corrections.md` §5 DF4): row
//! CR12·C16, the freeze fields of the Mac's two hops as its log shows them. The lines are written on
//! other threads (the adapter's poll, the phone server's runtime), so each body runs in its own
//! process with a process-wide subscriber (CR5's log capture). The 450 ms pause is real time (the
//! hub and the socket writer stamp `Instant::now()`).
use futures_util::{SinkExt, StreamExt};
use psm_core::domain::{
    camera::Link,
    live::{CameraFrame, PublishOutcome},
};
use psm_integrations::phone::{pairing::PhonePairings, server::PhoneTimings};
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
const SOURCE: u64 = (1 << 32) | 1;
const READY: &str = r#"{"timestamp":"2026-11-30T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;

#[derive(Clone)]
struct Log(Arc<Mutex<Vec<u8>>>);
struct LogWriter(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Log {
    /// Installs the process-wide subscriber (call once, inside `in_own_process`).
    fn capture() -> Self {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let target = buf.clone();
        tracing_subscriber::fmt()
            .with_writer(move || LogWriter(target.clone()))
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .try_init()
            .unwrap();
        Self(buf)
    }
    /// The messages that start with `name` (each from `name` to the end of its line).
    fn lines(&self, name: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let needle = format!("{name} ");
        text.lines()
            .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
            .collect()
    }
    fn all(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}
/// The value of `key=` in a log message.
fn kv<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
}
/// A one-decimal value (`12.3`), else `None`.
fn dec1(value: &str) -> Option<f64> {
    let (_, frac) = value.split_once('.')?;
    (frac.len() == 1).then(|| value.parse().ok()).flatten()
}
fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}
fn timings(ping_ms: u64, idle_ms: u64, report_ms: u64) -> PhoneTimings {
    PhoneTimings {
        ping: Duration::from_millis(ping_ms),
        idle_close: Duration::from_millis(idle_ms),
        stall_close: Duration::from_secs(3),
        report: Duration::from_millis(report_ms),
    }
}
fn pair(a: &TestApp) -> String {
    PhonePairings::new(a.store(), a.clock.as_ref())
        .create(None)
        .unwrap()
        .token
}
fn publish(a: &TestApp, n: u32) {
    let frame = CameraFrame {
        source: SOURCE,
        frame_no: n,
        width: 640,
        height: 424,
        jpeg: vec![7; 1000],
        link: Link::Cable,
    };
    assert!(matches!(
        a.live_hub().publish(frame),
        PublishOutcome::Forwarded { .. }
    ));
}
/// Six frames 50 ms apart, with a 450 ms pause between the 3rd and the 4th.
async fn frames_with_a_pause(a: &TestApp) {
    for n in 1..=6 {
        if n > 1 {
            let pause = if n == 4 { 450 } else { 50 };
            tokio::time::sleep(Duration::from_millis(pause)).await;
        }
        publish(a, n);
    }
}
/// The periodic `live.viewer` lines of `viewer` (not the demand line, which has `live=`).
fn viewer_windows(log: &Log, viewer: u64) -> Vec<String> {
    let id = viewer.to_string();
    log.lines("live.viewer")
        .into_iter()
        .filter(|l| kv(l, "viewer") == Some(id.as_str()) && kv(l, "live").is_none())
        .collect()
}
fn assert_one_freeze(line: &str) {
    assert_eq!(kv(line, "gaps_400"), Some("1"), "{line}");
    let max = dec1(kv(line, "gap_ms_max").expect(line)).expect(line);
    assert!(max >= 450.0, "{line}");
}

#[test]
fn cr12_c16a_the_hubs_publish_gaps_reach_the_live_source_line() {
    in_own_process(
        module_path!(),
        "cr12_c16a_the_hubs_publish_gaps_reach_the_live_source_line",
        || {
            let log = Log::capture();
            // A scripted fake helper runs injected lines appended after it started: wait for it.
            let a = TestApp::with_camera_script(READY).unwrap();
            let end = Instant::now() + Duration::from_secs(5);
            while !a.camera_status().is_ok_and(|s| {
                matches!(s, psm_core::domain::camera::CameraStatus::Connected { .. })
            }) {
                assert!(Instant::now() < end, "the fake helper did not connect");
                a.tick(0).unwrap();
                std::thread::sleep(Duration::from_millis(10));
            }
            a.live_hub().source_started(Link::Cable, SOURCE);
            rt().block_on(frames_with_a_pause(&a));
            a.inject(
                "liveview.stats",
                json!({"epoch":1,"frames":6,"repeats":0,"errors":0,"fps":10.0}),
            )
            .unwrap();
            let end = Instant::now() + Duration::from_secs(5);
            let line = loop {
                a.tick(0).unwrap();
                if let Some(line) = log.lines("live.source").pop() {
                    break line;
                }
                assert!(Instant::now() < end, "no live.source line:\n{}", log.all());
                std::thread::sleep(Duration::from_millis(10));
            };
            assert_one_freeze(&line);
        },
    );
}

#[test]
fn cr12_c16b_a_phones_write_gaps_reach_its_live_viewer_line() {
    in_own_process(
        module_path!(),
        "cr12_c16b_a_phones_write_gaps_reach_its_live_viewer_line",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(5000, 15000, 3000));
            let token = pair(&a);
            let viewer = rt().block_on(async {
                let (mut ws, _) = tokio_tungstenite::connect_async(
                    phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")),
                )
                .await
                .unwrap();
                let mut viewer = None;
                ws.send(Message::Text(
                    json!({"type":"demand","gen":1,"live":true,"visible":true})
                        .to_string()
                        .into(),
                ))
                .await
                .unwrap();
                while let Some(Ok(message)) = ws.next().await {
                    if let Message::Text(text) = message {
                        let v: Value = serde_json::from_str(text.as_str()).unwrap();
                        if v["type"] == "hello" {
                            viewer = v["viewer_id"].as_u64();
                        }
                        if v["type"] == "demand_ack" {
                            break;
                        }
                    }
                }
                a.live_hub().source_started(Link::Cable, SOURCE);
                let reader = async {
                    let mut ws: Ws = ws;
                    let end = tokio::time::Instant::now() + Duration::from_millis(4500);
                    while tokio::time::Instant::now() < end {
                        let _ = tokio::time::timeout(Duration::from_millis(50), ws.next()).await;
                    }
                };
                tokio::join!(frames_with_a_pause(&a), reader);
                viewer.expect("hello")
            });
            let lines = viewer_windows(&log, viewer);
            let line = lines
                .iter()
                .find(|l| kv(l, "sent_10s") != Some("0"))
                .unwrap_or_else(|| panic!("no window with frames: {lines:?}\n{}", log.all()));
            assert_eq!(kv(line, "sent_10s"), Some("6"), "{line}");
            assert_one_freeze(line);
        },
    );
}
