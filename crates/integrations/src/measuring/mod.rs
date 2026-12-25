//! One run holder outside `App`: every action resolves the current handles, including after a
//! settings rebuild. Adapter callbacks and app events only enqueue; the pump owns the run lock.
#[cfg(debug_assertions)]
pub mod dev_tape;
pub mod no_tape;
pub mod properties;
pub mod reconnect;
pub mod reekon;

use properties::PropertiesView;

use crate::{AppHandles, phone::server::HandlesFn, session_actions};
use psm_core::{
    Result,
    domain::{
        measuring::{MeasuringSnapshot, SequenceFrom, SequencePage, View},
        tape::{
            ReadingOrigin, Received, TapeCandidate, TapeEvent, TapeSettings, TapeState, TapeStatus,
        },
    },
    events::AppEvent,
    ports::{
        activity::{ActivitySignal, ActivitySource},
        clock::Clock,
        events::EventSink,
        system::SleepInhibitor,
        tape::TapePort,
    },
    services::{
        measuring::{MeasureCtx, MeasuringService},
        tape::TapeService,
    },
};
use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, RwLock, Weak},
    time::Duration,
};

/// The idle-sleep assertion's reason while a measuring run is open (10I §Corrections 15, AW).
pub const SLEEP_REASON: &str = "Measuring with the tape";

/// `manual`'s inhibitor: holds nothing (tests bind a fake; `start` binds IOKit's).
struct NoSleepInhibitor;
impl SleepInhibitor for NoSleepInhibitor {
    fn hold(&self, _reason: &str) -> Result<()> {
        Ok(())
    }
    fn release(&self) {}
}

enum Input {
    Tape(TapeEvent, Received),
    App(AppEvent),
}
struct Queue {
    items: Mutex<VecDeque<Input>>,
    wake: Condvar,
}
impl Queue {
    fn push(&self, item: Input) {
        self.items.lock().unwrap().push_back(item);
        self.wake.notify_one();
    }
    fn pop(&self) -> Option<Input> {
        self.items.lock().unwrap().pop_front()
    }
}
struct Observer(Arc<Queue>);
impl EventSink for Observer {
    fn emit(&self, event: AppEvent) {
        if matches!(
            event,
            AppEvent::SessionChanged { .. }
                | AppEvent::ItemValuesChanged { .. }
                | AppEvent::ResearchChanged { .. }
                | AppEvent::ActiveSessionChanged { .. }
                | AppEvent::IllustrationsChanged { .. }
                | AppEvent::GuideExampleChanged { .. }
                | AppEvent::GuideSaved { .. }
        ) {
            self.0.push(Input::App(event));
        }
    }
}
struct Holder {
    tape: TapeService,
    run: MeasuringService,
    last_health: Option<Arc<psm_core::services::health::HealthService>>,
    last_events: Option<Arc<crate::EventHub>>,
    /// AW: whether the port was last told that a run is open.
    attending: bool,
}

pub struct MeasuringRuntime {
    port: Arc<dyn TapePort>,
    handles: HandlesFn,
    clock: Arc<dyn Clock>,
    queue: Arc<Queue>,
    holder: Mutex<Holder>,
    /// AW: held while a run is open; `set_sleep_inhibitor` is the test seam.
    sleep: RwLock<Arc<dyn SleepInhibitor>>,
}

impl MeasuringRuntime {
    pub fn manual(port: Arc<dyn TapePort>, handles: HandlesFn, clock: Arc<dyn Clock>) -> Arc<Self> {
        let queue = Arc::new(Queue {
            items: Mutex::new(VecDeque::new()),
            wake: Condvar::new(),
        });
        let stamped = queue.clone();
        let timer = clock.clone();
        port.start(Arc::new(move |event| {
            stamped.push(Input::Tape(
                event,
                Received {
                    mono: timer.mono(),
                    wall_ms: timer.now_ms(),
                },
            ))
        }));
        let runtime = Arc::new(Self {
            port,
            handles,
            clock: clock.clone(),
            queue: queue.clone(),
            holder: Mutex::new(Holder {
                tape: TapeService::new(),
                run: MeasuringService::new(clock.now_ms()),
                last_health: None,
                last_events: None,
                attending: false,
            }),
            sleep: RwLock::new(Arc::new(NoSleepInhibitor)),
        });
        if let Ok(h) = (runtime.handles)() {
            runtime.follow_events(&h, &mut runtime.holder.lock().unwrap());
        }
        runtime
    }
    pub fn start(port: Arc<dyn TapePort>, handles: HandlesFn, clock: Arc<dyn Clock>) -> Arc<Self> {
        let runtime = Self::manual(port, handles, clock);
        runtime.set_sleep_inhibitor(Arc::new(psm_infra::sleep::IokitSleepInhibitor::default()));
        let weak: Weak<Self> = Arc::downgrade(&runtime);
        std::thread::Builder::new()
            .name("psm-measuring".into())
            .spawn(move || {
                while let Some(runtime) = weak.upgrade() {
                    let _ = runtime.pump();
                    let _ = runtime.wake();
                    let deadline = runtime.holder.lock().ok().and_then(|h| {
                        [h.tape.next_deadline(), h.run.next_deadline()]
                            .into_iter()
                            .flatten()
                            .min()
                    });
                    let timeout = deadline
                        .map(|end| {
                            end.saturating_duration_since(runtime.clock.mono())
                                .min(Duration::from_secs(1))
                        })
                        .unwrap_or(Duration::from_secs(1));
                    let lock = runtime.queue.items.lock().unwrap();
                    if lock.is_empty() {
                        let _ = runtime.queue.wake.wait_timeout(lock, timeout);
                    }
                }
            })
            .expect("measuring worker");
        runtime
    }

    /// Test seam (as `CameraRuntime::set_sleep_inhibitor`): set before the first run opens.
    pub fn set_sleep_inhibitor(&self, sleep: Arc<dyn SleepInhibitor>) {
        *self.sleep.write().unwrap() = sleep;
    }

    /// AW (10I §Corrections 14–15): "a run is open" compared with what the port was last told;
    /// on a change the port attends or stops, and the Mac is held awake or released. A rearm
    /// (one run closes and the next opens in one action) changes nothing.
    fn follow_runs(&self, holder: &mut Holder) {
        let open = holder.run.run_id().is_some();
        if open == holder.attending {
            return;
        }
        holder.attending = open;
        self.port.attend(open);
        let sleep = self.sleep.read().unwrap().clone();
        if open {
            match sleep.hold(SLEEP_REASON) {
                Ok(()) => tracing::info!("measuring.sleep hold"),
                // L14: measuring goes on without the assertion.
                Err(error) => tracing::warn!("measuring.sleep hold error={error}"),
            }
        } else {
            sleep.release();
            tracing::info!("measuring.sleep release");
        }
    }

    fn with_ctx<T>(
        &self,
        holder: &mut Holder,
        f: impl FnOnce(&mut MeasuringService, &MeasureCtx<'_>) -> Result<T>,
    ) -> Result<T> {
        let h = (self.handles)()?;
        self.follow_events(&h, holder);
        let integration = h
            .settings
            .integration
            .as_ref()
            .and_then(|j| j.get("kind"))
            .and_then(|j| j.as_str());
        // MC-MT10: the same change notice the Mac form's write makes.
        let item_changed = |id| h.kept.item_changed(id);
        // MC-MT16: only an empty property field, or a missing item type, asks for Properties.
        let needs_properties = |session| properties::needs_properties(&h, session);
        let ctx = MeasureCtx {
            store: h.store.as_ref(),
            clock: self.clock.as_ref(),
            history: h.history.as_ref(),
            integration,
            item_changed: &item_changed,
            needs_properties: &needs_properties,
        };
        let before = holder.run.snapshot().rev;
        let answer = f(&mut holder.run, &ctx);
        self.follow_runs(holder);
        // Also after a refusal: a passed pause or a changed list may have moved the run first.
        for snapshot in holder.run.take_intermediate() {
            h.events.emit(AppEvent::MeasuringChanged {
                snapshot: Box::new(snapshot),
            });
        }
        if holder.run.snapshot().rev != before {
            h.events.emit(AppEvent::MeasuringChanged {
                snapshot: Box::new(holder.run.snapshot()),
            });
        }
        answer
    }

    fn health(&self, h: &AppHandles, holder: &mut Holder) {
        self.follow_events(h, holder);
        let new = holder
            .last_health
            .as_ref()
            .is_none_or(|old| !Arc::ptr_eq(old, &h.health));
        if new {
            holder.last_health = Some(h.health.clone());
        }
        if let TapeStatus::NeedsAction { .. } = holder.tape.state().status {
            h.health.set(
                "tape",
                format!("Measuring tape: {}", holder.tape.state().text),
            );
        } else {
            h.health.clear("tape");
        }
    }

    fn follow_events(&self, h: &AppHandles, holder: &mut Holder) {
        if holder
            .last_events
            .as_ref()
            .is_none_or(|old| !Arc::ptr_eq(old, &h.events))
        {
            h.events
                .observe_carried(Arc::new(Observer(self.queue.clone())));
            holder.last_events = Some(h.events.clone());
        }
    }

    /// Process every queued tape event and app event in arrival order under the one run lock.
    /// An input that fails is logged and the rest still run; the first error is returned.
    pub fn pump(&self) -> Result<()> {
        let mut first = Ok(());
        while let Some(input) = self.queue.pop() {
            let mut holder = self.holder.lock().unwrap();
            if let Err(error) = self.handle(&mut holder, input) {
                tracing::warn!("measuring.pump error={}", error.code());
                if first.is_ok() {
                    first = Err(error);
                }
            }
        }
        first
    }

    fn handle(&self, holder: &mut Holder, input: Input) -> Result<()> {
        match input {
            Input::Tape(event, received) => {
                let outcome = holder.tape.handle(event, received);
                let mut result = Ok(());
                // MT1A (MC-MG9 §1 (d)): a live press is the photographer at work, whether the
                // run uses it or not; stored readings, repeats and malformed items are not.
                if outcome
                    .reading
                    .as_ref()
                    .is_some_and(|r| r.origin == ReadingOrigin::Live)
                {
                    (self.handles)()?.work.signal(ActivitySource::TapePress);
                }
                if let Some(reading) = outcome.reading {
                    result = self.with_ctx(holder, |run, ctx| run.reading(ctx, reading).map(drop));
                }
                if outcome.negative {
                    result =
                        result.and(self.with_ctx(holder, |run, ctx| run.negative(ctx).map(drop)));
                }
                let h = (self.handles)()?;
                if outcome.state_changed {
                    h.events.emit(AppEvent::TapeChanged {
                        state: holder.tape.state(),
                    });
                }
                if outcome.candidates_changed {
                    h.events.emit(AppEvent::TapeCandidatesChanged {
                        candidates: holder.tape.candidates(),
                    });
                }
                self.health(&h, holder);
                result?;
            }
            // DS11 (MC-MT18): the research and the writer announce their values as `ResearchChanged`.
            Input::App(
                AppEvent::SessionChanged { session_id } | AppEvent::ResearchChanged { session_id },
            ) => {
                self.with_ctx(holder, |run, ctx| run.session_changed(ctx, session_id))?;
            }
            // Every other value written: the product form, a decision, the shop's read, the type.
            Input::App(AppEvent::ItemValuesChanged { item_id }) => {
                self.with_ctx(holder, |run, ctx| run.item_changed(ctx, item_id))?;
            }
            Input::App(AppEvent::ActiveSessionChanged { session_id }) => {
                self.with_ctx(holder, |run, ctx| run.active_changed(ctx, session_id))?;
            }
            Input::App(AppEvent::IllustrationsChanged { session_id }) => {
                self.with_ctx(holder, |run, ctx| {
                    run.drawings_changed(ctx, Some(session_id)).map(drop)
                })?;
            }
            Input::App(AppEvent::GuideExampleChanged { .. } | AppEvent::GuideSaved { .. }) => {
                self.with_ctx(holder, |run, ctx| run.drawings_changed(ctx, None).map(drop))?;
            }
            Input::App(_) => {}
        }
        Ok(())
    }
    pub fn wake(&self) -> Result<()> {
        let mut holder = self.holder.lock().unwrap();
        if holder.tape.advance(self.clock.mono()) {
            let h = (self.handles)()?;
            h.events.emit(AppEvent::TapeChanged {
                state: holder.tape.state(),
            });
        }
        // Only a passed deadline moves the run (the pause); otherwise nothing is read.
        let now = self.clock.mono();
        if holder.run.next_deadline().is_some_and(|until| until <= now) {
            self.with_ctx(&mut holder, |run, ctx| run.advance(ctx, now))?;
        }
        self.follow_runs(&mut holder);
        let h = (self.handles)()?;
        self.health(&h, &mut holder);
        Ok(())
    }
    pub fn open(&self, view: View, session: i64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.attach(ctx, view, session))
    }
    /// 10I MC-MT15: the page and the run of New session's sequence (`session_actions::sequence_begin`
    /// has made the session active and read the shop first).
    pub fn begin(
        &self,
        view: View,
        session: i64,
        from: SequenceFrom,
    ) -> Result<(SequencePage, MeasuringSnapshot)> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.begin(ctx, view, session, from))
    }
    pub fn leave(&self, view: View, run_id: u64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.detach(ctx, view, run_id))
    }
    pub fn window_loaded(&self) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.forget_mac_view(ctx))
    }
    pub fn continue_to_dimensions(&self, id: u64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.continue_to_dimensions(ctx, id))
    }
    pub fn back_to_properties(&self, id: u64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.back_to_properties(ctx, id))
    }
    /// A step is named by its attribute key (DS11, 10I MC-MT17); one not listed is `step_gone`.
    pub fn choose(&self, id: u64, key: &str, entry: Option<u32>) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.choose(ctx, id, key, entry))
    }
    pub fn type_value(
        &self,
        id: u64,
        key: &str,
        entry: Option<u32>,
        text: &str,
    ) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.type_value(ctx, id, key, entry, text))
    }
    pub fn answer_count(&self, id: u64, key: &str, count: i64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.answer_count(ctx, id, key, count))
    }
    pub fn done(&self, id: u64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.done(ctx, id))
    }
    /// MTC2 (10I §Corrections 8): Start over, one history step.
    pub fn start_over(&self, id: u64) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.start_over(ctx, id))
    }
    pub fn snapshot(&self) -> MeasuringSnapshot {
        self.holder.lock().unwrap().run.snapshot()
    }
    pub fn tape_state(&self) -> TapeState {
        self.holder.lock().unwrap().tape.state()
    }
    pub fn candidates(&self) -> Vec<TapeCandidate> {
        self.holder.lock().unwrap().tape.candidates()
    }
    pub fn use_device(&self, settings: TapeSettings) -> Result<TapeState> {
        {
            let mut holder = self.holder.lock().unwrap();
            let before = holder.tape.state();
            holder.tape.set_chosen(&settings);
            let h = (self.handles)()?;
            if holder.tape.state() != before {
                h.events.emit(AppEvent::TapeChanged {
                    state: holder.tape.state(),
                });
            }
            self.health(&h, &mut holder);
        }
        self.port.use_device(settings.device_id.clone());
        self.pump()?;
        Ok(self.tape_state())
    }
    pub fn scan(&self, on: bool) {
        self.port.scan(on);
    }
    pub fn reconnect(&self) {
        self.port.reconnect();
    }
    pub fn phone_sockets(&self, pairing: i64, open: bool) -> Result<MeasuringSnapshot> {
        let mut h = self.holder.lock().unwrap();
        self.with_ctx(&mut h, |run, ctx| run.phone_sockets(ctx, pairing, open))
    }
    pub fn properties(&self, session_id: i64) -> Result<PropertiesView> {
        properties::fields(&(self.handles)()?, session_id)
    }
    pub fn field_set(
        &self,
        run_id: u64,
        key: &str,
        value: Option<serde_json::Value>,
    ) -> Result<PropertiesView> {
        let mut holder = self.holder.lock().unwrap();
        let session = holder.run.session_id_for(run_id)?;
        let view = properties::set(&(self.handles)()?, session, key, value)?;
        self.with_ctx(&mut holder, |run, ctx| run.session_changed(ctx, session))?;
        Ok(view)
    }
    pub fn item_type_set(&self, run_id: u64, item_type: &str) -> Result<PropertiesView> {
        let mut holder = self.holder.lock().unwrap();
        let session = holder.run.session_id_for(run_id)?;
        let h = (self.handles)()?;
        let item =
            session_actions::item_of(&h, session)?.ok_or(psm_core::Error::NothingToMeasure)?;
        session_actions::set_type(&h, item, item_type)?;
        self.with_ctx(&mut holder, |run, ctx| run.session_changed(ctx, session))?;
        properties::fields(&h, session)
    }
}

/// Which tape port `run()` binds (MC-MT14, master plan §4.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortKind {
    /// The development tape: a debug build with `PSM_DEV_TAPE=1`.
    Dev,
    /// The REEKON adapter (lazy: no Bluetooth until a tape is chosen or Settings › Tape scans).
    Reekon,
}
/// `run()`'s choice: a release build never binds the development tape.
pub fn port_kind(debug_build: bool, psm_dev_tape: Option<&str>) -> PortKind {
    if debug_build && psm_dev_tape == Some("1") {
        PortKind::Dev
    } else {
        PortKind::Reekon
    }
}
/// The binding `run()` uses (MT5 L16): the REEKON adapter on `factory` with its worker thread,
/// or (debug builds) the development tape.
pub fn bind_port(
    kind: PortKind,
    factory: reekon::adapter::LinkFactory,
    clock: Arc<dyn Clock>,
) -> Arc<dyn TapePort> {
    match kind {
        #[cfg(debug_assertions)]
        PortKind::Dev => Arc::new(dev_tape::DevTape::default()),
        #[cfg(not(debug_assertions))]
        PortKind::Dev => reekon::adapter::ReekonTape::started(factory, clock),
        PortKind::Reekon => reekon::adapter::ReekonTape::started(factory, clock),
    }
}

/// Tell the port about a saved choice once when the application starts.
pub fn startup(runtime: &MeasuringRuntime, settings: TapeSettings) -> Result<()> {
    if settings.device_id.is_some() {
        runtime.use_device(settings)?;
    }
    Ok(())
}
