//! MG3 (book 09D §6.1 card 3, MC-MG9 §2; master plan §4.3): the screen locking or the Mac going
//! to sleep makes the photographer idle at once. Two macOS observers, installed once per process
//! in the desktop setup: `com.apple.screenIsLocked` (the distributed notification centre) and
//! `NSWorkspaceWillSleepNotification` (the workspace's centre). Each only calls `on_idle`; the
//! work tracker's lane sends.

/// Installs both observers (they live as long as the process).
#[cfg(target_os = "macos")]
pub fn install(on_idle: impl Fn() + Send + Sync + 'static) {
    use block2::RcBlock;
    use objc2_app_kit::{NSWorkspace, NSWorkspaceWillSleepNotification};
    use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, NSString};
    use std::{ptr::NonNull, sync::Arc};

    let on_idle = Arc::new(on_idle);
    let locked = {
        let f = on_idle.clone();
        RcBlock::new(move |_: NonNull<NSNotification>| f())
    };
    let sleeping = RcBlock::new(move |_: NonNull<NSNotification>| on_idle());
    let screen_locked = NSString::from_str("com.apple.screenIsLocked");
    // SAFETY: the names are valid notification names, no object filter and no queue are given
    // (the block runs on the posting thread), and the blocks only call a `Send + Sync` closure.
    unsafe {
        let observer = NSDistributedNotificationCenter::defaultCenter()
            .addObserverForName_object_queue_usingBlock(Some(&screen_locked), None, None, &locked);
        // The observers are kept for the life of the process.
        std::mem::forget(observer);
        let observer = NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceWillSleepNotification),
                None,
                None,
                &sleeping,
            );
        std::mem::forget(observer);
    }
}

/// Elsewhere there is nothing to observe.
#[cfg(not(target_os = "macos"))]
pub fn install(_on_idle: impl Fn() + Send + Sync + 'static) {}
