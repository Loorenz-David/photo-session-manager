//! `TestDevelop` (master plan §4.9): drives the develop lane by `pump()`. Each App build installs
//! the real `develop_native` hooks (NE4 projection L8); a test of the lane alone (NE2) opts in to
//! a stand-in with [`TestDevelop::use_stand_in`]: a per-photo render spec the test sets (read
//! when a row starts) and the delivered pixels.
use psm_core::{
    Error, Result,
    domain::develop::{Finished, RenderSpec},
    ports::develop::DevelopLane,
    services::develop::ShadowStart,
};
use psm_integrations::develop::{DevelopRuntime, jobs::DevelopJobHooks};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

type Specs = Arc<Mutex<HashMap<i64, RenderSpec>>>;
type Delivered = Arc<Mutex<Vec<(i64, Finished)>>>;

pub struct TestDevelop {
    pub runtime: Arc<DevelopRuntime>,
    specs: Specs,
    delivered: Delivered,
    stand_in: AtomicBool,
}

impl TestDevelop {
    /// The runtime with the App's own hooks.
    pub fn new(runtime: Arc<DevelopRuntime>) -> Self {
        Self {
            runtime,
            specs: Specs::default(),
            delivered: Delivered::default(),
            stand_in: AtomicBool::new(false),
        }
    }

    /// Replaces the App's hooks by the stand-in (kept across restarts).
    pub fn use_stand_in(&self) {
        self.stand_in.store(true, Ordering::SeqCst);
        self.install();
    }

    fn install(&self) {
        let source_specs = self.specs.clone();
        let sink_delivered = self.delivered.clone();
        self.runtime.set_develop_job_hooks(DevelopJobHooks {
            source: Arc::new(move |photo_id| {
                source_specs
                    .lock()
                    .unwrap()
                    .get(&photo_id)
                    .cloned()
                    .map(|spec| ShadowStart::Render {
                        spec: Box::new(spec),
                        generation: 0,
                    })
                    .ok_or_else(|| Error::NotFound(format!("render spec of photo {photo_id}")))
            }),
            sink: Arc::new(move |photo_id, _render_key, _generation, finished| {
                sink_delivered.lock().unwrap().push((photo_id, finished));
                Ok(())
            }),
            check: Arc::new(|| Ok(0)),
            refresh: Arc::new(|_| Ok(())),
        });
    }

    /// A restarted app's runtime; the stand-in is installed again when the test chose it.
    pub fn rebind(&self, runtime: Arc<DevelopRuntime>) -> Self {
        let next = Self {
            runtime,
            specs: self.specs.clone(),
            delivered: self.delivered.clone(),
            stand_in: AtomicBool::new(self.stand_in.load(Ordering::SeqCst)),
        };
        if next.stand_in.load(Ordering::SeqCst) {
            next.install();
        }
        next
    }

    /// The photo's state a `develop_native` row reads when it starts (stand-in only).
    pub fn set_spec(&self, photo_id: i64, spec: RenderSpec) {
        self.specs.lock().unwrap().insert(photo_id, spec);
    }

    /// What `develop_native` rows delivered, in order (stand-in only).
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
