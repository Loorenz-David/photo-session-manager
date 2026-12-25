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
        composition::{
            Allowance, CompositionKind, CompositionState, Flip, Frame, Orientation, Perspective,
            Rect, Shape,
        },
        develop::DevelopSource,
        photo::{Classification, Photo},
        studio::WidePlate,
        template::{FramePosition, HeldFraming, Presets},
    },
    mechanisms::{
        studio_cleanup::{ArmState, PLATE_ARM_MS, arm_state},
        template::shot_ratio,
    },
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
    /// QP3 (CR14): the quick picture of each of those waiting tiles, in exposure order (the same
    /// lengths as `incoming`'s counts).
    pub incoming_quick: IncomingQuick,
    /// PH6c: the `default_shape` setting (what the phone's Reset frames with).
    pub default_shape: Shape,
    /// CR8 RU7: the display name of the property rule in use; `null` for the type's template or
    /// an untemplated session.
    pub rule: Option<String>,
    /// SC1 (master plan §4.8, N14): the active set's wide plate and whether Retake wide plate is
    /// armed in this session. SC10 (C4(b)): only for a session that develops natively (its stored
    /// `development_source`); absent from the JSON for a Capture One session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_plate: Option<PhoneWidePlate>,
    /// 10I MC-MT20: the labels of the required dimensions still missing. Empty from this build; the
    /// integrations fill it (`kept::phone_view`), which know the integration the form is read with.
    pub dimensions_to_take: Vec<String>,
}

/// SC1: `wide_plate: {state, taken_at, armed}` (`state` = `missing` | `present`; `taken_at` the
/// plate's capture time when present; `armed` = an open arm pressed in this session).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PhoneWidePlate {
    pub state: crate::domain::studio::WidePlateState,
    pub taken_at: Option<i64>,
    pub armed: bool,
}

/// QP3 (CR14): a quick picture as the phone asks for it (`/exposures/<exposure_id>/quick?v=<v>`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QuickRef {
    pub exposure_id: i64,
    /// PH6a's token rule on the quick file.
    pub v: String,
    /// QF3 (CR16): the held framing's revision (0 before any save).
    pub revision: i64,
    /// QF3 (CR16): the framing on the quick picture (its saved values, else the start, QF2), on the
    /// quick frame; the same shape as `PhoneImage.composition`.
    pub composition: Option<PhoneComposition>,
}

/// QP3 (CR14): per waiting tile of PH6b, its quick picture (`null`: none, the sweep alone).
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct IncomingQuick {
    pub extras: Vec<Option<QuickRef>>,
    pub condition: Vec<Option<QuickRef>>,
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
    /// QP3 (CR14): that shutter's quick picture; non-null only while `incoming`.
    pub quick: Option<QuickRef>,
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
    /// full-frame preview (the frame MC-27 measures in) or, QP4 (CR14), the quick picture.
    pub composition: Option<PhoneComposition>,
    /// QP4 (CR14): the served picture is the quick picture (the phone shows the sweep over it).
    pub quick: bool,
    /// QF3 (CR16): the exposure of the photo's delivery (`null`: none, e.g. an import).
    pub exposure_id: Option<i64>,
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
    /// SC11 (book `10M` MC-SR13 §1): the photo's current room beyond each side of the turned
    /// frame; absent from the JSON when it has none (read as zero), so the wire of a photo
    /// without room is unchanged.
    #[serde(skip_serializing_if = "no_room")]
    pub allowance: Allowance,
    /// NE17 (book `10M` MC-ND13 §5, `10K` ND10): a native photo's four-point perspective, which the
    /// phone draws the photo through (`frame` and `rect` are then in the perspective frame);
    /// absent from the JSON without one, and always for a quick picture's framing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perspective: Option<Perspective>,
}

fn no_room(allowance: &Allowance) -> bool {
    *allowance == Allowance::default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PhoneCounts {
    pub main: i64,
    pub condition: i64,
}

/// What the store gives for one shown photo (SA4: read inside the view's transaction; its files are
/// looked at after it).
struct ImageRow {
    photo: Photo,
    composition: crate::domain::composition::Composition,
    allowance: Allowance,
    quick_file: Option<String>,
    exposure_id: Option<i64>,
}

/// An image's ratio: the shot ratio of its own composition (split, or its shape).
/// SY6: one file-system call per shown photo: the served file's `metadata` says both that it is
/// there (PH6a, PH6c) and when it changed (PH6a's token). SA4: called after the store's lock is
/// released.
fn image(row: &ImageRow, default_shape: Shape) -> PhoneImage {
    let (photo, c) = (&row.photo, &row.composition);
    let quick_path = row.quick_file.as_deref();
    let mut served = preview_file(photo, quick_path);
    let mut metadata = served.and_then(|path| Path::new(path).metadata().ok());
    if metadata.is_none() && quick_path.is_some() && served == quick_path {
        // QP4: a quick picture whose file is gone is not served (the next picture is).
        served = preview_file(photo, None);
        metadata = served.and_then(|path| Path::new(path).metadata().ok());
    }
    let on_disk = metadata.as_ref().is_some_and(std::fs::Metadata::is_file);
    let is_quick = on_disk && photo.adjusted_preview_path.is_none() && served == quick_path;
    // PH6c: the served file is Capture One's adjusted preview, or (QP4) the quick picture, and it
    // is on disk.
    let full_frame = (photo.adjusted_preview_path.is_some() || is_quick) && on_disk;
    PhoneImage {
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
                look: None,
                cleanup: None,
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
                allowance: row.allowance,
                perspective: c.perspective.clone(),
            }),
            _ => None,
        },
        quick: is_quick,
        exposure_id: row.exposure_id,
    }
}

/// QP3 (CR14): a waiting tile's quick picture as the view's transaction read it: its exposure, its
/// file and (QF3, CR16) the framing on it.
#[derive(Debug, Clone)]
struct QuickRow {
    exposure_id: i64,
    file: String,
    framing: Option<HeldFraming>,
}

/// QP3 (CR14): the quick picture file of an exposure on the way bound to a container with `presets`
/// (none: no container), read in the view's transaction.
fn quick_row(
    tx: &dyn StoreTx,
    exposure_id: i64,
    presets: Option<&Presets>,
) -> Result<Option<QuickRow>> {
    let Some(quick) = tx.quick_picture(exposure_id)? else {
        return Ok(None);
    };
    Ok(Some(QuickRow {
        exposure_id,
        file: quick.file,
        framing: crate::services::quick_framing::held_in(tx, exposure_id, presets)?,
    }))
}

/// QP3 (CR14): its reference, while its file exists (SA4: after the store's lock is released).
fn quick_ref(row: Option<&QuickRow>) -> Option<QuickRef> {
    let row = row?;
    let metadata = Path::new(&row.file).metadata().ok()?;
    Some(QuickRef {
        exposure_id: row.exposure_id,
        v: preview_token(&row.file, &metadata)?,
        revision: row.framing.as_ref().map_or(0, |f| f.revision),
        composition: row.framing.as_ref().map(|f| PhoneComposition {
            kind: f.values.kind,
            shape: f.values.shape,
            orientation: f.values.orientation,
            quarter_turns: f.values.quarter_turns,
            flip: f.values.flip,
            straighten: f.values.straighten,
            rect: f.values.rect,
            frame: f.frame,
            state: CompositionState::Ok,
            allowance: Allowance::default(),
            perspective: None,
        }),
    })
}

/// PH6a: the token of a served file: a hash of its path and modification time (never a path).
/// CR23 SX4: also a session cover's token.
pub fn preview_token(path: &str, metadata: &std::fs::Metadata) -> Option<String> {
    let modified = metadata.modified().ok()?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hash);
    modified.hash(&mut hash);
    Some(format!("{:016x}", hash.finish()))
}

/// PH6a: the token of the preview the route serves for `photo` now (`None`: no file to serve).
pub fn preview_version(photo: &Photo, quick: Option<&str>) -> Option<String> {
    let path = preview_file(photo, quick)?;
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

/// SA4 (CR15): what one build of the view cost, in milliseconds (wall time), and how many Main and
/// Condition photos it showed. The phone server logs it as `phone.view`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ViewCost {
    pub ms: f64,
    pub current_ms: f64,
    pub build_ms: f64,
    pub files_ms: f64,
    pub photos: usize,
}

fn ms_since(at: std::time::Instant) -> f64 {
    at.elapsed().as_secs_f64() * 1000.0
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
    phone_view_build(store, shots, default_shape, session_id, now).map(|built| built.view)
}

/// One build of the view (SA2–SA4): the view, what it cost, and the first moment a shutter it shows
/// on its way stops being on its way by CS4a's rule (its exposure's window end), if any.
#[derive(Debug, Clone)]
pub struct ViewBuild {
    pub view: PhoneSessionView,
    pub cost: ViewCost,
    pub holds_until: Option<i64>,
}

/// [`phone_view`] with what it cost and how long what it shows on the way stays so (SA3, SA4).
pub fn phone_view_build(
    store: &dyn Store,
    shots: &CurrentShots,
    default_shape: Shape,
    session_id: Option<i64>,
    now: i64,
) -> Result<ViewBuild> {
    let started = std::time::Instant::now();
    let mut cost = ViewCost::default();
    let Some(session_id) = session_id else {
        return Ok(ViewBuild {
            view: PhoneSessionView { session: None },
            cost,
            holds_until: None,
        });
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
    let active = store.active_session_id()? == Some(session_id);
    let mut rows = None;
    let mut current_ms = 0.0;
    let mut holds_until = None;
    let at = std::time::Instant::now();
    // SA4: one transaction, one settle of the effective template (the current shot is resolved
    // with it), every row the view needs; no file-system call while the store's lock is held.
    store.transaction(&mut |tx| {
        let template = template_of(tx, session_id)?;
        let current_at = std::time::Instant::now();
        let current = template
            .as_ref()
            .map(|t| shots.current_in(tx, session_id, now, t, active))
            .transpose()?;
        current_ms = ms_since(current_at);
        let mut photos = tx.photos(session_id)?;
        photos.sort_by_key(|p| (p.position.unwrap_or(i64::MAX), p.id));
        let places = tx.session_place_rows(session_id)?;
        let mut compositions = tx.session_compositions(session_id)?;
        let mut quick = tx.session_quick_pictures(session_id)?;
        let exposures = tx.session_photo_exposures(session_id)?;
        let mut row_of = |p: Photo| -> Result<ImageRow> {
            let allowance = crate::services::composition::allowance_in(tx, p.id)?;
            let composition = compositions
                .remove(&p.id)
                .ok_or_else(|| crate::Error::NotFound(format!("composition {}", p.id)))?;
            let quick_file = quick.remove(&p.id).map(|q| q.file);
            Ok(ImageRow {
                exposure_id: exposures.get(&p.id).copied(),
                photo: p,
                composition,
                allowance,
                quick_file,
            })
        };
        let mut main = Vec::new();
        let mut condition = Vec::new();
        for p in photos {
            match p.classification {
                Classification::Main => {
                    let slot = places.get(&p.id).and_then(|r| r.slot);
                    main.push((row_of(p)?, slot));
                }
                Classification::Condition => condition.push(row_of(p)?),
                _ => {}
            }
        }
        // SA3 (b): a shutter on its way stops being so when its window ends (`hold_times` keeps
        // it while `now − exposed_at ≤ FIFO_WINDOW_MS`).
        holds_until = tx
            .hold_times(session_id, now)?
            .iter()
            .map(|(exposed_at, _)| exposed_at + crate::domain::camera::FIFO_WINDOW_MS + 1)
            .min();
        // PH6b: CS4a's "on the way" set, read once at `now`.
        let mut incoming = PhoneIncoming::default();
        let mut incoming_quick = (Vec::new(), Vec::new());
        let (held, holds) = match &template {
            Some(template) => {
                let plan = current_shot::shot_plan(tx, session_id, now, template)?;
                incoming.condition = plan.held_free;
                for (exposure, container) in &plan.holds {
                    if container.is_none() {
                        incoming_quick.1.push(quick_row(tx, *exposure, None)?);
                    }
                }
                (plan.held, plan.holds)
            }
            None => {
                let times = tx.hold_times(session_id, now)?;
                incoming.extras = times.len() as u32;
                for (_, exposure) in &times {
                    incoming_quick.0.push(quick_row(tx, *exposure, None)?);
                }
                (Default::default(), Vec::new())
            }
        };
        let mut shot_quick = std::collections::HashMap::new();
        if let Some(template) = &template {
            for c in &template.containers {
                let filled = main.iter().any(|(_, slot)| *slot == Some(c.final_no));
                if !filled
                    && held.contains(&c.id)
                    && let Some((exposure, _)) = holds.iter().find(|(_, h)| *h == Some(c.id))
                {
                    shot_quick.insert(c.id, quick_row(tx, *exposure, Some(&c.presets))?);
                }
            }
        }
        // SC1: the wide plate and the open arm, read in this transaction; an arm's 10 minutes end
        // the view's validity like a shutter's window does (SA3 (b)).
        let plate = WidePlate::of(tx.active_wide_plate()?.as_ref());
        let arm = tx
            .open_plate_arm()?
            .filter(|arm| arm.session_id == session_id)
            .filter(|arm| arm_state(arm, now, active.then_some(session_id)) == ArmState::Armed);
        if let Some(arm) = arm {
            let ends = arm.armed_at + PLATE_ARM_MS;
            holds_until = Some(holds_until.map_or(ends, |at: i64| at.min(ends)));
        }
        // SC10 (C4(b)): the wide plate is shown only for a native session.
        let native = tx.session_development_source(session_id)? == DevelopSource::Native;
        let wide_plate = native.then_some(PhoneWidePlate {
            state: plate.state,
            taken_at: plate.taken_at,
            armed: arm.is_some(),
        });
        rows = Some(ViewRows {
            template,
            current,
            main,
            condition,
            incoming,
            incoming_quick,
            held,
            shot_quick,
            wide_plate,
        });
        Ok(())
    })?;
    cost.build_ms = ms_since(at);
    cost.current_ms = current_ms;
    let files_at = std::time::Instant::now();
    let view = rows.map(|rows| assemble(rows, session_id, item, default_shape));
    cost.files_ms = ms_since(files_at);
    cost.photos = view
        .as_ref()
        .map_or(0, |v| (v.counts.main + v.counts.condition) as usize);
    cost.ms = ms_since(started);
    Ok(ViewBuild {
        view: PhoneSessionView { session: view },
        cost,
        holds_until,
    })
}

/// QP3: a waiting tile's quick picture: its exposure and file, if one was kept.
type QuickFile = Option<QuickRow>;

/// What the view's transaction read (SA4).
struct ViewRows {
    template: Option<crate::domain::template::Template>,
    current: Option<Current>,
    main: Vec<(ImageRow, Option<i64>)>,
    condition: Vec<ImageRow>,
    incoming: PhoneIncoming,
    /// QP3: (extras, condition) quick picture files of the waiting tiles, in exposure order.
    incoming_quick: (Vec<QuickFile>, Vec<QuickFile>),
    held: std::collections::HashSet<i64>,
    /// QP3: per waiting shot, its quick picture file.
    shot_quick: std::collections::HashMap<i64, QuickFile>,
    wide_plate: Option<PhoneWidePlate>,
}

/// The view from its rows; the file-system calls (one per shown picture) happen here, after the
/// store's lock is released (SA4).
fn assemble(
    rows: ViewRows,
    session_id: i64,
    item: PhoneItem,
    default_shape: Shape,
) -> PhoneSession {
    let counts = PhoneCounts {
        main: rows.main.len() as i64,
        condition: rows.condition.len() as i64,
    };
    let mut shot_list = Vec::new();
    let mut in_container = std::collections::HashSet::new();
    if let Some(template) = &rows.template {
        for id in current_shot::order(template) {
            let c = template
                .containers
                .iter()
                .find(|c| c.id == id)
                .expect("ordered container");
            let photo = rows
                .main
                .iter()
                .find(|(_, slot)| *slot == Some(c.final_no))
                .map(|(p, _)| p);
            if let Some(p) = photo {
                in_container.insert(p.photo.id);
            }
            let incoming = photo.is_none() && rows.held.contains(&c.id);
            let quick = match rows.shot_quick.get(&c.id) {
                Some(row) if incoming => quick_ref(row.as_ref()),
                _ => None,
            };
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
                photo: photo.map(|p| image(p, default_shape)),
                incoming,
                quick,
            });
        }
    }
    let extras = rows
        .main
        .iter()
        .filter(|(p, _)| !in_container.contains(&p.photo.id))
        .map(|(p, _)| image(p, default_shape))
        .collect();
    let condition = rows
        .condition
        .iter()
        .map(|p| image(p, default_shape))
        .collect();
    PhoneSession {
        id: session_id,
        item,
        templated: rows.template.is_some(),
        current: rows.current.map(|c| match c {
            Current::Shot(container_id) => PhoneCurrent::Shot { container_id },
            Current::Free => PhoneCurrent::Free,
        }),
        shots: shot_list,
        extras,
        condition,
        counts,
        incoming: rows.incoming,
        incoming_quick: IncomingQuick {
            extras: rows
                .incoming_quick
                .0
                .iter()
                .map(|q| quick_ref(q.as_ref()))
                .collect(),
            condition: rows
                .incoming_quick
                .1
                .iter()
                .map(|q| quick_ref(q.as_ref()))
                .collect(),
        },
        default_shape,
        rule: rows
            .template
            .as_ref()
            .and_then(|t| t.rule.as_ref())
            .map(|r| r.name.clone()),
        wide_plate: rows.wide_plate,
        dimensions_to_take: Vec::new(),
    }
}

/// PH4 `GET /photos/<id>/preview`: the preview the Mac's session view shows for the photo — the
/// developed preview, else (QP4, CR14) its quick picture `quick`, else the camera's original
/// preview, else the thumbnail.
pub fn preview_file<'a>(photo: &'a Photo, quick: Option<&'a str>) -> Option<&'a str> {
    photo
        .adjusted_preview_path
        .as_deref()
        .or(quick)
        .or(photo.original_preview_path.as_deref())
        .or(photo.thumbnail_path.as_deref())
}

/// QP3 (CR14) `GET /exposures/<id>/quick`: the quick file of an exposure of the active session
/// `session_id` and its version (SY4), or `NotFound`.
pub fn quick_file(
    store: &dyn Store,
    session_id: Option<i64>,
    exposure_id: i64,
) -> Result<(std::path::PathBuf, Option<String>)> {
    let not_found = || crate::Error::NotFound(format!("quick picture of exposure {exposure_id}"));
    let session_id = session_id.ok_or_else(not_found)?;
    let quick = store
        .quick_picture_in_session(session_id, exposure_id)?
        .ok_or_else(not_found)?;
    let metadata = Path::new(&quick.file).metadata().map_err(|_| not_found())?;
    let version = preview_token(&quick.file, &metadata);
    Ok((std::path::PathBuf::from(quick.file), version))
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
