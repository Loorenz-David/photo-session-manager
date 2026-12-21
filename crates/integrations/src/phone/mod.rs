//! The phone remote (book 11 §Phone remote, 10J; `master_plan_live.md` §5 PH): pairing, the Mac's
//! name and addresses for the QR code, and (LV2·U4–U5) the embedded HTTP + WebSocket server over
//! the same core services as the Mac's commands.
pub mod auth;
pub mod client_stats;
pub mod clock;
pub mod host;
pub mod link;
pub mod measuring;
pub mod pairing;
pub mod requests;
pub(crate) mod routes;
pub mod server;
pub(crate) mod studio;
pub mod view_cache;
pub mod web_root;
pub mod wire;
pub mod ws;
