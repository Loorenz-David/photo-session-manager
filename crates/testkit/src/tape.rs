//! Fake tape driven through the production tape service. The measuring run joins this harness in U2.
use crate::{TestApp, clock::ManualClock, fake_tape::FakeTape};
use psm_core::{
    domain::tape::{Received, TapeEvent, TapeReading, TapeState},
    ports::{clock::Clock, tape::TapePort},
    services::tape::TapeService,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub const DEVICE: &str = "a1b2c3d4e5f60708";

pub struct TestTape {
    pub fake: Arc<FakeTape>,
    pub service: TapeService,
    clock: Arc<ManualClock>,
    queue: Arc<Mutex<VecDeque<(TapeEvent, Received)>>>,
    readings: Vec<TapeReading>,
}

impl TestTape {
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
        Self {
            fake,
            service: TapeService::new(),
            clock: a.clock.clone(),
            queue,
            readings: Vec::new(),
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
    }
    pub fn wake(&mut self) {
        self.service.advance(self.clock.mono());
    }
    pub fn press(&mut self, uuid: u32, length_um: i64) {
        self.fake.item(DEVICE, uuid, length_um);
        self.pump();
    }
    pub fn readings(&self) -> &[TapeReading] {
        &self.readings
    }
    pub fn state(&self) -> TapeState {
        self.service.state()
    }
}
