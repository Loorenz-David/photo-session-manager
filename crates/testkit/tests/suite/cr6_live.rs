//! CR6·U3 — the live picture (`master_plan_corrections.md` §5 HC, CK): rows CR6·C8 (the helper copy
//! `refresh_sidecar_copy` reports) and CR6·C11(a) (the Mac answers the phone's `clock` text).
use futures_util::{SinkExt, StreamExt};
use psm_infra::paths::AppPaths;
use psm_integrations::{
    camera::support::{
        self,
        manifest::Manifest,
        sony::{CopyState, HelperCopy},
    },
    phone::server::PhoneTimings,
};
use psm_testkit::{TestApp, phone::TestPhone};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

// ---- CR6·C8: the helper copy line's state (HC1) ----

/// Installed camera support as `support::installed` recognises it (the version folder named by
/// the test manifest, an executable `camera-sidecar` holding `old helper`), and a bundled helper
/// holding `new helper`. Neither is a Mach-O file, so neither is signed.
fn installed_support(
    dir: &tempfile::TempDir,
) -> (AppPaths, std::path::PathBuf, std::path::PathBuf) {
    let paths = AppPaths::for_dir(dir.path().join("data"));
    support::with_test_manifest(
        &paths,
        Manifest {
            version: "2.02.00".into(),
            files: vec![],
        },
    );
    let folder = paths.root.join("camera/sony/2.02.00");
    fs::create_dir_all(&folder).unwrap();
    let installed = folder.join("camera-sidecar");
    fs::write(&installed, b"old helper").unwrap();
    fs::set_permissions(&installed, fs::Permissions::from_mode(0o755)).unwrap();
    let bundled = dir.path().join("bundled-camera-sidecar");
    fs::write(&bundled, b"new helper").unwrap();
    assert_eq!(
        support::installed(&paths).map(|s| s.sidecar_path),
        Some(installed.clone())
    );
    (paths, installed, bundled)
}
fn hex12(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(6)
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn cr6_c8a_a_changed_bundle_is_copied_over_the_installed_helper() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, installed, bundled) = installed_support(&dir);
    let copy = support::sony::refresh_sidecar_copy(&paths, &bundled).unwrap();
    assert_eq!(
        copy,
        HelperCopy {
            state: CopyState::Refreshed,
            bundle: hex12(b"new helper"),
        }
    );
    assert_eq!(fs::read(&installed).unwrap(), b"new helper");
}

#[test]
fn cr6_c8b_the_same_bundle_again_is_current_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, installed, bundled) = installed_support(&dir);
    support::sony::refresh_sidecar_copy(&paths, &bundled).unwrap();
    let modified = fs::metadata(&installed).unwrap().modified().unwrap();
    let copy = support::sony::refresh_sidecar_copy(&paths, &bundled).unwrap();
    assert_eq!(
        copy,
        HelperCopy {
            state: CopyState::Current,
            bundle: hex12(b"new helper"),
        }
    );
    assert_eq!(fs::read(&installed).unwrap(), b"new helper");
    assert_eq!(
        fs::metadata(&installed).unwrap().modified().unwrap(),
        modified
    );
}

// ---- CR6·C11(a): the Mac answers `clock` (CK1) ----

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}
fn system_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
async fn send(ws: &mut Ws, text: &str) {
    ws.send(Message::Text(text.to_owned().into()))
        .await
        .unwrap();
}
/// The `clock` texts the Mac sends within `wait`; panics if the socket closes.
async fn clocks_within(ws: &mut Ws, wait: Duration, stop_at_first: bool) -> Vec<Value> {
    let mut found = Vec::new();
    let end = tokio::time::Instant::now() + wait;
    while let Ok(next) = tokio::time::timeout_at(end, ws.next()).await {
        match next {
            Some(Ok(Message::Text(text))) => {
                let v: Value = serde_json::from_str(text.as_str()).unwrap();
                if v["type"] == "clock" {
                    found.push(v);
                    if stop_at_first {
                        break;
                    }
                }
            }
            Some(Ok(Message::Close(frame))) => panic!("socket closed: {frame:?}"),
            Some(Ok(_)) => {}
            other => panic!("socket ended: {other:?}"),
        }
    }
    found
}

#[test]
fn cr6_c11a_a_clock_request_is_answered_with_the_macs_time_and_invalid_ones_are_not() {
    let a = TestApp::with_camera().unwrap();
    let phone = TestPhone::start_with(
        &a,
        PhoneTimings {
            ping: Duration::from_millis(200),
            idle_close: Duration::from_secs(10),
            stall_close: Duration::from_secs(3),
            report: Duration::from_secs(10),
        },
    );
    let token = phone.pair(&a);
    rt().block_on(async {
        let stream = tokio::net::TcpStream::connect(phone.server.local_addr().unwrap())
            .await
            .unwrap();
        let (mut ws, _) = tokio_tungstenite::client_async(
            phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")),
            MaybeTlsStream::Plain(stream),
        )
        .await
        .unwrap();
        let before = system_ms();
        send(&mut ws, r#"{"type":"clock","t":123}"#).await;
        let first = clocks_within(&mut ws, Duration::from_secs(5), true).await;
        let after = system_ms();
        assert_eq!(first.len(), 1);
        let m = first[0]["mac_ms"].as_i64().unwrap();
        assert_eq!(first[0], json!({"type": "clock", "t": 123, "mac_ms": m}));
        assert!(before <= m && m <= after, "{before} <= {m} <= {after}");
        send(&mut ws, r#"{"type":"clock","t":-1}"#).await;
        send(&mut ws, r#"{"type":"clock","t":1,"x":0}"#).await;
        assert_eq!(
            clocks_within(&mut ws, Duration::from_millis(500), false).await,
            Vec::<Value>::new()
        );
        send(&mut ws, r#"{"type":"clock","t":456}"#).await;
        let last = clocks_within(&mut ws, Duration::from_secs(5), true).await;
        assert_eq!(last.len(), 1);
        assert_eq!(last[0]["t"], json!(456));
        assert_eq!(a.live_hub().viewer_count(), 1);
    });
}
