//! SC1 (master plan §4.6; book `10M` MC-SR7): the wiring of `StudioService` over the app's store,
//! and the durable `plate_copy` job: a plate's RAW is copied into app storage
//! (`plates/<set_id>/<plate_id>.<ext>`, temp + rename, hash checked; skipped when the copy is
//! already there) and its camera key and focal length are read from the engine's `raw_info`, best
//! effort (projection L4, L8). The plate diversion itself sits in the arrival's transaction
//! (`SqliteStore::arrival_insert`) and in the capture ledger. SC3 (MC-SR9): the build's finders
//! and methods lists, and a kind's merged candidates on a photo's analysis rendition.
use std::sync::Arc;

use psm_core::{
    Error, Result,
    domain::{
        develop::{AnalysisRendition, LinearFrame, Mask, RenderPurpose, RenderSpec},
        editing::Job,
        photo::Photo,
        studio::{
            CheckReason, CleanupDecided, CleanupFound, CleanupMark, CleanupPreset, ContactShadow,
            DecidedRegion, DecidedRegistration, Decisions, FINDER_COLOUR, FINDER_MARK,
            FINDER_SHAPE, Foot, PhotoCleanup, Region, RollerKind, StudioCandidate, StudioSet,
        },
    },
    mechanisms::{
        develop::{analysis_key, camera_key, engine_requests, hash12},
        engine_lane::{admits, estimate_peak_bytes},
        studio_cleanup::{
            CleanupResults, DecisionKeyInputs, ZoneBand, accepted, applies_to, choose_method,
            column_shift, contact_points, current_plate, decision_key, gap_per_foot, location_gate,
            mark_candidate, mask_untrusted, merge_candidates, similar_colour, status_of, zone,
        },
    },
    ports::{
        develop::{Analysis, DerivedStore, DevelopEngine, DevelopStore},
        store::Store,
        studio::{FeatureSource, MethodContext, StudioFinder, StudioMethod, StudioStore},
    },
    services::studio::StudioService,
};
use psm_infra::{
    imaging::studio::{
        audit::audit,
        calibrate,
        features::LooseFeatures,
        finders::{ColourFinder, ShapeFinder},
        methods::SurroundMethod,
        pixels::{FramePlan, apply_decisions, frame_shifts, shadow_ratio, strip_of},
        register::register,
        set_region::{carry, find_set_region},
    },
    paths::AppPaths,
    settings_file::Settings,
};
use psm_infra::{
    jobs::JobHandler,
    media_store::{DerivedFiles, PlateFiles},
    sqlite::store::SqliteStore,
};

use crate::{App, AppHandles};

/// SC3 (MC-SR9 §1): the build's finders (`location` is the gate, not a finder).
pub fn finders() -> Vec<Box<dyn StudioFinder>> {
    vec![Box::new(ColourFinder), Box::new(ShapeFinder)]
}

/// SC3 (MC-SR9 §6, N14): the build's methods (no plate method: `plate` is reserved).
pub fn methods() -> Vec<Box<dyn StudioMethod>> {
    vec![Box::new(SurroundMethod)]
}

/// SC3 (MC-SR9 §1–§2): the candidates of `kind` from each finder it lists (in its order, except
/// `location`), merged.
pub fn candidates(
    image: &AnalysisRendition,
    subject: &Mask,
    kind: &RollerKind,
) -> Vec<StudioCandidate> {
    let finders = finders();
    let found = kind
        .finders
        .iter()
        .filter_map(|id| finders.iter().find(|f| f.id() == id))
        .flat_map(|finder| finder.find(image, subject, kind))
        .collect();
    merge_candidates(found)
}

/// The studio service over an App's store, events and clock.
pub fn service_of(
    store: Arc<SqliteStore>,
    events: Arc<crate::EventHub>,
    clock: Arc<dyn psm_core::ports::clock::Clock>,
) -> StudioService {
    StudioService::new(store.clone(), store, events, clock)
}

/// The studio service of the App behind a phone request.
pub fn service(h: &AppHandles) -> StudioService {
    service_of(h.store.clone(), h.events.clone(), h.clock.clone())
}

/// The studio service of `app` (the Mac's commands).
pub fn service_of_app(app: &App) -> StudioService {
    let paths = app.paths.clone();
    service_of(app.store.clone(), app.events.clone(), app.clock.clone())
        .with_develop(app.develop_service.clone())
        .with_plate_preview(Arc::new(move |plate| plate_preview_on_disk(&paths, plate)))
}

/// SC8 (orchestrator note 2): the newest analysis rendition of `plate` already beside its copy
/// (`<plate_id>-analysis-<key12>.png`), as an absolute path; `None` when there is none. Nothing is
/// rendered here: the rendition is made when the plate is first analysed.
fn plate_preview_on_disk(
    paths: &AppPaths,
    plate: &psm_core::domain::studio::Plate,
) -> Option<String> {
    let folder = PlateFiles(paths.clone()).path(&plate.file);
    let prefix = format!("{}-analysis-", plate.id);
    std::fs::read_dir(folder.parent()?)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(&prefix) && name.ends_with(".png")
        })
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path.to_string_lossy().into_owned())
}

/// One durable `studio_cleanup` job's registration step (SC2). Later phases append decisions.
pub fn register_photo(
    store: &SqliteStore,
    paths: &AppPaths,
    engine: Arc<dyn DevelopEngine>,
    analysis: Arc<dyn Analysis>,
    photo_id: i64,
    now: i64,
) -> Result<()> {
    let develop = store
        .photo_develop(photo_id)?
        .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
    if develop.source != psm_core::domain::develop::DevelopSource::Native {
        return Ok(());
    }
    // SC6 (projection L5, L8): the row's stamped set; a pinned row keeps its pinned wide plate.
    let row = StudioStore::photo_cleanup(store, photo_id)?;
    let set = set_of(store, row.as_ref(), now)?;
    let plates = store.plates(set.id)?;
    let wide = match row.as_ref().filter(|r| r.pinned) {
        Some(row) => row.wide_plate_id,
        None => current_plate(&plates),
    };
    let Some(id) = wide else {
        return Ok(());
    };
    let plate = plates
        .into_iter()
        .find(|plate| plate.id == id)
        .ok_or_else(|| Error::NotFound(format!("plate {id}")))?;
    let photo = Store::photo(store, photo_id)?;
    let photo_key = develop
        .analysis_key
        .as_deref()
        .ok_or_else(|| Error::InvalidData("analysis key is missing".into()))?;
    let plate_raw = PlateFiles(paths.clone()).path(&plate.file);
    let info = engine.raw_info(&plate_raw)?;
    let identity = engine.identity()?;
    let (w, h) = info.preview_size();
    let plate_key = analysis_key(&plate.raw_hash, &identity, [w, h]);
    let settings = Settings::open(paths)?;
    let thresholds = &settings.studio.registration;
    let sources: Vec<Box<dyn FeatureSource>> = vec![Box::new(LooseFeatures)];
    let versions: Vec<_> = sources.iter().map(|s| (s.id(), s.version())).collect();
    let key = format!(
        "{plate_key}:{photo_key}:{}:{}",
        serde_json::to_string(&versions).map_err(|e| Error::InvalidData(e.to_string()))?,
        serde_json::to_string(thresholds).map_err(|e| Error::InvalidData(e.to_string()))?
    );
    if store
        .registration(photo_id, id)?
        .is_some_and(|row| row.key == key)
    {
        return Ok(());
    }
    let files = PlateFiles(paths.clone());
    let (plate_image, plate_mask) = match files.read_analysis(&plate, hash12(&plate_key))? {
        Some(pair) => pair,
        None => {
            let image = analysis.rendition(&plate_raw)?;
            let mask = analysis.subject_mask(&image)?;
            files.write_analysis(&plate, hash12(&plate_key), &image, &mask)?;
            (image, mask)
        }
    };
    let photo_image = analysis.rendition(std::path::Path::new(&photo.raw_path))?;
    let photo_mask = analysis.subject_mask(&photo_image)?;
    let fit = register(
        &sources,
        (&plate_image, &plate_mask),
        (&photo_image, &photo_mask),
        &plate_key,
        photo_key,
        thresholds,
    );
    store.put_registration(&psm_core::domain::studio::PlateRegistration {
        photo_id,
        plate_id: id,
        key,
        outcome: fit.outcome,
        inliers: fit.inliers,
        matches: fit.matches,
        at: now,
        extents: Some(psm_core::domain::studio::RegistrationExtents {
            plate_w: plate_image.width,
            plate_h: plate_image.height,
            photo_w: photo_image.width,
            photo_h: photo_image.height,
        }),
    })
}

// ---- SC4 (book `10M` MC-SR10 §1–§6; projection L4–L7, L15, L19, F5, F7–F9)

/// The SHA-256 (lowercase hex) of `bytes`: a decision file's `result_hash`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// F5: a seed from a hex key (a render key, or the decision key for the job's own run): its
/// first 8 bytes.
pub fn seed_of(key: &str) -> u64 {
    key.get(..16)
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
        .unwrap_or(0)
}

/// The photo's analysis rendition and Subject mask (MC-ND12): read from `derived/…`
/// (`analysis-<key12>.png`, `mask-subject-<key12>.png`), or made once by the analysis and stored.
pub fn photo_analysis(
    files: &DerivedFiles,
    analysis: &dyn Analysis,
    raw: &std::path::Path,
    analysis_key: &str,
) -> Result<(AnalysisRendition, Mask)> {
    if analysis_key.len() < 12 {
        return Err(Error::InvalidData("analysis key is missing".into()));
    }
    let name = raw.to_string_lossy();
    let key12 = hash12(analysis_key);
    if let (Some(image), Some(mask)) = (
        files.read_analysis(&name, key12)?,
        files.mask(&name, key12)?,
    ) && image.width == mask.width
        && image.height == mask.height
    {
        return Ok((image, mask));
    }
    let image = analysis.rendition(raw)?;
    let mask = analysis.subject_mask(&image)?;
    files.write_analysis(&name, key12, &image)?;
    files.write_mask(&name, key12, &mask)?;
    Ok((image, mask))
}

/// SC6 (projection L5): the set a photo's clean-up reads — the set stamped on its row at
/// arrival; the active set only for a row without one (or whose set is gone).
fn set_of(store: &SqliteStore, row: Option<&PhotoCleanup>, now: i64) -> Result<StudioSet> {
    if let Some(id) = row.and_then(|r| r.set_id)
        && let Some(set) = store.studio_sets()?.into_iter().find(|s| s.id == id)
    {
        return Ok(set);
    }
    store.studio_active_set(now)
}

/// SC6 (MC-SR11 §1, §6; projection L20): why a `studio_cleanup` job does not run for the photo
/// (`None`: it runs). `cause` is the job's cause: only a person's cause reaches a pinned row.
pub fn skip_reason(
    store: &SqliteStore,
    photo_id: i64,
    cause: &str,
) -> Result<Option<&'static str>> {
    use psm_core::domain::{develop::DevelopSource, photo::Classification};
    let native = store
        .photo_develop(photo_id)?
        .is_some_and(|d| d.source == DevelopSource::Native);
    if !native {
        return Ok(Some("not_native"));
    }
    let photo = Store::photo(store, photo_id)?;
    match photo.classification {
        Classification::Condition => return Ok(Some("condition")),
        Classification::Deleted => return Ok(Some("deleted")),
        Classification::Main | Classification::Unreviewed => {}
    }
    let Some(row) = StudioStore::photo_cleanup(store, photo_id)? else {
        return Ok(Some("disabled"));
    };
    if !row.enabled {
        return Ok(Some("disabled"));
    }
    if row.pinned && !psm_infra::sqlite::studio::PERSON_CAUSES.contains(&cause) {
        return Ok(Some("pinned"));
    }
    if row.set_id.is_none() && store.studio_sets()?.is_empty() {
        return Ok(Some("no_set"));
    }
    Ok(None)
}

/// MC-SR12 §1 read off a decision file: what it rebuilt, shifted, evened or extended, and its
/// reasons.
fn results_of(decisions: &Decisions) -> CleanupResults {
    CleanupResults {
        rebuilt: decisions.regions.iter().any(|r| r.method.is_some()),
        shifted: !decisions.shift.is_empty(),
        evened: decisions.evening,
        extended: decisions.set_region.is_some(),
        reasons: decisions.reasons.clone(),
    }
}

/// Adds `reason` to the decisions and re-reads their status (MC-SR12 §1).
fn add_reason(decisions: &mut Decisions, reason: CheckReason) {
    decisions.reasons.push(reason);
    (decisions.status, decisions.reasons) = status_of(&results_of(decisions));
}

/// The bracketed reason list of a `cleanup.done` line.
fn reason_list(reasons: &[CheckReason]) -> String {
    let names: Vec<_> = reasons.iter().map(|r| r.as_str()).collect();
    format!("[{}]", names.join(","))
}

/// SC6 (owner 2026-12-21 trace logging): at most this many `cleanup.candidate` lines per photo.
const CANDIDATE_LINES: usize = 20;

/// F8: the shot's clean-up preset — the placed slot's container `presets.cleanup`; a photo not
/// placed in a shot (or a shot without one) takes `CleanupPreset::default()`.
fn shot_preset(store: &SqliteStore, photo: &Photo, now: i64) -> Result<CleanupPreset> {
    let slot = Store::photo_place_row(store, photo.id)?
        .filter(|row| !row.released)
        .and_then(|row| row.slot);
    let Some(slot) = slot else {
        return Ok(CleanupPreset::default());
    };
    let view =
        psm_core::services::template_placement::session_view_at(store, now, photo.session_id)?;
    Ok(CleanupPreset::effective(
        view.containers
            .iter()
            .find(|c| c.final_no == slot)
            .and_then(|c| c.presets.cleanup.as_ref()),
    ))
}

/// What a decision run reads besides the store.
pub struct DecideInputs<'a> {
    pub paths: &'a AppPaths,
    pub engine: &'a dyn DevelopEngine,
    pub analysis: &'a dyn Analysis,
    pub methods: &'a [Arc<dyn StudioMethod>],
}

/// The pixel bitmap of the union of `regions` at `width` × `height`.
fn union_bitmap(regions: &[DecidedRegion], width: u32, height: u32) -> Vec<bool> {
    let mut out = vec![false; width as usize * height as usize];
    for region in regions {
        for run in &region.region.runs {
            if run[0] >= height {
                continue;
            }
            for x in run[1]..run[2].min(width) {
                out[(run[0] * width + x) as usize] = true;
            }
        }
    }
    out
}

/// The decisions of MC-SR10 §1 from the photo's analysis (no pixel run yet): accepted regions
/// and their methods, feet, `s(c)`, the strip's method, the zone and the status (F7).
#[allow(clippy::too_many_arguments)]
fn decisions_of(
    photo_id: i64,
    key: &str,
    image: &AnalysisRendition,
    subject: &Mask,
    full_size: [u32; 2],
    kinds: &[RollerKind],
    marks: &[CleanupMark],
    order: &[String],
    methods: &[Arc<dyn StudioMethod>],
    studio: &psm_core::domain::studio::StudioSettings,
    wide_plate: Option<DecidedRegistration>,
    set_region: Option<Region>,
    evening: bool,
    reference_white: [f64; 3],
    surface: [f64; 6],
    shadow_hash: String,
    contact: &ContactShadow,
) -> Decisions {
    let (aw, ah) = (image.width, image.height);
    let untrusted = mask_untrusted(subject, &studio.mask);
    let contacts = contact_points(subject);
    let mut regions: Vec<DecidedRegion> = Vec::new();
    let mut lines = 0usize;
    for kind in kinds {
        let mut found = candidates(image, subject, kind);
        found.extend(
            marks
                .iter()
                .filter(|m| m.kind_id == kind.id)
                .map(|m| mark_candidate(m, aw, ah)),
        );
        for c in merge_candidates(found) {
            let ok = accepted(&c, kind, &contacts, untrusted);
            if lines < CANDIDATE_LINES {
                log_candidate(photo_id, kind, &c, ok, untrusted, &contacts);
            }
            lines += 1;
            if ok {
                regions.push(DecidedRegion {
                    kind_id: kind.id,
                    role: kind.role,
                    region: c.region,
                    foot_point: c.foot_point,
                    confidence: c.confidence,
                    finders: c.finders,
                    method: None,
                });
            }
        }
    }
    regions.sort_by(|a, b| {
        a.foot_point[0]
            .total_cmp(&b.foot_point[0])
            .then(a.foot_point[1].total_cmp(&b.foot_point[1]))
    });
    let refs: Vec<&dyn StudioMethod> = methods.iter().map(|m| m.as_ref()).collect();
    let context = MethodContext {
        analysis: image,
        subject,
        plate: None,
        seed: seed_of(key),
        max_texture: studio.surround.max_texture,
    };
    if lines > CANDIDATE_LINES {
        tracing::info!(
            target: "psm::studio",
            "cleanup.candidates_truncated photo={photo_id} more={}",
            lines - CANDIDATE_LINES
        );
    }
    let mask = if untrusted { "untrusted" } else { "trusted" };
    for (index, region) in regions.iter_mut().enumerate() {
        region.method = choose_method(order, &refs, &context, &region.region);
        tracing::info!(
            target: "psm::studio",
            "cleanup.method photo={photo_id} region={index} method={} mask={mask}",
            region
                .method
                .as_deref()
                .map(|m| m.split('@').next().unwrap_or(m))
                .unwrap_or("none")
        );
    }
    let mut reasons = Vec::new();
    if untrusted {
        reasons.push(CheckReason::MaskUntrusted);
    }
    if regions.iter().any(|r| r.method.is_none()) {
        reasons.push(CheckReason::NoMethod);
    }
    // The piece: the Subject mask minus the roller regions.
    let taken = union_bitmap(&regions, aw, ah);
    let piece = Region::from_fn(aw, ah, |x, y| {
        let i = (y * aw + x) as usize;
        subject.pixels.get(i).is_some_and(|&p| p != 0) && !taken[i]
    });
    // SC6 (MC-SR12 §2, projection L12): a roller next to a piece part of its colour.
    if regions
        .iter()
        .any(|r| similar_colour(image, &r.region, &piece))
    {
        reasons.push(CheckReason::SimilarColour);
    }
    // MC-SR9 §8: with an untrusted mask, no feet (no shift, no contact shadow, no band).
    let feet: Vec<Foot> = if untrusted {
        Vec::new()
    } else {
        regions
            .iter()
            .filter_map(|r| gap_per_foot(r.role, &r.region, r.foot_point))
            .collect()
    };
    let (full_w, full_h) = (full_size[0], full_size[1]);
    let mut band = Region::default();
    let mut zone_band = None;
    let mut shift = Vec::new();
    let mut strip_method = None;
    let mut points = Vec::new();
    if let (false, Some((_, _, _, bottom))) = (feet.is_empty(), piece.bounds()) {
        let lowest = bottom - 1;
        let gap = feet.iter().map(|f| f.gap).max().unwrap_or(0);
        let x0 = feet.iter().map(|f| f.x.floor() as u32).min().unwrap_or(0);
        let x1 = feet.iter().map(|f| f.x.floor() as u32).max().unwrap_or(0);
        band = Region::from_rows(aw, ah, lowest + 1..lowest + gap + 1, x0..x1 + 1, |x, y| {
            !piece.contains(x, y)
        });
        zone_band = Some(ZoneBand {
            lowest_row: lowest,
            largest_gap: gap,
            x0,
            x1,
        });
        // L10: full-resolution foot columns and gaps.
        let scale = f64::from(full_w) / f64::from(aw.max(1));
        let full_feet: Vec<[f64; 2]> = feet
            .iter()
            .map(|f| [f.x * scale, f64::from(f.gap) * scale])
            .collect();
        let wanted = column_shift(&full_feet, full_w);
        let every_roller_rebuilt = regions
            .iter()
            .filter(|r| r.role.shifts_and_shadows())
            .all(|r| r.method.is_some());
        if every_roller_rebuilt && wanted.iter().any(|&s| s > 0) {
            // Which strip the shift would leave, judged at analysis size.
            let zone_now = zone(aw, ah, &region_list(&regions), zone_band);
            let plan = FramePlan::new(
                aw,
                ah,
                [aw, ah],
                &piece,
                &band,
                &zone_now,
                frame_shifts(&wanted, full_w, aw),
            );
            let strip = strip_of(&plan);
            let method = if strip.is_empty() {
                None
            } else {
                choose_method(order, &refs, &context, &strip)
            };
            if strip.is_empty() || method.is_some() {
                shift = wanted;
                strip_method = method;
                points = feet.iter().map(|f| [f.x, f.y]).collect();
            } else if !reasons.contains(&CheckReason::NoMethod) {
                reasons.push(CheckReason::NoMethod);
            }
        }
    }
    let _ = full_h;
    let zone = zone(aw, ah, &region_list(&regions), zone_band);
    let mut summed = vec![0u32; (aw as usize + 1) * (ah as usize + 1)];
    for y in 0..ah as usize {
        for x in 0..aw as usize {
            let stride = aw as usize + 1;
            summed[(y + 1) * stride + x + 1] = u32::from(subject.pixels[y * aw as usize + x] != 0)
                + summed[y * stride + x + 1]
                + summed[(y + 1) * stride + x]
                - summed[y * stride + x];
        }
    }
    let radius = (f64::from(aw.max(ah)) * 0.005).ceil() as u32;
    let background_zone = if evening || set_region.is_some() {
        Region::from_fn(aw, ah, |x, y| {
            let (x0, y0, x1, y1) = (
                x.saturating_sub(radius) as usize,
                y.saturating_sub(radius) as usize,
                (x + radius + 1).min(aw) as usize,
                (y + radius + 1).min(ah) as usize,
            );
            let stride = aw as usize + 1;
            summed[y1 * stride + x1] + summed[y0 * stride + x0]
                == summed[y0 * stride + x1] + summed[y1 * stride + x0]
        })
    } else {
        Region::default()
    };
    // F7, SC6 (MC-SR12 §1, first match).
    let (status, reasons) = status_of(&CleanupResults {
        rebuilt: regions.iter().any(|r| r.method.is_some()),
        shifted: !shift.is_empty(),
        evened: evening,
        extended: set_region.is_some(),
        reasons,
    });
    Decisions {
        decision_key: key.to_owned(),
        analysis_size: [aw, ah],
        full_size,
        mask_untrusted: untrusted,
        regions,
        wide_plate,
        feet,
        shift,
        strip_method,
        contact_shadow: ContactShadow {
            density: if points.is_empty() {
                0.0
            } else {
                contact.density
            },
            radius_px: contact.radius_px * f64::from(full_w) / f64::from(aw.max(1)),
            points,
            fit: None,
        },
        piece,
        band,
        zone,
        background_zone,
        set_region,
        evening,
        reference_white,
        shadow_hash,
        surface,
        status,
        reasons,
    }
}

fn region_list(regions: &[DecidedRegion]) -> Vec<Region> {
    regions.iter().map(|r| r.region.clone()).collect()
}

/// SC6 (owner 2026-12-21 trace logging): one `cleanup.candidate` line — the merged candidate's
/// box (fractions of the analysis rendition), its colour and shape scores (its confidence when
/// that finder found it, `-` otherwise), its height in pixels, the verdict and the rule that
/// decided it (`mark`, `mask_untrusted` or `location` for an accepted one; `location` or
/// `threshold` for a rejected one).
fn log_candidate(
    photo_id: i64,
    kind: &RollerKind,
    c: &StudioCandidate,
    ok: bool,
    untrusted: bool,
    contacts: &[[f64; 2]],
) {
    let (w, h) = (
        f64::from(c.region.width.max(1)),
        f64::from(c.region.height.max(1)),
    );
    let (x0, y0, x1, y1) = c.region.bounds().unwrap_or((0, 0, 0, 0));
    let score = |finder: &str| {
        if c.finders.iter().any(|f| f == finder) {
            format!("{:.3}", c.confidence)
        } else {
            "-".to_owned()
        }
    };
    let mark = c.finders.iter().any(|f| f == FINDER_MARK);
    let why = if mark {
        "mark"
    } else if untrusted {
        "mask_untrusted"
    } else if ok || !location_gate(c.foot_point, kind, contacts) {
        "location"
    } else {
        "threshold"
    };
    tracing::info!(
        target: "psm::studio",
        "cleanup.candidate photo={photo_id} kind={} box={:.3},{:.3},{:.3},{:.3} hue_share={} shape={} height_px={} verdict={} why={why}",
        kind.id,
        f64::from(x0) / w,
        f64::from(y0) / h,
        f64::from(x1 - x0) / w,
        f64::from(y1 - y0) / h,
        score(FINDER_COLOUR),
        score(FINDER_SHAPE),
        y1 - y0,
        if ok { "accepted" } else { "rejected" },
    );
}

/// MC-SR10 §6 on one frame: a copy of the uncleaned frame, the decisions applied, both checks.
/// `Ok(true)` when the audit passed (`frame` then holds the cleaned pixels), `Ok(false)` when it
/// failed (`frame` then holds the uncleaned pixels again). Only one of the two frames outlives
/// the call (L15).
#[allow(clippy::too_many_arguments)] // The render boundary keeps the decided inputs distinct from render inputs.
pub fn apply_and_audit(
    photo_id: i64,
    frame: &mut LinearFrame,
    decisions: &Decisions,
    methods: &[Arc<dyn StudioMethod>],
    image: &AnalysisRendition,
    subject: &Mask,
    seed: u64,
    max_texture: f64,
    shadow: &[u16],
) -> Result<bool> {
    let source = frame.clone();
    let plan = apply_decisions(
        frame,
        decisions,
        methods,
        image,
        subject,
        seed,
        max_texture,
        shadow,
    )?;
    match audit(frame, &source, &plan) {
        Ok(()) => Ok(true),
        Err(failure) => {
            tracing::warn!(target: "psm::studio", "cleanup.audit_failed photo={photo_id} {failure}");
            *frame = source;
            Ok(false)
        }
    }
}

/// The CleanupFound of one accepted region (F3): its bounding box in fractions of the frame.
fn found_of(region: &DecidedRegion) -> CleanupFound {
    let (w, h) = (
        f64::from(region.region.width.max(1)),
        f64::from(region.region.height.max(1)),
    );
    let (x0, y0, x1, y1) = region.region.bounds().unwrap_or((0, 0, 0, 0));
    CleanupFound {
        kind_id: region.kind_id,
        x: f64::from(x0) / w,
        y: f64::from(y0) / h,
        w: f64::from(x1 - x0) / w,
        h: f64::from(y1 - y0) / h,
        finders: region.finders.clone(),
        confidence: region.confidence,
        method: region.method.clone(),
    }
}

/// SC4 Task 2 (MC-SR10 §1, projection L4, L6): one `studio_cleanup` job's decision step, after
/// registration, for a native photo whose `photo_cleanup` row is enabled. `spec` is the photo's
/// current render spec. The decision key is computed; a decision file that exists for it is
/// reused, never recomputed. Otherwise: decide → the full-resolution pixel run and its audit (on
/// the lane thread, the engine's `develop` directly) → the decision file with its final status →
/// the row. SC6: the gate is the caller's ([`skip_reason`]); the row's stamped set is read
/// (L5); a pinned row (a person's cause, L8) keeps its pinned wide plate and pinned evening;
/// the finders run only when the shot's preset has `rollers` (L15); `cleanup.started` and
/// `cleanup.done` are logged.
pub fn decide_photo(
    store: &SqliteStore,
    inputs: &DecideInputs<'_>,
    spec: &RenderSpec,
    photo_id: i64,
    cause: &str,
    now: i64,
) -> Result<DecideOutcome> {
    let started = std::time::Instant::now();
    let Some(row) = StudioStore::photo_cleanup(store, photo_id)? else {
        return Ok(DecideOutcome::default());
    };
    let develop_source = store.photo_develop(photo_id)?.map(|d| d.source);
    let Some(source) = develop_source else {
        return Ok(DecideOutcome::default());
    };
    let set = set_of(store, Some(&row), now)?;
    let kinds = store.roller_kinds(set.id)?;
    let plates = store.plates(set.id)?;
    let wide = if row.pinned {
        row.wide_plate_id
    } else {
        current_plate(&plates)
    };
    let wide_plate = match wide {
        Some(id) => Some(DecidedRegistration {
            plate_id: id,
            outcome: store.registration(photo_id, id)?.map(|r| r.outcome),
        }),
        None => None,
    };
    // SC7 (MC-SR5, MC-SR11 §6): the set's newest contact-shadow calibration; a pinned row keeps
    // the revision it was decided with (none stays none).
    let calibration = match (row.pinned, row.calibration_rev) {
        (true, None) => None,
        (true, Some(rev)) => store.studio_calibration(set.id, Some(rev))?,
        (false, _) => store.studio_calibration(set.id, None)?,
    };
    let calibration_rev = calibration.as_ref().map(|c| c.rev);
    let settings = Settings::open(inputs.paths)?;
    let studio = &settings.studio;
    let photo = Store::photo(store, photo_id)?;
    let key_inputs = DecisionKeyInputs {
        analysis_key: spec.recipe.analysis_key.clone(),
        plate_id: None,
        plate_analysis_key: None,
        wide_plate_id: wide,
        roller_kinds: kinds.iter().map(|k| (k.id, k.rev)).collect(),
        calibration_rev,
        set_rev: set.rev,
        finders: finders()
            .iter()
            .map(|f| (f.id().to_owned(), f.version()))
            .collect(),
        methods: inputs
            .methods
            .iter()
            .map(|m| (m.name().to_owned(), m.version()))
            .collect(),
        registration: studio.registration.clone(),
        max_texture: studio.surround.max_texture,
        mask_trust: studio.mask.clone(),
        marks: row.marks.clone(),
        evening: psm_core::mechanisms::studio_cleanup::effective_evening(
            row.even_override,
            row.pinned_evening.filter(|_| row.pinned),
            set.even_background,
        ),
        preset: shot_preset(store, &photo, now)?,
    };
    let parts = applies_to(
        source,
        photo.classification,
        row.enabled,
        &key_inputs.preset,
    );
    if !parts.applies {
        return Ok(DecideOutcome::default());
    }
    let key = decision_key(&key_inputs);
    tracing::info!(
        target: "psm::studio",
        "cleanup.started photo={photo_id} set={} key={key} cause={cause}",
        set.id
    );
    let done = |decisions: &Decisions, hash: &str| {
        tracing::info!(
            target: "psm::studio",
            "cleanup.done photo={photo_id} status={} reasons={} found={} ms={} result={}",
            decisions.status.as_str(),
            reason_list(&decisions.reasons),
            decisions.regions.len(),
            started.elapsed().as_millis(),
            hash12(hash)
        );
    };
    let files = DerivedFiles(inputs.paths.clone());
    let raw = spec.raw.to_string_lossy().into_owned();
    if let Some(bytes) = files.read_decisions(&raw, hash12(&key))? {
        let hash = sha256_hex(&bytes);
        let decisions: Decisions = serde_json::from_slice(&bytes)
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        if decisions.decision_key == key {
            let changed = row.decision_key.as_deref() != Some(key.as_str())
                || row.result_hash.as_deref() != Some(hash.as_str());
            if changed {
                write_decided(
                    store,
                    inputs,
                    photo_id,
                    &decisions,
                    hash.clone(),
                    calibration_rev,
                    now,
                )?;
            }
            done(&decisions, &hash);
            return Ok(DecideOutcome {
                changed,
                ran: false,
            });
        }
    }
    // L15: the finders and marks only when the shot's preset has `rollers`.
    let (kinds, marks) = if parts.rollers {
        (kinds, row.marks.clone())
    } else {
        (Vec::new(), Vec::new())
    };
    let (image, subject) = photo_analysis(
        &files,
        inputs.analysis,
        &spec.raw,
        &spec.recipe.analysis_key,
    )?;
    let info = inputs.engine.raw_info(&spec.raw)?;
    let set_region = if parts.set_extension {
        if let (Some(points), Some(reg)) = (set.set_region.as_deref(), wide_plate.as_ref()) {
            if let Some(psm_core::domain::studio::RegistrationOutcome::Registered { h, .. }) =
                &reg.outcome
            {
                let plate = plates
                    .iter()
                    .find(|p| p.id == reg.plate_id)
                    .ok_or_else(|| Error::NotFound(format!("plate {}", reg.plate_id)))?;
                let plate_raw = PlateFiles(inputs.paths.clone()).path(&plate.file);
                let plate_info = inputs.engine.raw_info(&plate_raw)?;
                let (pw, ph) = plate_info.preview_size();
                let plate_key = analysis_key(&plate.raw_hash, &inputs.engine.identity()?, [pw, ph]);
                let plate_image = PlateFiles(inputs.paths.clone())
                    .read_analysis(plate, hash12(&plate_key))?
                    .ok_or_else(|| Error::InvalidData("wide plate analysis is missing".into()))?
                    .0;
                Some(carry(
                    points,
                    *h,
                    [plate_image.width, plate_image.height],
                    [image.width, image.height],
                ))
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };
    let shadow = shadow_ratio(&image, &subject, set_region.as_ref());
    let shadow_bytes = files.write_shadow(
        &raw,
        hash12(&key),
        image.width,
        image.height,
        &shadow.ratios,
    )?;
    let mut decisions = decisions_of(
        photo_id,
        &key,
        &image,
        &subject,
        [info.width, info.height],
        &kinds,
        &marks,
        &set.methods,
        inputs.methods,
        studio,
        wide_plate,
        set_region,
        key_inputs.evening,
        set.reference_white,
        shadow.surface,
        sha256_hex(&shadow_bytes),
        &calibration
            .as_ref()
            .map(|c| c.contact_shadow.clone())
            .unwrap_or_default(),
    );
    if parts.set_extension && wide.is_some() && decisions.set_region.is_none() {
        add_reason(&mut decisions, CheckReason::SetRegionUnknown);
    }
    if decisions.writes_pixels() {
        // F9 (L6, L15): the after-arrival run at full resolution, admitted as an output is.
        if !admits(0, estimate_peak_bytes(info.width, info.height)) {
            return Err(Error::InvalidData(format!(
                "a {} × {} develop exceeds the engine's memory budget",
                info.width, info.height
            )));
        }
        let full = RenderSpec {
            purpose: RenderPurpose::Output,
            ..spec.clone()
        };
        let (develop, _) = engine_requests(&full);
        let mut frame = inputs.engine.develop(&develop)?;
        let passed = apply_and_audit(
            photo_id,
            &mut frame,
            &decisions,
            inputs.methods,
            &image,
            &subject,
            seed_of(&key),
            studio.surround.max_texture,
            &shadow.ratios,
        )?;
        drop(frame);
        if !passed {
            add_reason(&mut decisions, CheckReason::OutsideZone);
        }
    }
    let bytes =
        serde_json::to_vec(&decisions).map_err(|error| Error::InvalidData(error.to_string()))?;
    let hash = sha256_hex(&bytes);
    files.write_decisions(&raw, hash12(&key), &bytes)?;
    write_decided(
        store,
        inputs,
        photo_id,
        &decisions,
        hash.clone(),
        calibration_rev,
        now,
    )?;
    done(&decisions, &hash);
    Ok(DecideOutcome {
        changed: true,
        ran: true,
    })
}

/// What one decision step did: whether the photo's row changed (the caller re-resolves it) and
/// whether a decision ran (not a reuse of the decision file its key already has; L21: only a
/// run is measured).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DecideOutcome {
    pub changed: bool,
    pub ran: bool,
}

fn write_decided(
    store: &SqliteStore,
    inputs: &DecideInputs<'_>,
    photo_id: i64,
    decisions: &Decisions,
    result_hash: String,
    calibration_rev: Option<i64>,
    now: i64,
) -> Result<()> {
    let engine = serde_json::to_string(&inputs.engine.identity()?)
        .map_err(|error| Error::InvalidData(error.to_string()))?;
    store.cleanup_decided(
        photo_id,
        &CleanupDecided {
            decision_key: decisions.decision_key.clone(),
            result_hash,
            status: decisions.status,
            reasons: decisions.reasons.clone(),
            found: decisions.regions.iter().map(found_of).collect(),
            methods: decisions.regions.iter().map(|r| r.method.clone()).collect(),
            plate_id: None,
            wide_plate_id: decisions.wide_plate.as_ref().map(|w| w.plate_id),
            calibration_rev,
            engine,
        },
        now,
    )
}

/// What a cleaned render needs besides the frame (L7): the decisions whose file hash is the
/// spec's `studio_cleanup`, and the photo's analysis rendition and Subject mask.
pub struct CleanupRender {
    pub decisions: Decisions,
    pub image: AnalysisRendition,
    pub subject: Mask,
    pub max_texture: f64,
    pub shadow: Vec<u16>,
}

/// The current registered wide plate for filling a following photo's frame edge.
pub fn wide_plate_for_frame(
    store: &SqliteStore,
    paths: &AppPaths,
    photo_id: i64,
) -> Result<
    Option<(
        std::path::PathBuf,
        psm_core::domain::studio::PlateRegistration,
    )>,
> {
    let Some(row) = StudioStore::photo_cleanup(store, photo_id)? else {
        return Ok(None);
    };
    let set_id = match row.set_id {
        Some(id) => Some(id),
        None => store
            .studio_sets()?
            .into_iter()
            .find(|s| s.active)
            .map(|s| s.id),
    };
    let Some(set_id) = set_id else {
        return Ok(None);
    };
    let plates = store.plates(set_id)?;
    let plate_id = if row.pinned {
        row.wide_plate_id
    } else {
        current_plate(&plates)
    };
    let Some(id) = plate_id else {
        return Ok(None);
    };
    let plate = plates.into_iter().find(|p| p.id == id);
    let registration = store.registration(photo_id, id)?;
    Ok(match (plate, registration) {
        (Some(plate), Some(registration))
            if matches!(
                registration.outcome,
                psm_core::domain::studio::RegistrationOutcome::Registered { .. }
            ) =>
        {
            Some((PlateFiles(paths.clone()).path(&plate.file), registration))
        }
        _ => None,
    })
}

/// L7: `None` for a spec whose clean-up is `"off"`. Otherwise the photo's decision file, used
/// only when its SHA-256 equals the spec's `studio_cleanup`; a mismatch or a missing file fails
/// the render (a durable request retries). The analysis files are read, not recomputed (made
/// once if they went missing).
pub fn cleanup_render(
    store: &SqliteStore,
    paths: &AppPaths,
    analysis: &dyn Analysis,
    photo_id: i64,
    spec: &RenderSpec,
) -> Result<Option<CleanupRender>> {
    if spec.studio_cleanup == psm_core::services::develop::CLEANUP_OFF {
        return Ok(None);
    }
    let cleanup_row = StudioStore::photo_cleanup(store, photo_id)?;
    let key = cleanup_row
        .as_ref()
        .and_then(|row| row.decision_key.clone())
        .ok_or_else(|| Error::InvalidData(format!("photo {photo_id} has no decisions")))?;
    let files = DerivedFiles(paths.clone());
    let raw = spec.raw.to_string_lossy().into_owned();
    let bytes = files
        .read_decisions(&raw, hash12(&key))?
        .ok_or_else(|| Error::InvalidData(format!("photo {photo_id}: decision file missing")))?;
    if sha256_hex(&bytes) != spec.studio_cleanup {
        return Err(Error::InvalidData(format!(
            "photo {photo_id}: the decision file does not match the render's clean-up"
        )));
    }
    let decisions: Decisions =
        serde_json::from_slice(&bytes).map_err(|error| Error::InvalidData(error.to_string()))?;
    let (image, subject) = if decisions.writes_pixels() {
        photo_analysis(&files, analysis, &spec.raw, &spec.recipe.analysis_key)?
    } else {
        (
            AnalysisRendition {
                width: 0,
                height: 0,
                pixels: Vec::new(),
            },
            Mask {
                width: 0,
                height: 0,
                pixels: Vec::new(),
            },
        )
    };
    let max_texture = Settings::open(paths)?.studio.surround.max_texture;
    let shadow = if decisions.writes_pixels() {
        let (shadow, shadow_bytes) = files
            .read_shadow(&raw, hash12(&key))?
            .ok_or_else(|| Error::InvalidData(format!("photo {photo_id}: shadow field missing")))?;
        if sha256_hex(&shadow_bytes) != decisions.shadow_hash {
            return Err(Error::InvalidData(format!(
                "photo {photo_id}: shadow field changed"
            )));
        }
        shadow
    } else {
        Vec::new()
    };
    Ok(Some(CleanupRender {
        decisions,
        image,
        subject,
        max_texture,
        shadow,
    }))
}

// ---- SC7 (book `10L` MC-SR5; `10M` MC-SR10 §5; N14): the calibrations' reads and pixel work

/// SC7: what `StudioService`'s calibrations read and measure in this app — a native photo's
/// analysis files (made once when missing), the wide plate's analysis rendition, and
/// `imaging::studio::calibrate`.
pub struct AppCalibration {
    pub store: Arc<SqliteStore>,
    pub paths: AppPaths,
    pub engine: Arc<dyn DevelopEngine>,
    pub analysis: Arc<dyn Analysis>,
}

impl AppCalibration {
    pub fn of(app: &App) -> Self {
        Self {
            store: app.store.clone(),
            paths: app.paths.clone(),
            engine: app.develop.engine(),
            analysis: app.develop.analysis(),
        }
    }
}

impl psm_core::services::studio::CalibrationSource for AppCalibration {
    fn photo_analysis(&self, photo_id: i64) -> Result<(AnalysisRendition, Mask)> {
        let develop = self.store.photo_develop(photo_id)?;
        let key = develop
            .filter(|d| d.source == psm_core::domain::develop::DevelopSource::Native)
            .and_then(|d| d.analysis_key)
            .ok_or_else(|| {
                Error::InvalidValue("calibration needs a photo the app develops".into())
            })?;
        let photo = Store::photo(self.store.as_ref(), photo_id)?;
        photo_analysis(
            &DerivedFiles(self.paths.clone()),
            self.analysis.as_ref(),
            std::path::Path::new(&photo.raw_path),
            &key,
        )
    }

    fn plate_analysis(&self, plate: &psm_core::domain::studio::Plate) -> Result<AnalysisRendition> {
        let files = PlateFiles(self.paths.clone());
        let raw = files.path(&plate.file);
        let (w, h) = self.engine.raw_info(&raw)?.preview_size();
        let key = analysis_key(&plate.raw_hash, &self.engine.identity()?, [w, h]);
        if let Some((image, _)) = files.read_analysis(plate, hash12(&key))? {
            return Ok(image);
        }
        let image = self.analysis.rendition(&raw)?;
        let mask = self.analysis.subject_mask(&image)?;
        files.write_analysis(plate, hash12(&key), &image, &mask)?;
        Ok(image)
    }

    fn measure_roller(
        &self,
        image: &AnalysisRendition,
        mask: &Mask,
    ) -> psm_core::domain::studio::RollerMeasure {
        calibrate::measure_roller(image, mask)
    }

    fn fit_contact_shadow(&self, shots: &[(AnalysisRendition, Mask)]) -> ContactShadow {
        calibrate::fit_contact_shadow(shots)
    }

    fn measure_white(
        &self,
        image: &AnalysisRendition,
        outline: Option<&[[f64; 2]]>,
    ) -> ([f64; 3], [f64; 3]) {
        let size = [image.width, image.height];
        let region = match outline {
            Some(points) => carry(points, IDENTITY, size, size),
            None => Region::rect(image.width, image.height, 0, 0, image.width, image.height),
        };
        let white = calibrate::measure_white(image, &region);
        (white, calibrate::white_spread(image, &region, white))
    }
}

const IDENTITY: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// `roller_kind_calibrate(kind_id, photo_id)` (the Tauri command's body).
pub fn roller_kind_calibrate(
    app: &App,
    kind_id: i64,
    photo_id: i64,
) -> Result<psm_core::domain::studio::StudioView> {
    service_of_app(app).roller_kind_calibrate(kind_id, photo_id, &AppCalibration::of(app))
}

/// `contact_shadow_calibrate(photo_ids)` (the Tauri command's body).
pub fn contact_shadow_calibrate(
    app: &App,
    photo_ids: &[i64],
) -> Result<psm_core::domain::studio::StudioView> {
    service_of_app(app).contact_shadow_calibrate(photo_ids, &AppCalibration::of(app))
}

/// `reference_white_measure()` (the Tauri command's body).
pub fn reference_white_measure(app: &App) -> Result<psm_core::domain::studio::StudioView> {
    service_of_app(app).reference_white_measure(&AppCalibration::of(app))
}

/// `plate_copy` (target = the plate id).
pub struct PlateCopyJob {
    pub studio: Arc<dyn StudioStore>,
    pub files: PlateFiles,
    pub engine: Arc<dyn DevelopEngine>,
    pub develop: Arc<crate::develop::DevelopRuntime>,
}

impl JobHandler for PlateCopyJob {
    fn run(&self, job: &Job, now: i64) -> Result<()> {
        let id: i64 = job
            .target
            .parse()
            .map_err(|_| Error::InvalidData(format!("plate_copy target {}", job.target)))?;
        let plate = self
            .studio
            .plate(id)?
            .ok_or_else(|| Error::NotFound(format!("plate {id}")))?;
        let source = self
            .studio
            .plate_source(id)?
            .ok_or_else(|| Error::NotFound(format!("plate {id} source")))?;
        let (target, written) =
            self.files
                .copy_in(std::path::Path::new(&source), &plate.file, &plate.raw_hash)?;
        tracing::info!(
            target: "psm::studio",
            "plate.copied plate={id} written={written} file={}",
            plate.file
        );
        if plate.camera_key.is_none() {
            match self.engine.raw_info(&target) {
                Ok(info) => self.studio.set_plate_camera(
                    id,
                    Some(&camera_key(info.make.as_deref(), info.model.as_deref())),
                    info.f35,
                )?,
                Err(error) => {
                    tracing::info!(target: "psm::studio", %error, "plate.raw_info_unavailable plate={id}");
                }
            }
        }
        // The plate uses the same neutral rendition and Subject-mask contract as a photo.
        // SC1 can run with no engine; in that case registration will make these on demand.
        if let (Ok(info), Ok(identity)) = (self.engine.raw_info(&target), self.engine.identity()) {
            let (w, h) = info.preview_size();
            let key = analysis_key(&plate.raw_hash, &identity, [w, h]);
            if self.files.read_analysis(&plate, hash12(&key))?.is_none() {
                let analysis = self.develop.analysis();
                let rendition = analysis.rendition(&target)?;
                let mask = analysis.subject_mask(&rendition)?;
                self.files
                    .write_analysis(&plate, hash12(&key), &rendition, &mask)?;
            }
        }
        // A new plate owns new coordinates: replace the old outline, even if this one has no
        // connected white set. The person can draw the outline later.
        let outline = if let (Ok(info), Ok(identity)) =
            (self.engine.raw_info(&target), self.engine.identity())
        {
            let (w, h) = info.preview_size();
            let key = analysis_key(&plate.raw_hash, &identity, [w, h]);
            self.files
                .read_analysis(&plate, hash12(&key))?
                .and_then(|(image, _)| find_set_region(&image))
        } else {
            None
        };
        self.studio
            .studio_set_outline(plate.set_id, outline.as_deref())?;
        // A new wide plate causes only following native photos to be registered to it.
        self.studio.queue_following_registrations(id, now)?;
        Ok(())
    }
}
