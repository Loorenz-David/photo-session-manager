use crate::{
    Result,
    mechanisms::hook_payload::HookEvent,
    services::{arrival::ArrivalService, previews::PreviewService},
};
use std::sync::Arc;

pub trait EditingEvents: Send + Sync {
    fn processing_done(&self, job: &str, raw: &str, outputs: &[String]) -> Result<()>;
    fn variant_adjusted(&self, variant_id: &str, raw: &str) -> Result<()>;
}

impl EditingEvents for PreviewService {
    fn processing_done(&self, job: &str, raw: &str, outputs: &[String]) -> Result<()> {
        self.on_processing_done(job, raw, outputs)
    }
    fn variant_adjusted(&self, variant_id: &str, raw: &str) -> Result<()> {
        self.on_variant_adjusted(variant_id, raw)
    }
}

/// NE20 (MC-ND14 §5, plan Task 4): asked at each event whether Capture One is in the app's path.
pub type EditingNeeded = Arc<dyn Fn() -> bool + Send + Sync>;

pub struct EditingEventsDispatcher {
    pub arrival: Arc<ArrivalService>,
    pub handler: Arc<dyn EditingEvents>,
    /// NE20: while it answers no, the provider's events are ignored (`None`: always handled).
    pub needed: Option<EditingNeeded>,
}
impl EditingEventsDispatcher {
    pub fn dispatch(&self, event: &HookEvent) -> Result<()> {
        if self.needed.as_ref().is_some_and(|needed| !needed()) {
            tracing::info!(target: "psm::develop", "editing.event_ignored reason=not_needed");
            return Ok(());
        }
        match event {
            HookEvent::CaptureDone { .. } => self.arrival.on_hook_paths(&event.candidates()),
            HookEvent::ProcessingDone { job, raw, outputs } => {
                self.handler.processing_done(job, raw, outputs)
            }
            HookEvent::VariantAdjusted { variant_id, raw } => {
                self.handler.variant_adjusted(variant_id, raw)
            }
        }
    }
}
