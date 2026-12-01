//! LO2 (CR18, book 11 decision 2): ending one process the caller picked, and the listing it picks
//! from. Kept apart from `processes` (read-only by design, M39): the only caller is the camera's
//! leftover check, which picks by the path a process was started by (`camera::leftovers::pick`).
use psm_core::{Error, Result};
use std::{
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// How `end` ended a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// Gone within 1 s of SIGTERM.
    Term,
    /// Gone within 1 s of SIGKILL (sent 1 s after SIGTERM).
    Kill,
    /// Still there 1 s after SIGKILL.
    Stuck,
}

/// LO1: every process with its parent and full argument line (`ps -axww -o pid=,ppid=,args=`).
pub fn listing() -> Result<String> {
    let output = Command::new("/bin/ps")
        .args(["-axww", "-o", "pid=,ppid=,args="])
        .output()
        .map_err(Error::Io)?;
    if !output.status.success() {
        return Err(Error::InvalidData(format!("ps exited {}", output.status)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn gone(pid: u32) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    let alive = unsafe { libc::kill(pid as libc::pid_t, 0) } == 0
        || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM);
    !alive
}

fn gone_within(pid: u32, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    loop {
        if gone(pid) {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// LO2: SIGTERM; still there 1 s later → SIGKILL; still there 1 s after that → `Stuck`.
pub fn end(pid: u32) -> Ended {
    if pid == 0 || pid > i32::MAX as u32 {
        return Ended::Stuck;
    }
    // SAFETY: plain signals to one positive pid the caller picked.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if gone_within(pid, Duration::from_secs(1)) {
        return Ended::Term;
    }
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    if gone_within(pid, Duration::from_secs(1)) {
        Ended::Kill
    } else {
        Ended::Stuck
    }
}
