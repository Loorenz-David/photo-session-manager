use crate::{
    Result,
    domain::camera::{
        CameraCapabilities, CameraStatus, CaptureId, Delivery, DeliveryOutcome, ExposureObserved,
        Link,
    },
    domain::live::{FocusId, FocusPoint},
};
use std::path::Path;

pub trait CameraProvider: Send + Sync {
    fn raw_extensions(&self) -> &'static [&'static str];
    fn status(&self) -> Result<CameraStatus>;
    fn capture(&self) -> Result<CaptureId>;
    fn capabilities(&self) -> CameraCapabilities;
    fn focus(&self, _point: FocusPoint, _autofocus: bool) -> Result<FocusId> {
        Err(crate::Error::FocusUnsupported)
    }
    /// Closes and reopens the camera session (10E MC-33 R-I29: Wi-Fi only). Fails closed for
    /// providers that cannot.
    fn reconnect(&self) -> Result<()> {
        Err(crate::Error::Provider("not supported".into()))
    }
    /// Asks the camera for its FTP state (R-I29: sent when the watchdog first raises).
    fn request_ftp_status(&self) -> Result<()> {
        Err(crate::Error::Provider("not supported".into()))
    }
}
pub trait CaptureSink: Send + Sync {
    fn exposure_observed(&self, e: ExposureObserved) -> Result<i64>;
    fn delivery(&self, d: Delivery) -> Result<DeliveryOutcome>;
    fn session_uncertain(&self) -> Result<()>;
    fn transfer_in_progress(&self, source: Link, active: bool);
    /// The FTP receiver accepted a connection on this Mac's address `local` (P68: the address the
    /// camera uploads to).
    fn connection_accepted(&self, _local: std::net::IpAddr) {}
    /// CR19 NR5: the camera reported no exposure for this capture within its bound. Every sink that
    /// delegates to another must forward it (the default does nothing).
    fn capture_not_taken(&self, _capture_id: &CaptureId) {}
}
pub trait ArrivalSource: Send + Sync {
    fn via(&self) -> Link;
    fn transfer_in_progress(&self) -> bool;
}
pub trait ArrivalFollow: Send + Sync {
    fn photo_arrived(&self, session_id: i64, raw: &str, folder: &Path);
    /// A16: the part of `photo_arrived` that must happen before the photo's first preview render
    /// can leave (its style eligibility, the wait for Capture One to list it). Cheap, no editor
    /// call; a follower that defers `photo_arrived` runs this at once.
    fn arrival_noted(&self, _raw: &str) {}
    /// A16: a session switch reached Capture One. Never blocks the switch: the follow-up work
    /// (the opened session's previews) runs on the background loop.
    fn collection_switched(&self) -> Result<()>;
}
/// The names the FTP receiver lists (MC-32 R-I24): `(camera_filename, size, completed_at)` of the
/// files completed since `since` (UTC ms). The capture ledger implements it (P44; defined by P43 in
/// `psm_infra::ftp`, which re-exports it).
pub trait CompletedNames: Send + Sync {
    fn completed_names_since(&self, since: i64) -> Vec<(String, u64, i64)>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameOutcome {
    Moved,
    /// The destination exists; nothing was moved or replaced.
    Exists,
}
/// The file operations of the capture ledger (10E MC-33 R-I27): a rename that never replaces
/// an existing file, and nothing that deletes.
pub trait DeliveryFs: Send + Sync {
    fn rename_exclusive(&self, from: &Path, to: &Path) -> Result<RenameOutcome>;
    fn create_dir_all(&self, dir: &Path) -> Result<()>;
    fn file_size(&self, path: &Path) -> Result<u64>;
}
