//! CR5·U1 (`plans/CR5_live_measurements.md`): the live measurements as the Mac's log shows them.
//! Every test reads lines written on another thread (the adapter's poll, the phone server's
//! runtime), so each body runs in its own process with a process-wide subscriber (P70, p53).
use futures_util::{SinkExt, StreamExt};
use psm_core::domain::{
    camera::Link,
    live::{CameraFrame, PublishOutcome},
};
use psm_integrations::phone::{
    link::{Band, LinkSample, WifiSample},
    pairing::PhonePairings,
    server::PhoneTimings,
};
use psm_testkit::{
    TestApp,
    isolation::in_own_process,
    phone::{FakeLink, TestPhone},
};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, protocol::CloseFrame},
};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
const SOURCE: u64 = (1 << 32) | 1;

// ---------------------------------------------------------------- log capture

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
    /// Waits up to `within` for a `name` line passing `pred`.
    fn wait_for(
        &self,
        name: &str,
        within: Duration,
        pred: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let end = Instant::now() + within;
        loop {
            if let Some(l) = self.lines(name).into_iter().find(|l| pred(l)) {
                return Some(l);
            }
            if Instant::now() >= end {
                return None;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
/// The value of `key=` in a log message (pairs are matched by key, never by position).
fn kv<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
}
fn num(line: &str, key: &str) -> u64 {
    kv(line, key)
        .unwrap_or_else(|| panic!("{key} missing: {line}"))
        .parse()
        .unwrap_or_else(|_| panic!("{key} not an integer: {line}"))
}
/// A one-decimal value (`12.3`), else `None`.
fn dec1(value: &str) -> Option<f64> {
    let (_, frac) = value.split_once('.')?;
    (frac.len() == 1).then(|| value.parse().ok()).flatten()
}

// ---------------------------------------------------------------- camera (C2)

fn sidecar(event: &str, fields: Value) -> String {
    let mut v = json!({"timestamp":"2026-11-29T10:00:00.000Z","source":"sdk","event":event});
    v.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    format!("{v}\n")
}
const READY: &str = r#"{"timestamp":"2026-11-29T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;
fn started(transport: &str) -> String {
    sidecar(
        "liveview.started",
        json!({"epoch":1,"transport":transport,"status":"enabled","frame_channel":"connected"}),
    )
}
fn window_stats() -> String {
    sidecar(
        "liveview.stats",
        json!({"epoch":1,"frames":200,"repeats":500,"errors":1,"fps":20.0,"window_ms":10000,"pulls":702,
            "new_frames":200,"same_frames":500,"not_updated":0,"empty":1,"failed":1,
            "error_codes":"0x00008000:1","pull_ms_avg":0.4,"pull_ms_max":2.5,"jpeg_bytes_avg":96000,
            "jpeg_bytes_max":140000,"frame_gaps":3,"final":false}),
    )
}
/// Runs the script and polls the app until `live.source` is logged.
fn live_source(log: &Log, script: &str) -> (TestApp, String) {
    let a = TestApp::with_camera_script(script).unwrap();
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        a.tick(0).unwrap();
        if let Some(line) = log.lines("live.source").pop() {
            return (a, line);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("no live.source line:\n{}", log.all());
}

#[test]
fn cr5_c2a_window_fields_reach_the_log_and_a_wifi_camera_is_reached_via_its_interface() {
    in_own_process(
        module_path!(),
        "cr5_c2a_window_fields_reach_the_log_and_a_wifi_camera_is_reached_via_its_interface",
        || {
            let log = Log::capture();
            let script = format!(
                "{READY}{}{}{}",
                sidecar(
                    "camera.discovered",
                    json!({"transport":"wifi","ip_address":"127.0.0.1","camera_id":"cam"})
                ),
                started("wifi"),
                window_stats()
            );
            let (_a, source) = live_source(&log, &script);
            let stats = log
                .lines("camera.event liveview.stats")
                .pop()
                .expect("liveview.stats line");
            for (key, value) in [
                ("pulls", "702"),
                ("new_frames", "200"),
                ("same_frames", "500"),
                ("not_updated", "0"),
                ("empty", "1"),
                ("failed", "1"),
                ("error_codes", "0x00008000:1"),
                ("pull_ms_avg", "0.4"),
                ("pull_ms_max", "2.5"),
                ("jpeg_bytes_avg", "96000"),
                ("jpeg_bytes_max", "140000"),
                ("frame_gaps", "3"),
                ("final", "false"),
                ("window_ms", "10000"),
            ] {
                assert_eq!(kv(&stats, key), Some(value), "{key}: {stats}");
            }
            for (key, value) in [
                ("start", "1"),
                ("frames_10s", "200"),
                ("repeats_10s", "500"),
                ("errors_10s", "1"),
                ("via", "lo0"),
            ] {
                assert_eq!(kv(&source, key), Some(value), "{key}: {source}");
            }
        },
    );
}

#[test]
fn cr5_c2b_a_usb_camera_is_via_usb() {
    in_own_process(module_path!(), "cr5_c2b_a_usb_camera_is_via_usb", || {
        let log = Log::capture();
        let (_a, source) = live_source(
            &log,
            &format!("{READY}{}{}", started("usb"), window_stats()),
        );
        assert_eq!(kv(&source, "via"), Some("usb"), "{source}");
    });
}

#[test]
fn cr5_c2c_an_older_helpers_stats_line_still_parses() {
    in_own_process(
        module_path!(),
        "cr5_c2c_an_older_helpers_stats_line_still_parses",
        || {
            let log = Log::capture();
            let old = sidecar(
                "liveview.stats",
                json!({"epoch":1,"frames":200,"repeats":500,"errors":0,"fps":20.0}),
            );
            let (a, source) = live_source(&log, &format!("{READY}{}{old}", started("usb")));
            for (key, value) in [
                ("start", "1"),
                ("frames_10s", "200"),
                ("repeats_10s", "500"),
                ("errors_10s", "0"),
                ("via", "usb"),
            ] {
                assert_eq!(kv(&source, key), Some(value), "{key}: {source}");
            }
            assert!(!log.all().contains("unparsable sidecar line"));
            assert!(
                !a.camera_runtime()
                    .helper_log()
                    .iter()
                    .any(|l| l.contains("unparsable sidecar line")),
                "{:?}",
                a.camera_runtime().helper_log()
            );
        },
    );
}

// ---------------------------------------------------------------- phone server (C3–C6)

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
/// A new pairing: its id and token.
fn pair(a: &TestApp) -> (i64, String) {
    let created = PhonePairings::new(a.store(), a.clock.as_ref())
        .create(None)
        .unwrap();
    (created.id, created.token)
}
/// Connects and waits for `hello`: the socket and its viewer id.
async fn connect(phone: &TestPhone, token: &str) -> (Ws, u64) {
    let (mut ws, _) =
        tokio_tungstenite::connect_async(phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")))
            .await
            .unwrap();
    let viewer = loop {
        let message = tokio::time::timeout(Duration::from_secs(2), ws.next())
            .await
            .expect("hello")
            .unwrap()
            .unwrap();
        if let Message::Text(text) = message {
            let v: Value = serde_json::from_str(text.as_str()).unwrap();
            if v["type"] == "hello" {
                break v["viewer_id"].as_u64().unwrap();
            }
        }
    };
    (ws, viewer)
}
async fn demand(ws: &mut Ws) {
    ws.send(Message::Text(
        json!({"type":"demand","gen":1,"live":true,"visible":true})
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    loop {
        if let Some(Ok(Message::Text(text))) = ws.next().await {
            let v: Value = serde_json::from_str(text.as_str()).unwrap();
            if v["type"] == "demand_ack" {
                break;
            }
        }
    }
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
/// Reads until `n` binary frames arrived (answering pings meanwhile).
async fn read_frames(ws: &mut Ws, n: usize) {
    let mut got = 0;
    let end = tokio::time::Instant::now() + Duration::from_secs(3);
    while got < n {
        assert!(
            tokio::time::Instant::now() < end,
            "only {got} of {n} frames"
        );
        if let Ok(Some(Ok(Message::Binary(_)))) =
            tokio::time::timeout(Duration::from_millis(100), ws.next()).await
        {
            got += 1;
        }
    }
}
/// Keeps reading (and so answering pings) for `span`.
async fn read_for(ws: &mut Ws, span: Duration) {
    let end = tokio::time::Instant::now() + span;
    while tokio::time::Instant::now() < end {
        let _ = tokio::time::timeout(Duration::from_millis(50), ws.next()).await;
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

fn wifi_sample() -> LinkSample {
    LinkSample {
        wifi: Some(WifiSample {
            interface: "en0".into(),
            rssi_dbm: Some(-61),
            noise_dbm: Some(-92),
            tx_mbps: Some(866.0),
            channel: Some(149),
            band: Some(Band::Ghz5),
            width_mhz: Some(80),
        }),
        wired: vec!["en7".into()],
    }
}
/// Starts the server with `sample` (report 200 ms), runs `setup`, and returns the first
/// `live.link` line within 3 report periods (+ one period of scheduling slack).
fn link_line_after(log: &Log, sample: LinkSample, setup: impl FnOnce(&TestApp)) -> String {
    let a = TestApp::with_camera().unwrap();
    let link = FakeLink::new(sample, vec![FakeLink::loopback()]);
    let _phone = TestPhone::start_with_link(&a, timings(5000, 15000, 200), link);
    setup(&a);
    log.wait_for("live.link", Duration::from_millis(800), |_| true)
        .unwrap_or_else(|| panic!("no live.link line:\n{}", log.all()))
}

#[test]
fn cr5_c3a_the_macs_wifi_link_is_logged_while_live() {
    in_own_process(
        module_path!(),
        "cr5_c3a_the_macs_wifi_link_is_logged_while_live",
        || {
            let log = Log::capture();
            let line = link_line_after(&log, wifi_sample(), |a| {
                a.live_hub().source_started(Link::Wireless, SOURCE)
            });
            assert_eq!(
                line,
                "live.link wifi=en0 rssi=-61 noise=-92 tx_mbps=866 channel=149 band=5 width_mhz=80 wired=en7 camera=wifi"
            );
        },
    );
}

#[test]
fn cr5_c3b_values_macos_does_not_give_are_dashes() {
    in_own_process(
        module_path!(),
        "cr5_c3b_values_macos_does_not_give_are_dashes",
        || {
            let log = Log::capture();
            let sample = LinkSample {
                wifi: Some(WifiSample {
                    interface: "en0".into(),
                    rssi_dbm: None,
                    noise_dbm: None,
                    tx_mbps: None,
                    channel: None,
                    band: None,
                    width_mhz: None,
                }),
                wired: vec![],
            };
            let line = link_line_after(&log, sample, |a| {
                a.live_hub().source_started(Link::Cable, SOURCE)
            });
            assert_eq!(
                line,
                "live.link wifi=en0 rssi=- noise=- tx_mbps=- channel=- band=- width_mhz=- wired=none camera=usb"
            );
        },
    );
}

#[test]
fn cr5_c3c_no_wifi_and_two_wired_links() {
    in_own_process(
        module_path!(),
        "cr5_c3c_no_wifi_and_two_wired_links",
        || {
            let log = Log::capture();
            let sample = LinkSample {
                wifi: None,
                wired: vec!["en7".into(), "en8".into()],
            };
            let line = link_line_after(&log, sample, |a| {
                a.live_hub().source_started(Link::Cable, SOURCE)
            });
            assert_eq!(
                line,
                "live.link wifi=none rssi=- noise=- tx_mbps=- channel=- band=- width_mhz=- wired=en7+en8 camera=usb"
            );
        },
    );
}

#[test]
fn cr5_c3d_no_link_line_without_live_view_or_a_phone() {
    in_own_process(
        module_path!(),
        "cr5_c3d_no_link_line_without_live_view_or_a_phone",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let link = FakeLink::new(wifi_sample(), vec![FakeLink::loopback()]);
            let phone = TestPhone::start_with_link(&a, timings(5000, 15000, 200), link);
            std::thread::sleep(Duration::from_millis(5 * 200));
            assert!(log.lines("live.link").is_empty(), "{}", log.all());
            let (_, token) = pair(&a);
            rt().block_on(async {
                let (mut ws, _) = connect(&phone, &token).await;
                read_for(&mut ws, Duration::from_millis(800)).await;
            });
            let line = log
                .lines("live.link")
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("no live.link line:\n{}", log.all()));
            assert_eq!(kv(&line, "camera"), Some("off"), "{line}");
        },
    );
}

#[test]
fn cr5_c4a_the_open_line_names_the_interface_the_phone_is_reached_through() {
    in_own_process(
        module_path!(),
        "cr5_c4a_the_open_line_names_the_interface_the_phone_is_reached_through",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(5000, 15000, 10_000));
            let (pairing, token) = pair(&a);
            let viewer = rt().block_on(async { connect(&phone, &token).await.1 });
            let expected = format!(
                "phone.viewer opened viewer={viewer} pairing={pairing} reason=open via=lo0"
            );
            assert!(
                log.wait_for("phone.viewer opened", Duration::from_secs(2), |l| l
                    == expected)
                    .is_some(),
                "{expected}\n{}",
                log.all()
            );
        },
    );
}

#[test]
fn cr5_c4b_the_viewer_window_counts_frames_bytes_and_send_times() {
    in_own_process(
        module_path!(),
        "cr5_c4b_the_viewer_window_counts_frames_bytes_and_send_times",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(5000, 15000, 300));
            let (_, token) = pair(&a);
            let viewer = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                demand(&mut ws).await;
                a.live_hub().source_started(Link::Cable, SOURCE);
                for n in 1..=3 {
                    publish(&a, n);
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                read_frames(&mut ws, 3).await;
                read_for(&mut ws, Duration::from_millis(2 * 300 + 150)).await;
                viewer
            });
            let lines = viewer_windows(&log, viewer);
            assert!(lines.len() >= 3, "{lines:?}");
            let sum = |key| lines.iter().map(|l| num(l, key)).sum::<u64>();
            assert_eq!(sum("sent_10s"), 3, "{lines:?}");
            assert_eq!(sum("skipped_10s"), 0, "{lines:?}");
            assert_eq!(sum("bytes_10s"), 3096, "{lines:?}");
            for line in &lines {
                assert_eq!(kv(line, "client_rejected_10s"), Some("0"), "{line}");
                if num(line, "sent_10s") > 0 {
                    let avg = dec1(kv(line, "send_ms_avg").unwrap()).expect(line);
                    let max = dec1(kv(line, "send_ms_max").unwrap()).expect(line);
                    assert!(avg <= max, "{line}");
                } else {
                    assert_eq!(kv(line, "bytes_10s"), Some("0"), "{line}");
                    assert_eq!(kv(line, "send_ms_avg"), Some("-"), "{line}");
                    assert_eq!(kv(line, "send_ms_max"), Some("-"), "{line}");
                }
            }
        },
    );
}

#[test]
fn cr5_c4c_numbered_pings_measure_the_round_trip() {
    in_own_process(
        module_path!(),
        "cr5_c4c_numbered_pings_measure_the_round_trip",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(100, 15000, 300));
            let (_, token) = pair(&a);
            let viewer = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                read_for(&mut ws, Duration::from_millis(1500)).await;
                viewer
            });
            let lines = viewer_windows(&log, viewer);
            let pings: u64 = lines.iter().map(|l| num(l, "pings_10s")).sum();
            let pongs: u64 = lines.iter().map(|l| num(l, "pongs_10s")).sum();
            assert!(pings >= 10, "{lines:?}");
            assert!(pongs + 1 >= pings && pongs <= pings, "{lines:?}");
            for line in &lines {
                if num(line, "pongs_10s") > 0 {
                    let avg = dec1(kv(line, "ping_ms_avg").unwrap()).expect(line);
                    let max = dec1(kv(line, "ping_ms_max").unwrap()).expect(line);
                    assert!(avg <= max, "{line}");
                } else {
                    assert_eq!(kv(line, "ping_ms_avg"), Some("-"), "{line}");
                    assert_eq!(kv(line, "ping_ms_max"), Some("-"), "{line}");
                }
            }
        },
    );
}

/// The `phone.viewer closed` line of `viewer`, waited for.
fn closed_line(log: &Log, viewer: u64, within: Duration) -> String {
    let id = viewer.to_string();
    log.wait_for("phone.viewer closed", within, |l| {
        kv(l, "viewer") == Some(id.as_str())
    })
    .unwrap_or_else(|| panic!("no close line:\n{}", log.all()))
}

#[test]
fn cr5_c5a_an_idle_close_says_how_long_the_phone_was_silent() {
    in_own_process(
        module_path!(),
        "cr5_c5a_an_idle_close_says_how_long_the_phone_was_silent",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(100, 600, 200));
            let (pairing, token) = pair(&a);
            let (viewer, line) = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                demand(&mut ws).await;
                a.live_hub().source_started(Link::Cable, SOURCE);
                publish(&a, 1);
                read_frames(&mut ws, 1).await;
                publish(&a, 2);
                read_frames(&mut ws, 1).await;
                // The socket stays open; nothing more is read (no pongs either).
                let line = tokio::task::spawn_blocking({
                    let log = log.clone();
                    move || closed_line(&log, viewer, Duration::from_secs(3))
                })
                .await
                .unwrap();
                drop(ws);
                (viewer, line)
            });
            assert!(
                line.starts_with(&format!(
                    "phone.viewer closed viewer={viewer} pairing={pairing} reason=idle "
                )),
                "{line}"
            );
            let (h, l) = (num(&line, "heard_ms_ago"), num(&line, "life_ms"));
            assert!((600..=900).contains(&h), "{line}");
            assert!(l >= h, "{line}");
            assert_eq!(kv(&line, "frames"), Some("2"), "{line}");
            assert_eq!(kv(&line, "bytes"), Some("2064"), "{line}");
        },
    );
}

#[test]
fn cr5_c5b_a_close_by_the_phone_carries_its_totals() {
    in_own_process(
        module_path!(),
        "cr5_c5b_a_close_by_the_phone_carries_its_totals",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(100, 600, 200));
            let (pairing, token) = pair(&a);
            let viewer = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                demand(&mut ws).await;
                a.live_hub().source_started(Link::Cable, SOURCE);
                publish(&a, 1);
                read_frames(&mut ws, 1).await;
                ws.send(Message::Close(Some(CloseFrame {
                    code: 1000.into(),
                    reason: "".into(),
                })))
                .await
                .unwrap();
                read_for(&mut ws, Duration::from_millis(200)).await;
                viewer
            });
            let line = closed_line(&log, viewer, Duration::from_secs(2));
            assert!(
                line.starts_with(&format!(
                    "phone.viewer closed viewer={viewer} pairing={pairing} reason=closed "
                )),
                "{line}"
            );
            assert!(num(&line, "heard_ms_ago") < 300, "{line}");
            assert!(
                num(&line, "life_ms") >= num(&line, "heard_ms_ago"),
                "{line}"
            );
            assert_eq!(kv(&line, "frames"), Some("1"), "{line}");
            assert_eq!(kv(&line, "bytes"), Some("1032"), "{line}");
        },
    );
}

/// Fixture V of CR5·C6.
fn v() -> Value {
    json!({"type":"client_stats","v":1,"window_ms":10000,"frames_rx":240,"frames_drawn":231,
        "gap_ms_avg":43.3,"gap_ms_max":180.0,"draw_ms_avg":11.2,"draw_ms_max":38.0,"hidden_ms":0,
        "reconnects":[{"code":1006,"reason":"","down_ms":3200}],
        "net":{"type":"wifi","downlink_mbps":9.5}})
}
fn with(edit: impl FnOnce(&mut Value)) -> String {
    let mut value = v();
    edit(&mut value);
    value.to_string()
}
async fn send_text(ws: &mut Ws, text: String) {
    ws.send(Message::Text(text.into())).await.unwrap();
}

#[test]
fn cr5_c6a_the_phones_report_is_logged_once() {
    in_own_process(
        module_path!(),
        "cr5_c6a_the_phones_report_is_logged_once",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(5000, 15000, 10_000));
            let (pairing, token) = pair(&a);
            let viewer = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                send_text(&mut ws, v().to_string()).await;
                read_for(&mut ws, Duration::from_millis(400)).await;
                viewer
            });
            let expected = format!(
                "phone.client_stats viewer={viewer} pairing={pairing} window_ms=10000 rx=240 drawn=231 \
                 gap_ms_avg=43.3 gap_ms_max=180.0 draw_ms_avg=11.2 draw_ms_max=38.0 hidden_ms=0 reconnects=1 \
                 closes=1006:3200:- net=wifi downlink_mbps=9.5 age_ms_avg=- age_ms_max=- rx_gap_ms_max=- \
                 rx_gaps_400=- gaps_400=-"
            );
            assert_eq!(log.lines("phone.client_stats"), vec![expected]);
        },
    );
}

#[test]
fn cr5_c6b_a_bad_report_is_counted_never_logged_and_keeps_the_socket() {
    in_own_process(
        module_path!(),
        "cr5_c6b_a_bad_report_is_counted_never_logged_and_keeps_the_socket",
        || {
            let log = Log::capture();
            let a = TestApp::with_camera().unwrap();
            let phone = TestPhone::start_with(&a, timings(5000, 15000, 200));
            let (_, token) = pair(&a);
            let padded = {
                let base = v().to_string();
                format!("{base}{}", " ".repeat(2049 - base.len()))
            };
            assert_eq!(padded.len(), 2049);
            let bad = vec![
                padded,
                "not json".to_owned(),
                with(|v| v["x"] = json!(1)),
                with(|v| v["frames_rx"] = json!(-1)),
                with(|v| v["reconnects"] = json!(vec![v["reconnects"][0].clone(); 9])),
                with(|v| v["reconnects"][0]["reason"] = json!("going away")),
                with(|v| v["v"] = json!(2)),
            ];
            let viewer = rt().block_on(async {
                let (mut ws, viewer) = connect(&phone, &token).await;
                send_text(&mut ws, v().to_string()).await;
                read_for(&mut ws, Duration::from_millis(100)).await;
                for text in bad {
                    send_text(&mut ws, text).await;
                }
                send_text(&mut ws, v().to_string()).await;
                read_for(&mut ws, Duration::from_millis(3 * 200 + 100)).await;
                assert_eq!(a.live_hub().viewer_count(), 1, "the socket stays open");
                viewer
            });
            assert_eq!(log.lines("phone.client_stats").len(), 2, "{}", log.all());
            let rejected: u64 = viewer_windows(&log, viewer)
                .iter()
                .map(|l| num(l, "client_rejected_10s"))
                .sum();
            assert_eq!(rejected, 7);
        },
    );
}
