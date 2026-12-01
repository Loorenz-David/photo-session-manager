//! LO (CR18, book 11 "Updating to a new version" decision 2; M39 read with D29): before a camera
//! runtime starts its first helper, a helper of an earlier run on this data folder is ended, and
//! nothing else ever is.
use psm_infra::{
    paths::AppPaths,
    process_end::{self, Ended},
};
use std::path::Path;

/// LO1. The pids of a `ps -axww -o pid=,ppid=,args=` listing whose argument line begins with
/// `<data_root>/camera/sony/`, then one path segment (any version folder, `.old-…` included), then
/// `/camera-sidecar`, then the end of the line or a space; `own_pid` is never picked. The match is
/// on the path the process was started by, never on a name alone.
pub fn pick(listing: &str, data_root: &Path, own_pid: u32) -> Vec<u32> {
    let prefix = format!("{}/", data_root.join("camera").join("sony").display());
    listing
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim_start().split_once(char::is_whitespace)?;
            let (_ppid, args) = rest.trim_start().split_once(char::is_whitespace)?;
            let pid = pid.parse::<u32>().ok()?;
            let after = args.trim_start().strip_prefix(prefix.as_str())?;
            let (segment, program) = after.split_once('/')?;
            let tail = program.strip_prefix("camera-sidecar")?;
            (!segment.is_empty()
                && (tail.is_empty() || tail.starts_with(' '))
                && pid != own_pid
                && pid != 0)
                .then_some(pid)
        })
        .collect()
}

/// LO1–LO2: one listing; each leftover is asked to end (SIGTERM), then killed (SIGKILL) 1 s later
/// if still there; a line per leftover (`camera.leftover ended pid=<pid> signal=<term|kill>` or
/// `camera.leftover stuck pid=<pid>`, after which the start goes on). No line when there is none.
pub fn end_leftovers(paths: &AppPaths) {
    let listing = match process_end::listing() {
        Ok(listing) => listing,
        Err(error) => {
            tracing::warn!(target: "psm::camera", "camera.leftover not_checked error={error}");
            return;
        }
    };
    for pid in pick(&listing, &paths.root, std::process::id()) {
        match process_end::end(pid) {
            Ended::Term => {
                tracing::info!(target: "psm::camera", "camera.leftover ended pid={pid} signal=term")
            }
            Ended::Kill => {
                tracing::info!(target: "psm::camera", "camera.leftover ended pid={pid} signal=kill")
            }
            Ended::Stuck => {
                tracing::warn!(target: "psm::camera", "camera.leftover stuck pid={pid}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::pick;
    use std::path::Path;

    const ROOT: &str = "/Users/x/Library/Application Support/com.loorenz.sessionmanager";

    #[test]
    fn picks_our_helpers_of_any_version_folder_by_their_start_path() {
        let listing = format!(
            "  101     1 {ROOT}/camera/sony/2.02.00/camera-sidecar auto --save-dir /x\n\
             \x20 102     1 {ROOT}/camera/sony/.old-1/camera-sidecar\n\
             \x20 103     1 {ROOT}/camera/sony/2.02.00/camera-sidecar\n"
        );
        assert_eq!(pick(&listing, Path::new(ROOT), 999), vec![101, 102, 103]);
    }

    #[test]
    fn never_picks_another_folder_another_program_a_name_or_itself() {
        let listing = format!(
            "  201     1 {ROOT}-other/camera/sony/2.02.00/camera-sidecar auto\n\
             \x20 202     1 {ROOT}/camera/sony/2.02.00/camera-sidecar-tool\n\
             \x20 203     1 camera-sidecar auto\n\
             \x20 204     1 /Applications/Session Manager.app/Contents/MacOS/camera-sidecar auto\n\
             \x20 205     1 {ROOT}/camera/sony/camera-sidecar\n\
             \x20 206     1 {ROOT}/camera/sony/a/b/camera-sidecar\n\
             \x20 207     1 /bin/zsh {ROOT}/camera/sony/2.02.00/camera-sidecar\n\
             \x20 999     1 {ROOT}/camera/sony/2.02.00/camera-sidecar\n\
             \x20 208     1 /Applications/Capture One.app/Contents/MacOS/Capture One\n"
        );
        assert!(pick(&listing, Path::new(ROOT), 999).is_empty());
    }
}
