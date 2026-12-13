//! The REEKON T1M Bluetooth adapter (book 10I MC-MT13; facts `evidence/reekon_t1m.md` S1–S33).
pub mod adapter;
pub mod advert;
pub mod check;
pub mod decode;
#[cfg(any(test, feature = "test-fixtures"))]
pub mod fixtures;
pub mod link;
pub mod uuids;
