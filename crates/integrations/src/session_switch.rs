//! DF2 (CR12; `master_plan_corrections.md` §5): opening and leaving a session. With a camera that
//! does not shoot through Capture One (A16: `claim_target` stores the filing target), the call
//! returns once the target is stored — the active session changed, `ActiveSessionChanged` emitted,
//! photos filed there from that moment — and the Capture One part (`activate` / `deactivate` with
//! the target claimed) runs on its own thread through `CAPTURE_TARGET_ORDER.run` (tickets in request
//! order; a newer request skips an older one not yet started: A10, unchanged). With a tethered
//! camera (Capture One's folder is where photos land) the call still waits. A Capture One failure
//! reaches the person as before, through the health item `editor_not_following`.
use psm_core::{
    Result,
    services::sessions::{CAPTURE_TARGET_ORDER, Claim, SessionsService},
};

use crate::AppHandles;

/// `session_activate`: the session `session_id` becomes the active one.
pub fn open(h: &AppHandles, session_id: i64) -> Result<()> {
    switch(h, Some(session_id))
}

/// `session_deactivate`: back to the list (photos filed to Unassigned).
pub fn leave(h: &AppHandles) -> Result<()> {
    switch(h, None)
}

/// The sessions service the commands built (MC-H3.4: opening reads the item's remote state).
fn service(h: &AppHandles, opening: bool) -> SessionsService<'_> {
    let service = SessionsService::new(h.store.as_ref(), h.clock.as_ref())
        .with_editing(h.editing.as_ref(), h.health.as_ref(), &h.provision)
        // NE20 (plan A7): native sessions and a Capture One out of the path skip the editor.
        .with_develop(h.develop_service.as_ref())
        .with_camera(h.camera.as_ref())
        .with_follow(h.follow.as_ref())
        .with_events(h.events.as_ref());
    if opening {
        service.with_remote(h.remote.as_ref())
    } else {
        service
    }
}

fn switch(h: &AppHandles, id: Option<i64>) -> Result<()> {
    // A10: switches apply in the order they were asked for (the ticket is taken now).
    let ticket = CAPTURE_TARGET_ORDER.ticket();
    // A16: photos are filed to this session (or Unassigned) from now on, whatever Capture One does.
    let claim = CAPTURE_TARGET_ORDER.claim(ticket, || service(h, id.is_some()).claim_target(id))?;
    if claim == Claim::Overtaken {
        return Ok(());
    }
    let claimed = claim == Claim::Claimed;
    let request = match id {
        Some(id) => format!("open session {id}"),
        None => "leave session".to_owned(),
    };
    let capture_one = move |h: &AppHandles| {
        CAPTURE_TARGET_ORDER.run(ticket, &request, || {
            let service = service(h, id.is_some()).with_target_claimed(claimed);
            match id {
                Some(id) => service.activate(id),
                None => service.deactivate(),
            }
        })
    };
    if !claimed {
        return capture_one(h);
    }
    let handles = h.clone();
    std::thread::Builder::new()
        .name("capture-one-switch".into())
        .spawn(move || {
            if let Err(error) = capture_one(&handles) {
                tracing::warn!(target: "psm::capture_one", %error, "capture_one.switch_failed");
            }
        })
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
    Ok(())
}
