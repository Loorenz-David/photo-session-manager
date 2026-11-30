//! PH6 (`master_plan_live.md` §5): the session as the phone shows it — the active session's item,
//! its current shot, the template's shots in shooting order with the photo in each, the Main
//! photos without a container (extras) and the Condition photos. Read-only; the phone server
//! serializes it as is (H8: no rule lives in the handler).
use serde::Serialize;
use std::{
    hash::{Hash, Hasher},
    path::Path,
};

use crate::{
    Result,
    domain::{
        composition::{CompositionKind, CompositionState, Flip, Frame, Orientation, Rect, Shape},
        photo::{Classification, Photo},
        template::{FramePosition, Presets},
    },
    mechanisms::template::shot_ratio,
    ports::store::{Store, StoreTx},
    services::current_shot::{self, Current, CurrentShots, template_of},
};

/// `GET /api/phone/v1/session`: `session` is `null` when no session is active.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneSessionView {
    pub session: Option<PhoneSession>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneSession {
    pub id: i64,
    pub item: PhoneItem,
    pub templated: bool,
    /// `null` for an untemplated session.
    pub current: Option<PhoneCurrent>,
    pub shots: Vec<PhoneShot>,
    pub extras: Vec<PhoneImage>,
    pub condition: Vec<PhoneImage>,
    pub counts: PhoneCounts,
    /// PH6b: the reported shutters whose photo does not exist yet and that no shot shows.
    pub incoming: PhoneIncoming,
    /// PH6c: the `default_shape` setting (what the phone's Reset frames with).
    pub default_shape: Shape,
    /// CR8 RU7: the display name of the property rule in use; `null` for the type's template or
    /// an untemplated session.
    pub rule: Option<String>,
}

/// PH6b: the exposures on the way (CS4a) that will join a group rather than fill a shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct PhoneIncoming {
    /// Untemplated session: they become Main at the end of the list (P66).
    pub extras: u32,
    /// Templated session, bound to no container: they become Condition (10G §4 rule 4).
    pub condition: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneItem {
    /// The item's title.
    pub name: String,
    pub sku: String,
    /// The item's barcode (owner card 1, 2026-11-26).
    pub article_number: Option<String>,
    /// CR8 RU7: the item's type, `""` for Unassigned.
    pub item_type: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PhoneCurrent {
    Shot { container_id: i64 },
    Free,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneShot {
    pub container_id: i64,
    pub final_no: i64,
    pub shoot_no: i64,
    /// The container's name, or "Container <final_no>".
    pub name: String,
    pub ratio: Option<f64>,
    pub split: bool,
    pub zoom: u8,
    /// CR7 FP4: where the zoomed crop sits (% of the room the zoom leaves), `{"x", "y"}`.
    pub frame_position: FramePosition,
    /// Whether the container has an example image.
    pub example: bool,
    /// SY4: the example file's version (the phone's `&v=`), `null` without an example.
    pub example_version: Option<String>,
    pub photo: Option<PhoneImage>,
    /// PH6b: no photo yet, and a reported shutter on the way (CS4a) is bound to this container.
    pub incoming: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneImage {
    pub photo_id: i64,
    /// The photo's composition revision (the phone re-reads the preview when it changes).
    pub revision: i64,
    /// Version of the preview the route can serve; never contains a file path.
    pub preview: Option<String>,
    pub ratio: Option<f64>,
    /// PH6c: the stored composition, given only while the served preview is Capture One's
    /// full-frame preview (the frame MC-27 measures in).
    pub composition: Option<PhoneComposition>,
}

/// PH6c: a composition as the phone draws and edits it (core's serde spellings).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PhoneComposition {
    pub kind: CompositionKind,
    pub shape: Shape,
    pub orientation: Orientation,
    pub quarter_turns: u8,
    pub flip: Flip,
    pub straighten: f64,
    pub rect: Rect,
    pub frame: Frame,
    pub state: CompositionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PhoneCounts {
    pub main: i64,
    pub condition: i64,
}

/// An image's ratio: the shot ratio of its own composition (split, or its shape).
/// SY6: one file-system call per shown photo: the served file's `metadata` says both that it is
/// there (PH6a, PH6c) and when it changed (PH6a's token).
fn image(tx: &dyn StoreTx, photo: &Photo, default_shape: Shape) -> Result<PhoneImage> {
    let c = tx.composition(photo.id)?;
    let served = preview_file(photo);
    let metadata = served.and_then(|path| Path::new(path).metadata().ok());
    // PH6c: the served file is Capture One's adjusted preview and it is on disk.
    let full_frame = photo.adjusted_preview_path.is_some()
        && metadata.as_ref().is_some_and(std::fs::Metadata::is_file);
    Ok(PhoneImage {
        photo_id: photo.id,
        revision: c.revision,
        preview: served
            .zip(metadata.as_ref())
            .and_then(|(path, metadata)| preview_token(path, metadata)),
        ratio: shot_ratio(
            &Presets {
                split: c.kind == CompositionKind::Split,
                shape: Some(c.shape),
                zoom: 0,
                frame_position: FramePosition::CENTRE,
            },
            default_shape,
        ),
        composition: match (c.values(), c.frame()) {
            (Some(v), Some(frame)) if full_frame => Some(PhoneComposition {
                kind: v.kind,
                shape: v.shape,
                orientation: v.orientation,
                quarter_turns: v.quarter_turns,
                flip: v.flip,
                straighten: v.straighten,
                rect: v.rect,
                frame,
                state: c.state,
            }),
            _ => None,
        },
    })
}

/// PH6a: the token of a served file: a hash of its path and modification time (never a path).
fn preview_token(path: &str, metadata: &std::fs::Metadata) -> Option<String> {
    let modified = metadata.modified().ok()?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hash);
    modified.hash(&mut hash);
    Some(format!("{:016x}", hash.finish()))
}

/// PH6a: the token of the preview the route serves for `photo` now (`None`: no file to serve).
pub fn preview_version(photo: &Photo) -> Option<String> {
    let path = preview_file(photo)?;
    preview_token(path, &Path::new(path).metadata().ok()?)
}

/// SY4: the version of a container's example file. An example is written once under a new name
/// (`TemplatesService::copy_example`) and removed when replaced, so its path names its content.
pub fn example_version(template_id: i64, file: &str) -> String {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    template_id.hash(&mut hash);
    file.hash(&mut hash);
    format!("{:016x}", hash.finish())
}

/// PH6 for `session_id` (the active session; `None` → `{session: null}`). `now` is the time the
/// current shot is read at (reported shutters hold their containers for the FIFO window).
pub fn phone_view(
    store: &dyn Store,
    shots: &CurrentShots,
    default_shape: Shape,
    session_id: Option<i64>,
    now: i64,
) -> Result<PhoneSessionView> {
    let Some(session_id) = session_id else {
        return Ok(PhoneSessionView { session: None });
    };
    let session = store.session(session_id)?;
    let item = match session.session.item_id {
        Some(id) => {
            let item = store.item(id)?;
            PhoneItem {
                name: item.title,
                sku: item.sku,
                article_number: item.barcode.filter(|b| !b.trim().is_empty()),
                item_type: item.item_type,
            }
        }
        // Unassigned has no item.
        None => PhoneItem {
            name: "Unassigned".into(),
            sku: String::new(),
            article_number: None,
            item_type: String::new(),
        },
    };
    let current = shots.current(store, session_id, now)?;
    let mut view = None;
    store.transaction(&mut |tx| {
        let template = template_of(tx, session_id)?;
        let mut photos = tx.photos(session_id)?;
        photos.sort_by_key(|p| (p.position.unwrap_or(i64::MAX), p.id));
        let mut main = Vec::new();
        let mut condition = Vec::new();
        for p in photos {
            match p.classification {
                Classification::Main => {
                    let slot = tx.photo_place_row(p.id)?.and_then(|r| r.slot);
                    main.push((p, slot));
                }
                Classification::Condition => condition.push(p),
                _ => {}
            }
        }
        let counts = PhoneCounts {
            main: main.len() as i64,
            condition: condition.len() as i64,
        };
        let mut shot_list = Vec::new();
        let mut in_container = std::collections::HashSet::new();
        // PH6b: CS4a's "on the way" set, read once at `now`.
        let mut incoming = PhoneIncoming::default();
        let held = match &template {
            Some(template) => {
                let plan = current_shot::shot_plan(tx, session_id, now, template)?;
                incoming.condition = plan.held_free;
                plan.held
            }
            None => {
                incoming.extras = tx.hold_times(session_id, now)?.len() as u32;
                Default::default()
            }
        };
        if let Some(template) = &template {
            for id in current_shot::order(template) {
                let c = template
                    .containers
                    .iter()
                    .find(|c| c.id == id)
                    .expect("ordered container");
                let photo = main
                    .iter()
                    .find(|(_, slot)| *slot == Some(c.final_no))
                    .map(|(p, _)| p);
                if let Some(p) = photo {
                    in_container.insert(p.id);
                }
                shot_list.push(PhoneShot {
                    container_id: c.id,
                    final_no: c.final_no,
                    shoot_no: c.shoot_no,
                    name: c
                        .name
                        .clone()
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| format!("Container {}", c.final_no)),
                    ratio: shot_ratio(&c.presets, default_shape),
                    split: c.presets.split,
                    zoom: c.presets.zoom,
                    frame_position: c.presets.frame_position,
                    example: c.example_file.is_some(),
                    example_version: c
                        .example_file
                        .as_deref()
                        .map(|file| example_version(template.id, file)),
                    photo: photo.map(|p| image(tx, p, default_shape)).transpose()?,
                    incoming: photo.is_none() && held.contains(&c.id),
                });
            }
        }
        let extras = main
            .iter()
            .filter(|(p, _)| !in_container.contains(&p.id))
            .map(|(p, _)| image(tx, p, default_shape))
            .collect::<Result<Vec<_>>>()?;
        let condition = condition
            .iter()
            .map(|p| image(tx, p, default_shape))
            .collect::<Result<Vec<_>>>()?;
        view = Some(PhoneSession {
            id: session_id,
            item: item.clone(),
            templated: template.is_some(),
            current: current.map(|c| match c {
                Current::Shot(container_id) => PhoneCurrent::Shot { container_id },
                Current::Free => PhoneCurrent::Free,
            }),
            shots: shot_list,
            extras,
            condition,
            counts,
            incoming,
            default_shape,
            rule: template
                .as_ref()
                .and_then(|t| t.rule.as_ref())
                .map(|r| r.name.clone()),
        });
        Ok(())
    })?;
    Ok(PhoneSessionView { session: view })
}

/// PH4 `GET /photos/<id>/preview`: the preview the Mac's session view shows for the photo — the
/// developed preview, else the camera's original preview, else the thumbnail.
pub fn preview_file(photo: &Photo) -> Option<&str> {
    photo
        .adjusted_preview_path
        .as_deref()
        .or(photo.original_preview_path.as_deref())
        .or(photo.thumbnail_path.as_deref())
}

/// PH4: the photo of the active session `session_id` (any other session's photo → `NotFound`:
/// the phone follows the active session).
pub fn session_photo(store: &dyn Store, session_id: Option<i64>, photo_id: i64) -> Result<Photo> {
    match store.photo(photo_id) {
        Ok(photo) if Some(photo.session_id) == session_id => Ok(photo),
        _ => Err(crate::Error::NotFound(format!("photo {photo_id}"))),
    }
}

/// PH4 `GET /containers/<id>/example`: the stored example file of a container of the active
/// session's template (`<templates root>/<template id>/<file>`) and its version (SY4), or
/// `NotFound`.
pub fn example_file(
    store: &dyn Store,
    templates_root: &std::path::Path,
    session_id: Option<i64>,
    container_id: i64,
) -> Result<(std::path::PathBuf, String)> {
    let not_found = || crate::Error::NotFound(format!("container {container_id}"));
    let session_id = session_id.ok_or_else(not_found)?;
    let mut found = None;
    store.transaction(&mut |tx| {
        found = template_of(tx, session_id)?.and_then(|t| {
            t.containers
                .iter()
                .find(|c| c.id == container_id)
                .and_then(|c| c.example_file.clone())
                .map(|file| {
                    (
                        templates_root.join(t.id.to_string()).join(&file),
                        example_version(t.id, &file),
                    )
                })
        });
        Ok(())
    })?;
    found.ok_or_else(not_found)
}
