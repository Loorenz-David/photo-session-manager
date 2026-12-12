//! The owner's hardware check (MT5, M-MT5; probes P1–P9 of `evidence/reekon_t1m.md`): runs the
//! production `ReekonTape` and `TapeService` against the real tape and prints one line per event.
//! No run, no database writes. `--help` returns before any Bluetooth link is made.
use chrono::Local;
use psm_core::{
    domain::tape::{ReadingOrigin, Received, TapeEvent, TapeSettings, TapeStatus},
    ports::{
        clock::{Clock, SystemClock},
        tape::TapePort,
    },
    services::tape::TapeService,
};
use psm_infra::paths::AppPaths;
use psm_integrations::measuring::reekon::{
    adapter::ReekonTape,
    check::{self, Counts, ReportEvent},
};
use std::{
    collections::HashSet,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

const USAGE: &str = "Usage: psm-tape-check [--device <16 lowercase hex digits>] [--seconds <N, default 120>] [--request-memory] [--help]
  --device      the tape's id (default: the tape saved in the app's settings, else a 15 s scan)
  --seconds     how long to listen (at least 1)
  --request-memory  also ask the tape for its saved readings (the app does not, since D45)";

fn print_line(text: &str) {
    println!("{} {text}", Local::now().format("%H:%M:%S%.3f"));
}

/// The tape saved in the app's settings (`PSM_DATA_DIR` or the app's default data folder).
fn saved_device() -> Option<String> {
    let raw = std::fs::read(AppPaths::from_env_or_default().settings()).ok()?;
    serde_json::from_slice::<serde_json::Value>(&raw)
        .ok()?
        .get("tape")?
        .get("device_id")?
        .as_str()
        .map(str::to_string)
}

/// Scans 15 s and lists the tapes nearby; the only one is used.
fn choose(tape: &ReekonTape, rx: &mpsc::Receiver<(TapeEvent, Received)>) -> Result<String, String> {
    tape.scan(true);
    let until = Instant::now() + Duration::from_secs(15);
    let mut listed = HashSet::new();
    let mut ids = Vec::new();
    while Instant::now() < until {
        let Ok((TapeEvent::Candidate(c), _)) = rx.recv_timeout(Duration::from_millis(100)) else {
            continue;
        };
        let key = c.device_id.clone().unwrap_or_else(|| c.name.clone());
        if !listed.insert(key) {
            continue;
        }
        match &c.device_id {
            Some(id) => {
                print_line(&format!(
                    "candidate {id} \"{}\" {}",
                    c.name,
                    c.model.as_deref().unwrap_or("")
                ));
                ids.push(id.clone());
            }
            None => print_line(&format!(
                "candidate - \"{}\" keyboard mode: switch it to APP",
                c.name
            )),
        }
    }
    tape.scan(false);
    match ids.as_slice() {
        [only] => Ok(only.clone()),
        [] => Err("no tape found nearby: wake the tape with a press and rerun".into()),
        _ => Err("several tapes found: rerun with --device <id> from the list".into()),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let opts = check::parse_args(&words)?;
    let clock = Arc::new(SystemClock);
    let tape = if opts.request_memory {
        ReekonTape::with_memory_request(clock.clone())
    } else {
        ReekonTape::new(clock.clone())
    };
    let (tx, rx) = mpsc::channel::<(TapeEvent, Received)>();
    let stamp = clock.clone();
    // The sink stamps each event when the adapter emits it, as the app's runtime does (MC-MT4).
    tape.start(Arc::new(move |event| {
        let received = Received {
            mono: stamp.mono(),
            wall_ms: stamp.now_ms(),
        };
        let _ = tx.send((event, received));
    }));
    let device = match opts.device.or_else(saved_device) {
        Some(id) => id,
        None => choose(&tape, &rx)?,
    };
    listen(&tape, &rx, clock.as_ref(), &device, opts.seconds);
    Ok(())
}

fn listen(
    tape: &ReekonTape,
    rx: &mpsc::Receiver<(TapeEvent, Received)>,
    clock: &dyn Clock,
    device: &str,
    seconds: u64,
) {
    let mut service = TapeService::new();
    service.set_chosen(&TapeSettings {
        device_id: Some(device.into()),
        name: None,
    });
    tape.use_device(Some(device.into()));
    let mut counts = Counts::default();
    let mut printed_info = false;
    let mut shown = service.state().status;
    let mut away_since: Option<Instant> = None;
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        match tape.connection_info() {
            Some(info) if !printed_info => {
                print_line(&format!(
                    "tape {} \"{}\" firmware {} protocol {} mtu {} battery {} serial {:?}",
                    info.device_id,
                    info.name,
                    info.firmware,
                    info.protocol,
                    info.mtu,
                    info.battery.map_or("-".into(), |b| format!("{b}%")),
                    info.serial_raw
                ));
                printed_info = true;
            }
            None => printed_info = false,
            _ => {}
        }
        service.advance(clock.mono());
        if let Ok((event, received)) = rx.recv_timeout(Duration::from_millis(100)) {
            report(&mut service, event, received, &mut counts);
        }
        let state = service.state();
        if state.status != shown {
            shown = state.status;
            print_line(&check::line(ReportEvent::Status(&state.text)));
            if shown == TapeStatus::Reconnecting {
                counts.disconnects += 1;
                away_since = Some(Instant::now());
            }
            if shown == TapeStatus::Connected
                && let Some(since) = away_since.take()
            {
                counts.reconnects += 1;
                counts.longest_s = counts.longest_s.max(since.elapsed().as_secs_f64());
            }
        }
    }
    print_line(&check::summary(&counts));
}

/// One adapter event through the production tape service, printed as the plan's lines.
fn report(service: &mut TapeService, event: TapeEvent, received: Received, counts: &mut Counts) {
    let item_uuid = match &event {
        TapeEvent::Item(item) => Some(item.tape_uuid),
        _ => None,
    };
    if let TapeEvent::Malformed { detail } = &event {
        counts.malformed += 1;
        print_line(&check::line(ReportEvent::Malformed(detail)));
    }
    let outcome = service.handle(event, received);
    let Some(uuid) = item_uuid else {
        return;
    };
    match outcome.reading {
        Some(reading) => {
            let stored = reading.origin == ReadingOrigin::Stored;
            counts.readings += 1;
            if stored {
                counts.stored += 1;
            } else {
                counts.live += 1;
            }
            print_line(&check::line(ReportEvent::Reading {
                uuid,
                um: reading.length_um,
                stored,
            }));
        }
        None if outcome.negative => print_line(&format!("refused uuid={uuid:08x} (negative)")),
        None => {
            counts.repeats += 1;
            print_line(&check::line(ReportEvent::Repeat { uuid }));
        }
    }
}

fn main() {
    // Hardware check (2026-12-12): `PSM_TAPE_TRACE=1` prints the adapter's own log lines (each connect step,
    // the firmware, protocol and MTU it read) to stderr, to see which step a real tape stops at.
    if std::env::var_os("PSM_TAPE_TRACE").is_some() {
        let _ = tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .with_max_level(tracing::Level::DEBUG)
            .try_init();
    }
    if let Err(error) = run() {
        eprintln!("{error}");
        eprintln!("{USAGE}");
        std::process::exit(2);
    }
}
