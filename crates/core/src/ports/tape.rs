use crate::domain::tape::{TapeCapabilities, TapeEvent};
use std::sync::Arc;

pub type TapeSink = Arc<dyn Fn(TapeEvent) + Send + Sync>;

pub trait TapePort: Send + Sync {
    fn start(&self, sink: TapeSink);
    fn use_device(&self, device_id: Option<String>);
    fn scan(&self, on: bool);
    fn reconnect(&self);
    /// UCg (10I §Corrections 14): `true` while any measuring run is open, `false` when the last
    /// one closes. The REEKON adapter then attends (master plan uc_review §5 AT); other ports
    /// ignore it.
    fn attend(&self, on: bool);
    fn capabilities(&self) -> TapeCapabilities;
}
