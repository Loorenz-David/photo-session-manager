//! The HTTP seam of the Manager adapter (master plan §4.2): `ManagerHttp` (live `ReqwestManager`
//! here, testkit `FakeManager`). One client; redirects are never followed, so the key cannot
//! leave its configured host (MC-MG16); connect 10 s, total 15 s. Nothing here logs; `Debug`
//! never shows headers or bodies.
use std::{
    sync::{Mutex, mpsc},
    time::Duration,
};

/// Connect time-out of a Manager call.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Total time-out of a Manager call.
pub const TOTAL_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone, PartialEq, Eq)]
pub struct HttpCall {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub timeout_s: u32,
}

impl std::fmt::Debug for HttpCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpCall")
            .field("method", &self.method)
            .field("url", &self.url)
            .field("headers", &"<redacted>")
            .field("body", &"<redacted>")
            .field("timeout_s", &self.timeout_s)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpReply {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetError {
    Timeout,
    Connect,
    Other,
}

pub trait ManagerHttp: Send + Sync {
    /// Sends one request; `Err` only for a transport failure, never for an HTTP status.
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError>;
}

/// A transport that never reaches anything (every call a connection error).
pub struct NoTransport;
impl ManagerHttp for NoTransport {
    fn send(&self, _: HttpCall) -> Result<HttpReply, NetError> {
        Err(NetError::Connect)
    }
}

type Task = Box<dyn FnOnce(&tokio::runtime::Runtime, &reqwest::Client) + Send>;

/// The live transport: an async `reqwest` client on a private worker thread with its own Tokio
/// runtime (as `ReqwestPricing`), safe to create, use and drop from any thread.
pub struct ReqwestManager {
    tasks: Mutex<mpsc::Sender<Task>>,
}

/// The one client of the Manager transport: no redirects, connect 10 s, total 15 s.
fn client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(TOTAL_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

impl ReqwestManager {
    pub fn new() -> Result<Self, NetError> {
        let (tx, rx) = mpsc::channel::<Task>();
        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        std::thread::Builder::new()
            .name("psm-manager-http".into())
            .spawn(move || {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    let _ = ready_tx.send(false);
                    return;
                };
                let Ok(client) = client() else {
                    let _ = ready_tx.send(false);
                    return;
                };
                let _ = ready_tx.send(true);
                while let Ok(task) = rx.recv() {
                    task(&runtime, &client);
                }
            })
            .map_err(|_| NetError::Other)?;
        if !ready_rx.recv().unwrap_or(false) {
            return Err(NetError::Other);
        }
        Ok(Self {
            tasks: Mutex::new(tx),
        })
    }
}

impl ManagerHttp for ReqwestManager {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        let (tx, rx) = mpsc::channel();
        let task: Task = Box::new(move |runtime, client| {
            let result = runtime.block_on(async {
                let method = reqwest::Method::from_bytes(req.method.as_bytes())
                    .map_err(|_| NetError::Other)?;
                let mut builder = client
                    .request(method, &req.url)
                    .timeout(Duration::from_secs(u64::from(req.timeout_s)));
                for (name, value) in &req.headers {
                    builder = builder.header(name, value);
                }
                if let Some(body) = req.body {
                    builder = builder
                        .header("Content-Type", "application/json")
                        .body(body);
                }
                let response = builder.send().await.map_err(|e| {
                    if e.is_timeout() {
                        NetError::Timeout
                    } else if e.is_connect() {
                        NetError::Connect
                    } else {
                        NetError::Other
                    }
                })?;
                let status = response.status().as_u16();
                let body = response
                    .bytes()
                    .await
                    .map_err(|e| {
                        if e.is_timeout() {
                            NetError::Timeout
                        } else {
                            NetError::Other
                        }
                    })?
                    .to_vec();
                Ok(HttpReply { status, body })
            });
            let _ = tx.send(result);
        });
        self.tasks
            .lock()
            .map_err(|_| NetError::Other)?
            .send(task)
            .map_err(|_| NetError::Other)?;
        rx.recv().map_err(|_| NetError::Other)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    /// MG1·C6(c): a 307 is answered as is; nothing reaches the `Location`.
    #[test]
    fn mg1_c6c_redirect_is_not_followed() {
        let destination = TcpListener::bind("127.0.0.1:0").unwrap();
        destination.set_nonblocking(true).unwrap();
        let destination_address = destination.local_addr().unwrap();
        let source = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = source.local_addr().unwrap();
        let handler = std::thread::spawn(move || {
            let (mut socket, _) = source.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut buffer = [0u8; 2048];
            let n = socket.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..n]).to_ascii_lowercase();
            write!(
                socket,
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{destination_address}/api/v1/photography/workers\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            request
        });
        let client = ReqwestManager::new().unwrap();
        let answer = client
            .send(HttpCall {
                method: "GET".into(),
                url: format!("http://{address}/api/v1/photography/workers"),
                headers: vec![("X-API-KEY".into(), "k-test".into())],
                body: None,
                timeout_s: 15,
            })
            .unwrap();
        let request = handler.join().unwrap();
        assert!(request.starts_with("get /api/v1/photography/workers"));
        assert_eq!(answer.status, 307);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            destination.accept().map_err(|e| e.kind()).err(),
            Some(std::io::ErrorKind::WouldBlock),
            "no request reached the Location"
        );
    }
}
