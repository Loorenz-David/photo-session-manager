//! `TestDevelop` (master plan §4.9): drives the develop lane by `pump()` and stands in for the
//! `develop_native` handler's two ends until NE4 gives them their real bodies: a per-photo
//! render spec the test sets (read when a row starts) and the delivered pixels.
use psm_core::{
    Error, Result,
    domain::develop::{Finished, RenderSpec},
    ports::develop::DevelopLane,
};
use psm_integrations::develop::{DevelopRuntime, jobs::DevelopJobHooks};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

type Specs = Arc<Mutex<HashMap<i64, RenderSpec>>>;
type Delivered = Arc<Mutex<Vec<(i64, Finished)>>>;

pub struct TestDevelop {
    pub runtime: Arc<DevelopRuntime>,
    specs: Specs,
    delivered: Delivered,
}

impl TestDevelop {
    pub fn new(runtime: Arc<DevelopRuntime>) -> Self {
        Self::install(runtime, Specs::default(), Delivered::default())
    }

    fn install(runtime: Arc<DevelopRuntime>, specs: Specs, delivered: Delivered) -> Self {
        let source_specs = specs.clone();
        let sink_delivered = delivered.clone();
        runtime.set_develop_job_hooks(DevelopJobHooks {
            source: Arc::new(move |photo_id| {
                source_specs
                    .lock()
                    .unwrap()
                    .get(&photo_id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(format!("render spec of photo {photo_id}")))
            }),
            sink: Arc::new(move |photo_id, finished| {
                sink_delivered.lock().unwrap().push((photo_id, finished));
                Ok(())
            }),
        });
        Self {
            runtime,
            specs,
            delivered,
        }
    }

    /// The same specs and deliveries on a restarted app's runtime.
    pub fn rebind(&self, runtime: Arc<DevelopRuntime>) -> Self {
        Self::install(runtime, self.specs.clone(), self.delivered.clone())
    }

    /// The photo's state a `develop_native` row reads when it starts.
    pub fn set_spec(&self, photo_id: i64, spec: RenderSpec) {
        self.specs.lock().unwrap().insert(photo_id, spec);
    }

    /// What `develop_native` rows delivered, in order.
    pub fn delivered(&self) -> Vec<(i64, Finished)> {
        self.delivered.lock().unwrap().clone()
    }

    /// Serves one request; `false` when nothing was waiting.
    pub fn pump(&self) -> Result<bool> {
        self.runtime.pump()
    }

    /// Serves until nothing is waiting.
    pub fn drain(&self) -> Result<()> {
        while self.pump()? {}
        Ok(())
    }
}
