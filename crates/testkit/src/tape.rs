//! Fake tape driven through the production tape service. The measuring run joins this harness in U2.
use crate::{
    TestApp, fake_sleep::FakeSleepInhibitor, fake_tape::FakeTape, test_app::CollectingEventSink,
};
use psm_core::{
    domain::tape::{Received, TapeEvent, TapeReading, TapeState},
    ports::{clock::Clock, tape::TapePort},
    services::tape::TapeService,
};
use psm_integrations::measuring::MeasuringRuntime;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub const DEVICE: &str = "a1b2c3d4e5f60708";

pub struct TestTape {
    pub fake: Arc<FakeTape>,
    pub service: TapeService,
    pub runtime: Arc<MeasuringRuntime>,
    /// UCg (AW): the idle-sleep assertion the runtime holds while a run is open.
    pub sleep: Arc<FakeSleepInhibitor>,
    queue: Arc<Mutex<VecDeque<(TapeEvent, Received)>>>,
    readings: Vec<TapeReading>,
    events: Arc<CollectingEventSink>,
}

impl TestTape {
    /// Resolve the App on each action so a settings rebuild supplies its new handles.
    pub fn start_following(app: Arc<Mutex<TestApp>>) -> Self {
        let clock = app.lock().unwrap().clock.clone();
        let events = app.lock().unwrap().events.clone();
        let fake = Arc::new(FakeTape::default());
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let q = queue.clone();
        let stamp = clock.clone();
        fake.start(Arc::new(move |event| {
            q.lock().unwrap().push_back((
                event,
                Received {
                    mono: stamp.mono(),
                    wall_ms: stamp.now_ms(),
                },
            ));
        }));
        let following = app.clone();
        let runtime = MeasuringRuntime::manual(
            fake.clone(),
            Arc::new(move || {
                let mut handles = following.lock().unwrap().app.handles();
                if handles.settings.integration.is_none() {
                    handles.settings.integration = Some(serde_json::json!({"kind": "shopify"}));
                }
                Ok(handles)
            }),
            clock.clone(),
        );
        let sleep = Arc::new(FakeSleepInhibitor::default());
        runtime.set_sleep_inhibitor(sleep.clone());
        Self {
            fake,
            service: TapeService::new(),
            runtime,
            sleep,
            queue,
            readings: Vec::new(),
            events,
        }
    }

    pub fn start(a: &TestApp) -> Self {
        let fake = Arc::new(FakeTape::default());
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let q = queue.clone();
        let clock = a.clock.clone();
        fake.start(Arc::new(move |event| {
            q.lock().unwrap().push_back((
                event,
                Received {
                    mono: clock.mono(),
                    wall_ms: clock.now_ms(),
                },
            ));
        }));
        let mut handles = a.app.handles();
        if handles.settings.integration.is_none() {
            handles.settings.integration = Some(serde_json::json!({"kind": "shopify"}));
        }
        let runtime = MeasuringRuntime::manual(
            fake.clone(),
            Arc::new(move || Ok(handles.clone())),
            a.clock.clone(),
        );
        let sleep = Arc::new(FakeSleepInhibitor::default());
        runtime.set_sleep_inhibitor(sleep.clone());
        Self {
            fake,
            service: TapeService::new(),
            runtime,
            sleep,
            queue,
            readings: Vec::new(),
            events: a.events.clone(),
        }
    }
    pub fn pump(&mut self) {
        loop {
            let next = self.queue.lock().unwrap().pop_front();
            let Some((event, received)) = next else { break };
            if let Some(reading) = self.service.handle(event, received).reading {
                self.readings.push(reading);
            }
        }
        self.runtime.pump().unwrap();
    }
    /// Wakes the runtime only: the tape state the screens read is the runtime's (`tape_state`).
    pub fn wake(&mut self) {
        self.runtime.wake().unwrap();
    }
    pub fn press(&mut self, uuid: u32, length_um: i64) {
        self.fake.item(DEVICE, uuid, length_um);
        self.pump();
    }
    /// The readings the harness's own `TapeService` copy produced from the same events (the runtime
    /// does not expose readings); used by the reading rows only.
    pub fn readings(&self) -> &[TapeReading] {
        &self.readings
    }
    /// The runtime's tape state: what `tape_get` answers and `tape_changed` carries.
    pub fn state(&self) -> TapeState {
        self.runtime.tape_state()
    }
    pub fn events(&self) -> Vec<psm_core::events::AppEvent> {
        self.events.0.lock().unwrap().clone()
    }
}
