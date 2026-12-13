use crate::domain::tape::{TapeCapabilities, TapeEvent};
use std::sync::Arc;

pub type TapeSink = Arc<dyn Fn(TapeEvent) + Send + Sync>;

pub trait TapePort: Send + Sync {
    fn start(&self, sink: TapeSink);
    fn use_device(&self, device_id: Option<String>);
    fn scan(&self, on: bool);
    fn reconnect(&self);
    fn capabilities(&self) -> TapeCapabilities;
}
