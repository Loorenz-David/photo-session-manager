//! Lines, values and the delivered WebP (master plan illustrator §5 DI1, DI2, DI3.7). Every
//! number comes from the item's field values at render time (HD1); every line end comes from the
//! drawing's silhouette, the spots answer or the photographer's points (HD3); the WebP is derived
//! and rebuilt whenever a value or a point changes.

use std::collections::{BTreeMap, HashMap, HashSet};

use psm_core::{
    Error, Result,
    domain::{
        attribute::{AiStatus, CoreType},
        composition::{CompositionKind, CompositionValues, Flip},
        dimension_guide::{DimensionGuide, GuideLine},
        illustration::{CheckOutcome, DrawingSource, IllustrationDrawing, IllustrationState},
    },
    mechanisms::lengths,
    ports::store::StoreTx,
};
use psm_illustrate::{
    clear::{Cleared, clear_white},
    compose::{ComposeOptions, Frame, compose},
    encode::{MAX_COLOURS, reduce_colours, webp_lossless},
    frame::{DrawingFrame, frame_drawing, framed_size, map_point, unmap_point},
    label::cm_label,
    layer::{DrawnLine, stacked_rows},
    lines::{
        Ends, LineSpec, NormEnds, Origin, PartEnds, PartsPlacement, PartsUnplaced, Placement, Rule,
        Side, SpotRef, Unplaced, place, place_parts,
    },
    mask::Mask,
    measured::{Scale, ScaleSource, SpotEnd, complete, correct, scale_of},
    spots::{PartsQuestion, SpotMap, split_span},
};
use rusqlite::OptionalExtension;
use serde_json::{Value as Json, json};

use crate::store::db;

/// The reason a code drawing's views carry (design §2).
pub fn code_reason(why: &str) -> String {
    format!("Drawn without style — {why}")
}

/// LF.2: the plain words for why no AI drawing could be made (a gate reason, or the style
/// call's failure text); a provider text mentioning credit or quota reads "No AI credit left".
pub fn plain_failure(why: &str) -> String {
    match why {
        "no key" => "No AI key is set".into(),
        "day limit" => "The day's AI limit is reached".into(),
        "cost limit" => "The run's AI cost limit is reached".into(),
        "price missing" => "The drawing model has no price".into(),
        "offline" => "Offline".into(),
        _ if why.to_ascii_lowercase().contains("credit")
            || why.to_ascii_lowercase().contains("quota") =>
        {
            "No AI credit left".into()
        }
        _ => format!(
            "The AI drawing failed: {}",
            why.strip_prefix("the style call failed: ").unwrap_or(why)
        ),
    }
}
#[cfg(test)]
mod uca_failure_tests {
    use super::plain_failure;
    #[test]
    fn uca_c2e_plain_failure_words() {
        for (input, expected) in [
            ("no key", "No AI key is set"),
            ("day limit", "The day's AI limit is reached"),
            ("cost limit", "The run's AI cost limit is reached"),
            ("price missing", "The drawing model has no price"),
            ("offline", "Offline"),
            (
                "the style call failed: You have no CREDITS remaining",
                "No AI credit left",
            ),
            (
                "the style call failed: insufficient_quota",
                "No AI credit left",
            ),
            (
                "the style call failed: server error",
                "The AI drawing failed: server error",
            ),
        ] {
            assert_eq!(plain_failure(input), expected);
        }
    }
}
/// DI3.3: the backstop's reason.
pub const BACKSTOP_REASON: &str = "The drawing's shape differs from the photo";
/// DI3.5: no cut-out and no style.
pub const NO_CUTOUT_REASON: &str = "The piece could not be cut out of the photo";
/// CS.1 (UCc): no cut-out, so no style call; the run fails with this reason.
pub const NO_PIECE_REASON: &str = "Could not find the piece in the photo";
/// CS.2 (UCc): the backstop's reason when the drawing's position or fill differs from the photo.
pub const PLACEMENT_REASON: &str = "The drawing's position or size differs from the photo";
/// DI1.5: a value whose unit has no declared length.
pub const UNKNOWN_UNIT: &str = "unknown unit";

/// DI3.6: the check could not run.
pub fn not_checked_reason(why: &str) -> String {
    format!("The drawing could not be checked: {why}")
}

/// 08D §7.1: what a `needs points` card asks for.
pub fn show_where(name: &str) -> String {
    format!("Show where \"{name}\" is")
}

/// A guide line as the engine's spec (serde-identical, §5 DI2.1), its id = the line's id.
pub fn line_spec(line: &GuideLine) -> LineSpec {
    let mut value = serde_json::to_value(&line.spec).unwrap_or(Json::Null);
    if let Some(object) = value.as_object_mut() {
        object.insert("id".into(), json!(line.id.to_string()));
    }
    let mut spec = serde_json::from_value(value).unwrap_or(LineSpec {
        id: line.id.to_string(),
        rule: Rule::Extent,
        side: psm_illustrate::lines::Side::Bottom,
        beside: false,
        moved: false,
        row: 0,
        direction: psm_illustrate::lines::Direction::Straight,
        flip: false,
        placement: psm_illustrate::lines::LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    });
    spec.placement = match line.spec.placement() {
        psm_core::domain::dimension_guide::LinePlacement::Outside => {
            psm_illustrate::lines::LinePlacement::Outside
        }
        psm_core::domain::dimension_guide::LinePlacement::Across => {
            psm_illustrate::lines::LinePlacement::Across
        }
    };
    spec.across_height = line.spec.across_height();
    spec
}

pub const DEAD_ZONE_TENTHS: (u32, u32) = (4, 6);

fn same_axis(a: Side, b: Side) -> bool {
    matches!(
        (a, b),
        (Side::Left | Side::Right, Side::Left | Side::Right)
            | (Side::Top | Side::Bottom, Side::Top | Side::Bottom)
    )
}

/// The reach of the whole piece on the line's cross axis.
pub fn reach(mask: &Mask, fallback: Side) -> Option<f64> {
    let b = mask.bbox()?;
    match fallback {
        Side::Left | Side::Right => {
            let k = ((b.y1 - b.y0) as f64 * 0.02).round() as u32;
            let mut sum = 0u64;
            let mut count = 0u64;
            for y in b.y0..=b.y0 + k {
                for x in b.x0..=b.x1 {
                    if mask.get(x, y) {
                        sum += x as u64;
                        count += 1;
                    }
                }
            }
            (count > 0).then(|| sum as f64 / count as f64)
        }
        Side::Top | Side::Bottom => {
            let spans: Vec<Option<u32>> = (b.y0..=b.y1)
                .map(|y| {
                    let first = (b.x0..=b.x1).find(|&x| mask.get(x, y))?;
                    let last = (b.x0..=b.x1).rev().find(|&x| mask.get(x, y))?;
                    Some(last - first)
                })
                .collect();
            let maxspan = spans.iter().flatten().copied().max()?;
            let tolerance = 1u32.max(((b.x1 - b.x0) as f64 * 0.02).round() as u32);
            let rows: Vec<u32> = spans
                .iter()
                .enumerate()
                .filter_map(|(i, span)| {
                    span.filter(|&s| s >= maxspan.saturating_sub(tolerance))
                        .map(|_| b.y0 + i as u32)
                })
                .collect();
            (!rows.is_empty())
                .then(|| rows.iter().map(|&y| y as f64).sum::<f64>() / rows.len() as f64)
        }
    }
}

/// Choose the side from an extent's reach or from the ends that were actually placed.
pub fn landed_side(mask: &Mask, spec: &LineSpec, placed: &Placed) -> Side {
    let fallback = spec.side;
    let Some(b) = mask.bbox() else {
        return fallback;
    };
    let p = match placed {
        Placed::One(Placement::Placed(ends))
            if matches!(spec.rule, Rule::Extent) && ends.origin == Origin::Rule =>
        {
            reach(mask, fallback)
        }
        Placed::One(Placement::Placed(ends)) => Some(match fallback {
            Side::Left | Side::Right => (ends.a.0 + ends.b.0) / 2.0,
            Side::Top | Side::Bottom => (ends.a.1 + ends.b.1) / 2.0,
        }),
        Placed::Parts {
            placement: PartsPlacement::Placed(ends),
            ..
        } if !ends.is_empty() => {
            let a = ends.first().unwrap().a;
            let z = ends.last().unwrap().b;
            Some(match fallback {
                Side::Left | Side::Right => (a.0 + z.0) / 2.0,
                Side::Top | Side::Bottom => (a.1 + z.1) / 2.0,
            })
        }
        _ => None,
    };
    let Some(p) = p else { return fallback };
    let (lo, hi, low, high) = match fallback {
        Side::Left | Side::Right => (b.x0 as f64, b.x1 as f64, Side::Left, Side::Right),
        Side::Top | Side::Bottom => (b.y0 as f64, b.y1 as f64, Side::Top, Side::Bottom),
    };
    let w = hi - lo;
    if w == 0.0 {
        return fallback;
    }
    let d = p - lo;
    if 10.0 * d < DEAD_ZONE_TENTHS.0 as f64 * w {
        low
    } else if 10.0 * d > DEAD_ZONE_TENTHS.1 as f64 * w {
        high
    } else {
        fallback
    }
}

pub fn land(mut spec: LineSpec, side: Side) -> LineSpec {
    if spec.beside && same_axis(spec.side, side) && spec.side != side {
        spec.side = side;
        spec.moved = true;
        spec.number_side = match spec.number_side {
            Some(psm_illustrate::lines::NumberSide::Left) => {
                Some(psm_illustrate::lines::NumberSide::Right)
            }
            Some(psm_illustrate::lines::NumberSide::Right) => {
                Some(psm_illustrate::lines::NumberSide::Left)
            }
            Some(psm_illustrate::lines::NumberSide::Above) => {
                Some(psm_illustrate::lines::NumberSide::Below)
            }
            Some(psm_illustrate::lines::NumberSide::Below) => {
                Some(psm_illustrate::lines::NumberSide::Above)
            }
            None => None,
        };
    }
    spec
}

/// The lines of one view, in guide order.
pub fn view_lines(guide: &DimensionGuide, view_id: i64) -> Vec<GuideLine> {
    let mut lines: Vec<GuideLine> = guide
        .lines
        .iter()
        .filter(|l| l.view_id == view_id)
        .cloned()
        .collect();
    lines.sort_by_key(|l| (l.position, l.id));
    lines
}

/// GS.7: the canonical text of a view's effective lines, `[{line_id, dimension_id, spec}]` in
/// order; compared with the one stored at the illustration's last compose.
pub fn lines_snapshot(lines: &[GuideLine]) -> String {
    Json::Array(lines.iter().map(line_entry).collect()).to_string()
}

pub fn line_entry(line: &GuideLine) -> Json {
    json!({"line_id": line.id, "dimension_id": line.dimension_id, "spec": line.spec})
}

/// A line's measured meaning, excluding where its strokes are drawn.
pub fn side_free(spec: &Json) -> Json {
    let mut value = spec.clone();
    if let Some(fields) = value.as_object_mut() {
        for key in ["beside", "side", "row", "number_side"] {
            fields.remove(key);
        }
    }
    value
}

pub fn has_value(guide: &DimensionGuide, line: &GuideLine, values: &ValuesSnapshot) -> bool {
    let keys = line_keys(guide, line);
    !keys.is_empty() && keys.iter().all(|key| values.contains_key(key))
}

pub fn line_required(guide: &DimensionGuide, line: &GuideLine) -> bool {
    let ids = if line.spec.is_sum() {
        &line.spec.sum_of
    } else {
        std::slice::from_ref(&line.dimension_id)
    };
    ids.iter()
        .any(|id| guide.dimensions.iter().any(|d| d.id == *id && d.required))
}

pub fn stored_not_on_piece(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
) -> Result<Json> {
    let text: Option<String> = conn
        .query_row(
            "SELECT not_on_piece FROM illustrations WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![session_id, view_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    Ok(text
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({})))
}

pub fn store_not_on_piece(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
    marks: &Json,
) -> Result<()> {
    conn.execute(
        "UPDATE illustrations SET not_on_piece=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id, marks.to_string()],
    )
    .map_err(db)?;
    Ok(())
}

pub fn kept_not_on_piece(marks: &Json, lines: &[GuideLine]) -> Json {
    let mut kept = serde_json::Map::new();
    for line in lines {
        let key = line.id.to_string();
        if marks.get(&key) == Some(&line_entry(line)) {
            kept.insert(key, line_entry(line));
        }
    }
    Json::Object(kept)
}

pub fn not_on_piece_lines(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    marks: &Json,
) -> HashSet<i64> {
    lines
        .iter()
        .filter(|line| {
            !line_required(guide, line) && marks.get(line.id.to_string()) == Some(&line_entry(line))
        })
        .map(|line| line.id)
        .collect()
}

pub fn counts(
    guide: &DimensionGuide,
    line: &GuideLine,
    values: &ValuesSnapshot,
    marked: &HashSet<i64>,
) -> bool {
    has_value(guide, line, values) && !marked.contains(&line.id)
}

pub fn counted_lines(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    values: &ValuesSnapshot,
    marked: &HashSet<i64>,
) -> Vec<GuideLine> {
    lines
        .iter()
        .filter(|l| counts(guide, l, values, marked))
        .cloned()
        .collect()
}

/// GS.7: the lines snapshot of the (session, view) illustration at its last compose (`''` when
/// written before IC2, or no row).
pub fn stored_lines_snapshot(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
) -> Result<String> {
    Ok(conn
        .query_row(
            "SELECT lines_snapshot FROM illustrations WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![session_id, view_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?
        .unwrap_or_default())
}

/// GS.7: stores the lines snapshot of the (session, view) illustration.
pub fn store_lines_snapshot(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
    snapshot: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE illustrations SET lines_snapshot=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id, snapshot],
    )
    .map_err(db)?;
    Ok(())
}

pub fn stored_export_shape(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
) -> Result<Option<super::config::ExportShape>> {
    let name: Option<String> = conn
        .query_row(
            "SELECT export_shape FROM illustrations WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![session_id, view_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    Ok(name.map(|name| {
        super::config::ExportShape::from_name(&name).unwrap_or(super::config::ExportShape::AsDrawn)
    }))
}

pub fn store_export_shape(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
    shape: super::config::ExportShape,
) -> Result<()> {
    conn.execute(
        "UPDATE illustrations SET export_shape=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id, shape.as_str()],
    )
    .map_err(db)?;
    Ok(())
}

/// FR.1 (UCe): the view's stored framing (`None`: none, or a value that no longer parses).
pub fn stored_framing(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
) -> Result<Option<CompositionValues>> {
    let text: Option<Option<String>> = conn
        .query_row(
            "SELECT framing FROM illustrations WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![session_id, view_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    Ok(text
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok()))
}

/// FR.1 / FR.3 (UCe): writes the view's framing (`None` clears it).
pub fn store_framing(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
    framing: Option<&CompositionValues>,
) -> Result<()> {
    let text = framing
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    conn.execute(
        "UPDATE illustrations SET framing=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id, text],
    )
    .map_err(db)?;
    Ok(())
}

/// FR.1 (UCe): a framing (JSON of `CompositionValues`) checked on the drawing's frame (the
/// stored drawing PNG's width × height) by `mechanisms::composition::validate`; a split is
/// refused. Every refusal is `invalid_value`.
pub fn parse_framing(text: &str, size: (u32, u32)) -> Result<CompositionValues> {
    let values: CompositionValues =
        serde_json::from_str(text).map_err(|e| Error::InvalidValue(format!("framing: {e}")))?;
    if values.kind != CompositionKind::Normal {
        return Err(Error::InvalidValue("framing: split".into()));
    }
    psm_core::mechanisms::composition::validate(
        &values,
        psm_core::domain::composition::Frame {
            w: i64::from(size.0),
            h: i64::from(size.1),
        },
        Default::default(),
    )
    .map_err(|code| Error::InvalidValue(format!("framing: {code}")))?;
    Ok(values)
}

/// FR.1 → the engine's frame (HD7: the engine knows no `psm-*` type).
pub fn drawing_frame(values: &CompositionValues) -> DrawingFrame {
    DrawingFrame {
        quarter_turns: values.quarter_turns,
        flip_horizontal: values.flip == Flip::Horizontal,
        straighten: values.straighten,
        rect: (values.rect.x, values.rect.y, values.rect.w, values.rect.h),
    }
}

/// LA6 (f) (CR36): the drawn layout a delivered file composed now has. Raise it when a change to
/// the drawn layout must reach unpublished drawings: it is part of the sheet key (MC-DI11), so the
/// next scan recomposes every settled drawing of an unpublished session once, with no call.
/// DS7: 4, the drawing sheet.
pub const LAYOUT_VERSION: i64 = 4;

/// LA6 (f): the layout version the view's stored WebP was composed with (rows from before read 0).
pub fn stored_layout_version(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
) -> Result<Option<i64>> {
    conn.query_row(
        "SELECT layout_version FROM illustrations WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(db)
}

/// LA6 (f): written with every composed WebP, in the same transaction.
pub fn store_layout_version(
    conn: &rusqlite::Connection,
    session_id: i64,
    view_id: i64,
    version: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE illustrations SET layout_version=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![session_id, view_id, version],
    )
    .map_err(db)?;
    Ok(())
}

/// LA6 (g) (CR36): the placements of a settled drawing with no call: the stored geometry for the
/// lines that have an entry in it, and the rule (`place_lines` with no model answer, the human
/// points kept) for the others (a sum line the update added has none). MV.2 (UCc): the stored
/// model points are checked against the values of now (a value recomposition corrects them).
pub fn settled_placements(
    geometry: &str,
    silhouette: &Mask,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<(LineSpec, Placed)> {
    let placed = settled_unmeasured(geometry, silhouette, guide, lines, human, values);
    measure_lines(
        silhouette,
        guide,
        lines,
        placed,
        &SpotMap::new(),
        human,
        values,
    )
    .0
}

fn settled_unmeasured(
    geometry: &str,
    silhouette: &Mask,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<(LineSpec, Placed)> {
    let stored: Json = serde_json::from_str(geometry).unwrap_or(Json::Null);
    let kept = placements_from(&stored, lines);
    if lines.iter().all(|line| {
        let id = line.id.to_string();
        !stored[&id].is_null() && (!line.spec.is_beside() || !stored[&id]["side"].is_null())
    }) {
        return kept;
    }
    let fresh = place_lines(
        silhouette,
        guide,
        lines,
        &SpotMap::new(),
        &ModelParts::new(),
        human,
        values,
    );
    kept.into_iter()
        .zip(fresh)
        .zip(lines)
        .map(|((kept, fresh), line)| {
            if stored[&kept.0.id].is_null() {
                fresh
            } else if line.spec.is_beside() && stored[&kept.0.id]["side"].is_null() {
                if matches!(kept.0.rule, Rule::Extent)
                    && matches!(
                        &kept.1,
                        Placed::One(Placement::Placed(Ends {
                            origin: Origin::Rule,
                            ..
                        }))
                    )
                {
                    fresh
                } else {
                    let side = landed_side(silhouette, &kept.0, &kept.1);
                    (land(kept.0, side), kept.1)
                }
            } else {
                kept
            }
        })
        .collect()
}

/// The field key a line shows.
pub fn line_key(guide: &DimensionGuide, line: &GuideLine) -> Option<String> {
    guide
        .dimensions
        .iter()
        .find(|d| d.id == line.dimension_id)
        .map(|d| d.attribute_key.clone())
}
pub fn line_keys(guide: &DimensionGuide, line: &GuideLine) -> Vec<String> {
    let ids: Vec<i64> = if line.spec.is_sum() {
        line.spec.sum_of.clone()
    } else {
        vec![line.dimension_id]
    };
    ids.into_iter()
        .filter_map(|id| {
            guide
                .dimensions
                .iter()
                .find(|d| d.id == id)
                .map(|d| d.attribute_key.clone())
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub enum SumValue {
    Missing(Vec<String>),
    UnknownUnit,
    Cm(f64),
}
pub fn dimension_name(
    guide: &DimensionGuide,
    dimension_id: i64,
    labels: &HashMap<String, String>,
) -> String {
    guide
        .dimensions
        .iter()
        .find(|d| d.id == dimension_id)
        .map(|d| {
            d.label
                .clone()
                .or_else(|| labels.get(&d.attribute_key).cloned())
                .unwrap_or_else(|| d.attribute_key.clone())
        })
        .unwrap_or_default()
}
pub fn sum_name(
    guide: &DimensionGuide,
    line: &GuideLine,
    labels: &HashMap<String, String>,
) -> String {
    line.spec
        .sum_of
        .iter()
        .map(|id| dimension_name(guide, *id, labels))
        .collect::<Vec<_>>()
        .join(" + ")
}

/// The name shown to the photographer for a guide line.
pub fn line_name(
    guide: &DimensionGuide,
    line: &GuideLine,
    labels: &HashMap<String, String>,
) -> String {
    if line.spec.is_sum() {
        return sum_name(guide, line, labels);
    }
    dimension_name(guide, line.dimension_id, labels)
}
pub fn sum_value(
    guide: &DimensionGuide,
    line: &GuideLine,
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
    labels: &HashMap<String, String>,
) -> SumValue {
    let mut missing = Vec::new();
    let mut unknown = false;
    let mut total = 0.0;
    for id in &line.spec.sum_of {
        let Some(d) = guide.dimensions.iter().find(|d| d.id == *id) else {
            continue;
        };
        let Some(value) = values.get(&d.attribute_key) else {
            missing.push(dimension_name(guide, *id, labels));
            continue;
        };
        if value.is_string() || value.is_array() {
            let entries = lengths::entries_cm(value);
            if entries.is_empty() {
                missing.push(dimension_name(guide, *id, labels));
            } else {
                total += entries.iter().sum::<f64>();
            }
        } else if let (Some(text), Some(unit)) = (value["value"].as_str(), value["unit"].as_str()) {
            if let (Ok(number), Some(dmm)) = (
                text.parse::<f64>(),
                lengths
                    .get(&d.attribute_key)
                    .and_then(|v| v.get(unit))
                    .and_then(Json::as_u64),
            ) {
                total += number * dmm as f64 / 100.0;
            } else {
                unknown = true;
            }
        } else {
            missing.push(dimension_name(guide, *id, labels));
        }
    }
    if !missing.is_empty() {
        SumValue::Missing(missing)
    } else if unknown {
        SumValue::UnknownUnit
    } else {
        SumValue::Cm(total)
    }
}

/// The photographer's points of an illustration, by line id (normalised 0..1 of the drawing).
pub fn human_points(text: &str) -> HashMap<String, NormEnds> {
    serde_json::from_str(text).unwrap_or_default()
}

/// One line placed (DI2, LC6 (f)): a single segment, or a parts line's segments with the
/// model's sorted parts it was placed from (`None`: none found, the call could not run, or the
/// parts were dropped by a count change, LC7 (c)).
#[derive(Debug, Clone, PartialEq)]
pub enum Placed {
    One(Placement),
    Parts {
        placement: PartsPlacement,
        model: Option<Vec<PartEnds>>,
    },
}

impl Placed {
    pub fn is_placed(&self) -> bool {
        matches!(
            self,
            Self::One(Placement::Placed(_))
                | Self::Parts {
                    placement: PartsPlacement::Placed(_),
                    ..
                }
        )
    }
}

/// The model's sorted parts per parts line (by line id).
pub type ModelParts = HashMap<String, Vec<PartEnds>>;

/// LC6 (d), (e): the accepted parts of one spots answer, by `(part name, side)`.
pub type FoundParts = BTreeMap<(String, String), Vec<PartEnds>>;

/// A side as the spots call and its answer name it.
pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::Right => "right",
    }
}

/// LC7 (a): the human points key of part `i` (1-based) of a parts line.
pub fn part_key(line_id: &str, i: usize) -> String {
    format!("{line_id}:{i}")
}

/// LC6 (c): `m`, the entries of the line's field now (0 without a value).
pub fn part_count(guide: &DimensionGuide, line: &GuideLine, values: &ValuesSnapshot) -> usize {
    line_key(guide, line)
        .and_then(|key| values.get(&key))
        .map_or(0, |value| lengths::entries_cm(value).len())
}

/// LC7 (a): the human points of parts 1..=m of a line (a key past `m` is ignored).
pub fn part_humans(
    human: &HashMap<String, NormEnds>,
    line_id: &str,
    m: usize,
) -> Vec<Option<NormEnds>> {
    (1..=m)
        .map(|i| human.get(&part_key(line_id, i)).copied())
        .collect()
}

/// DI2.7 precedence per line: human, else the model's spots, else the rule; a parts line by
/// `place_parts` with the model's parts of that line and its `m` entries (LC6 (f)); PM.3: one
/// model span where `m ≥ 2` parts are expected is split in the proportions of the entries' cm
/// (the stored `model` keeps the span). MV (UCc): the measured values then check and complete
/// the model points (`measure_lines`).
pub fn place_lines(
    silhouette: &Mask,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    spots: &SpotMap,
    parts: &ModelParts,
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<(LineSpec, Placed)> {
    place_lines_measured(silhouette, guide, lines, spots, parts, human, values).0
}

/// `place_lines` with the lines MV changed (for the run's `illustrator.measured` log).
pub fn place_lines_measured(
    silhouette: &Mask,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    spots: &SpotMap,
    parts: &ModelParts,
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> (Vec<(LineSpec, Placed)>, Vec<Measured>) {
    let placed: Vec<(LineSpec, Placed)> = lines
        .iter()
        .map(|line| {
            let spec = line_spec(line);
            let placed = if matches!(spec.rule, Rule::Parts { .. }) {
                let m = part_count(guide, line, values);
                let model = parts.get(&spec.id).cloned();
                let split = match model.as_deref() {
                    Some([span]) if m >= 2 => {
                        Some(split_span(*span, &part_entries_cm(guide, line, values)))
                    }
                    _ => None,
                };
                Placed::Parts {
                    placement: place_parts(
                        silhouette,
                        &spec,
                        split.as_deref().or(model.as_deref()),
                        &part_humans(human, &spec.id, m),
                        m,
                    ),
                    model,
                }
            } else {
                Placed::One(place(
                    silhouette,
                    &spec,
                    spots,
                    human.get(&spec.id).copied(),
                ))
            };
            if !spec.beside {
                return (spec, placed);
            }
            let side = landed_side(silhouette, &spec, &placed);
            let landed = land(spec.clone(), side);
            let placed = if matches!(spec.rule, Rule::Extent)
                && human.get(&spec.id).is_none()
                && side != spec.side
            {
                Placed::One(place(silhouette, &landed, spots, None))
            } else {
                placed
            };
            (landed, placed)
        })
        .collect();
    measure_lines(silhouette, guide, lines, placed, spots, human, values)
}

/// PM.3: a parts line's entries in cm, in entry order (as the labels read them).
fn part_entries_cm(guide: &DimensionGuide, line: &GuideLine, values: &ValuesSnapshot) -> Vec<f64> {
    line_key(guide, line)
        .and_then(|key| values.get(&key))
        .map(lengths::entries_cm)
        .unwrap_or_default()
}

/// MV: a line's value in cm — a decimal field, or the sum of a list's entries, summed over a sum
/// line's fields; `None` when a field has no value or holds no decimal (a Dimension value).
pub fn line_cm(guide: &DimensionGuide, line: &GuideLine, values: &ValuesSnapshot) -> Option<f64> {
    let keys = line_keys(guide, line);
    if keys.is_empty() {
        return None;
    }
    let mut total = 0.0;
    for key in keys {
        let entries = lengths::entries_cm(values.get(&key)?);
        if entries.is_empty() {
            return None;
        }
        total += entries.iter().sum::<f64>();
    }
    Some(total)
}

/// MV.4: one line whose model points the measured values changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    pub line_id: String,
    /// `"corrected"` (MV.2) or `"completed"` (MV.3).
    pub kind: &'static str,
    /// The model pair's length in drawing pixels (0 for a completed line).
    pub model_px: f64,
    /// The measured length: cm × the view's scale.
    pub measured_px: f64,
}

/// MV.1: the view's scale from its lines placed by rule (`extent`, `gap`, straight) with a value.
fn view_scale(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    placed: &[(LineSpec, Placed)],
    values: &ValuesSnapshot,
) -> Scale {
    let sources: Vec<ScaleSource> = lines
        .iter()
        .zip(placed)
        .filter_map(|(line, (spec, placed))| {
            if !matches!(spec.rule, Rule::Extent | Rule::Gap { .. })
                || spec.direction != psm_illustrate::lines::Direction::Straight
            {
                return None;
            }
            let Placed::One(Placement::Placed(ends)) = placed else {
                return None;
            };
            Some(ScaleSource {
                ends: ends.clone(),
                cm: line_cm(guide, line, values)?,
            })
        })
        .collect();
    scale_of(&sources)
}

/// MV.2–MV.4: with the view's scale, a model-placed `spots`/`example` line with a value and no
/// human points is corrected when more than 8 % off; a straight `spots` line with one named end
/// found is completed. Human points always win; changed points stay model points.
pub fn measure_lines(
    silhouette: &Mask,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    mut placed: Vec<(LineSpec, Placed)>,
    spots: &SpotMap,
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> (Vec<(LineSpec, Placed)>, Vec<Measured>) {
    let scale = view_scale(guide, lines, &placed, values);
    let mut notes = Vec::new();
    if scale.horizontal.is_none() && scale.vertical.is_none() {
        return (placed, notes);
    }
    let per_cm = |a: (f64, f64), b: (f64, f64)| {
        if (b.0 - a.0).abs() >= (b.1 - a.1).abs() {
            scale.horizontal
        } else {
            scale.vertical
        }
    };
    for (line, (spec, slot)) in lines.iter().zip(placed.iter_mut()) {
        if human.contains_key(&spec.id) {
            continue;
        }
        let Some(cm) = line_cm(guide, line, values) else {
            continue;
        };
        let Placed::One(placement) = slot else {
            continue;
        };
        match placement {
            Placement::Placed(ends) => {
                if let Some(fixed) = correct(ends, spec, cm, &scale, silhouette) {
                    let model_px = (ends.b.0 - ends.a.0).hypot(ends.b.1 - ends.a.1);
                    notes.push(Measured {
                        line_id: spec.id.clone(),
                        kind: "corrected",
                        model_px,
                        measured_px: cm * per_cm(ends.a, ends.b).unwrap_or(0.0),
                    });
                    *ends = fixed;
                }
            }
            Placement::Unplaced(Unplaced::SpotNotFound(_)) => {
                let Rule::Spots {
                    a: SpotRef::Named(a),
                    b: SpotRef::Named(b),
                } = &spec.rule
                else {
                    continue;
                };
                let found = match (spots.get(a), spots.get(b)) {
                    (Some(p), None) => SpotEnd::A(*p),
                    (None, Some(q)) => SpotEnd::B(*q),
                    _ => continue,
                };
                if let Some(done) = complete(spec, found, cm, &scale, silhouette) {
                    notes.push(Measured {
                        line_id: spec.id.clone(),
                        kind: "completed",
                        model_px: 0.0,
                        measured_px: (done.b.0 - done.a.0).hypot(done.b.1 - done.a.1),
                    });
                    *placement = Placement::Placed(done);
                }
            }
            Placement::Unplaced(_) => {}
        }
    }
    (placed, notes)
}

/// LC6 (d): the parts questions of a view: each parts line with at least one entry and some part
/// without human points.
pub fn parts_questions(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<PartsQuestion> {
    lines
        .iter()
        .filter_map(|line| {
            let spec = line_spec(line);
            let Rule::Parts { part, .. } = &spec.rule else {
                return None;
            };
            let m = part_count(guide, line, values);
            let open = part_humans(human, &spec.id, m).iter().any(Option::is_none);
            (m >= 1 && open).then(|| PartsQuestion {
                name: part.clone(),
                side: spec.side,
                count: m,
            })
        })
        .collect()
}

/// The model's parts of each parts line from one answer, by the line's `(part, side)` (PM.1:
/// the part word trimmed and lower case, as `accept_parts` keys the answers).
pub fn model_parts_of(lines: &[GuideLine], found: &FoundParts) -> ModelParts {
    lines
        .iter()
        .filter_map(|line| {
            let spec = line_spec(line);
            let Rule::Parts { part, .. } = &spec.rule else {
                return None;
            };
            found
                .get(&(part.trim().to_lowercase(), side_name(spec.side).to_owned()))
                .map(|parts| (spec.id.clone(), parts.clone()))
        })
        .collect()
}

/// LC6 (h): the model parts a stored geometry keeps per parts line (`None`: dropped or none
/// found). A line with no parts entry is absent.
pub fn stored_model_parts(geometry: &str) -> HashMap<String, Option<Vec<PartEnds>>> {
    let geometry: Json = serde_json::from_str(geometry).unwrap_or(Json::Null);
    geometry
        .as_object()
        .map(|entries| {
            entries
                .iter()
                .filter(|(_, entry)| entry["rule"] == "parts")
                .map(|(id, entry)| {
                    (
                        id.clone(),
                        serde_json::from_value(entry["model_parts"].clone()).ok(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn origin_name(origin: Origin) -> &'static str {
    match origin {
        Origin::Rule => "rule",
        Origin::Model => "model",
        Origin::Human => "human",
    }
}

fn origin_of(name: Option<&str>) -> Origin {
    match name {
        Some("human") => Origin::Human,
        Some("model") => Origin::Model,
        _ => Origin::Rule,
    }
}

fn unplaced_name(reason: &Unplaced) -> String {
    match reason {
        Unplaced::NoEmptySpan => "no_empty_span".into(),
        Unplaced::NoOutline => "no_outline".into(),
        Unplaced::SpotNotFound(name) => format!("spot_not_found:{name}"),
    }
}

fn parts_unplaced_name(reason: &PartsUnplaced) -> String {
    match reason {
        PartsUnplaced::Count { found, wanted } => format!("parts_count:{found}:{wanted}"),
        PartsUnplaced::NotFound => "parts_not_found".into(),
        PartsUnplaced::NoOutline => "no_outline".into(),
    }
}

/// DI2.9: `{"<line id>": {"a": [x, y], "b": [x, y], "origin", "unplaced"}}` in drawing pixels;
/// a parts line's entry (LC6 (h)): `{"line_id", "rule": "parts", "parts": [{"a", "b",
/// "origin"}…], "model_parts": [{"start", "end"}…] | null, "unplaced"}`.
pub fn geometry_json(placed: &[(LineSpec, Placed)]) -> String {
    let mut out = serde_json::Map::new();
    for (spec, placed) in placed {
        let mut entry = match placed {
            Placed::One(Placement::Placed(ends)) => json!({
                "a": [ends.a.0, ends.a.1],
                "b": [ends.b.0, ends.b.1],
                "origin": origin_name(ends.origin),
                "unplaced": null,
            }),
            Placed::One(Placement::Unplaced(reason)) => json!({
                "a": null, "b": null, "origin": null, "unplaced": unplaced_name(reason),
            }),
            Placed::Parts { placement, model } => {
                let (parts, unplaced) = match placement {
                    PartsPlacement::Placed(ends) => (
                        ends.iter()
                            .map(|e| {
                                json!({"a": [e.a.0, e.a.1], "b": [e.b.0, e.b.1],
                                       "origin": origin_name(e.origin)})
                            })
                            .collect::<Vec<_>>(),
                        Json::Null,
                    ),
                    PartsPlacement::Unplaced(reason) => {
                        (Vec::new(), json!(parts_unplaced_name(reason)))
                    }
                };
                json!({
                    "line_id": spec.id.parse::<i64>().map_or_else(|_| json!(spec.id), |id| json!(id)),
                    "rule": "parts",
                    "parts": parts,
                    "model_parts": model,
                    "unplaced": unplaced,
                })
            }
        };
        if spec.beside {
            entry["side"] = json!(side_name(spec.side));
        }
        out.insert(spec.id.clone(), entry);
    }
    Json::Object(out).to_string()
}

/// The stored geometry back as placements, for the given lines (a line with no entry is
/// unplaced).
pub fn placements_from_geometry(text: &str, lines: &[GuideLine]) -> Vec<(LineSpec, Placed)> {
    placements_from(&serde_json::from_str(text).unwrap_or(Json::Null), lines)
}

fn placements_from(geometry: &Json, lines: &[GuideLine]) -> Vec<(LineSpec, Placed)> {
    let point = |v: &Json| -> Option<(f64, f64)> { Some((v[0].as_f64()?, v[1].as_f64()?)) };
    lines
        .iter()
        .map(|line| {
            let spec = line_spec(line);
            let entry = &geometry[&spec.id];
            let spec = if spec.beside {
                entry["side"]
                    .as_str()
                    .and_then(|side| match side {
                        "left" => Some(Side::Left),
                        "right" => Some(Side::Right),
                        "top" => Some(Side::Top),
                        "bottom" => Some(Side::Bottom),
                        _ => None,
                    })
                    .map_or(spec.clone(), |side| land(spec, side))
            } else {
                spec
            };
            if matches!(spec.rule, Rule::Parts { .. }) {
                let model = serde_json::from_value(entry["model_parts"].clone()).ok();
                let placement = if entry["rule"] != "parts" {
                    PartsPlacement::Unplaced(PartsUnplaced::NoOutline)
                } else {
                    match entry["unplaced"].as_str() {
                        Some(text) if text.starts_with("parts_count:") => {
                            let mut numbers = text["parts_count:".len()..]
                                .split(':')
                                .map(|n| n.parse::<usize>().unwrap_or(0));
                            PartsPlacement::Unplaced(PartsUnplaced::Count {
                                found: numbers.next().unwrap_or(0),
                                wanted: numbers.next().unwrap_or(0),
                            })
                        }
                        Some("parts_not_found") => {
                            PartsPlacement::Unplaced(PartsUnplaced::NotFound)
                        }
                        Some(_) => PartsPlacement::Unplaced(PartsUnplaced::NoOutline),
                        None => PartsPlacement::Placed(
                            entry["parts"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|p| {
                                    Some(Ends {
                                        a: point(&p["a"])?,
                                        b: point(&p["b"])?,
                                        origin: origin_of(p["origin"].as_str()),
                                    })
                                })
                                .collect(),
                        ),
                    }
                };
                return (spec, Placed::Parts { placement, model });
            }
            let placement = match (point(&entry["a"]), point(&entry["b"])) {
                (Some(a), Some(b)) => Placement::Placed(Ends {
                    a,
                    b,
                    origin: origin_of(entry["origin"].as_str()),
                }),
                _ => Placement::Unplaced(match entry["unplaced"].as_str() {
                    Some(text) if text.starts_with("spot_not_found:") => {
                        Unplaced::SpotNotFound(text["spot_not_found:".len()..].to_owned())
                    }
                    Some("no_empty_span") => Unplaced::NoEmptySpan,
                    _ => Unplaced::NoOutline,
                }),
            };
            (spec, Placed::One(placement))
        })
        .collect()
}

/// The names of the spots a view's lines need that no human points replace (DI4).
pub fn needed_spots(lines: &[GuideLine], human: &HashMap<String, NormEnds>) -> Vec<String> {
    let specs: Vec<LineSpec> = lines
        .iter()
        .map(line_spec)
        .filter(|spec| !human.contains_key(&spec.id))
        .collect();
    psm_illustrate::spots::spot_names(&specs)
}

/// LC6 (j): the plural of a part name for `n` parts.
pub fn plural(part: &str, n: usize) -> String {
    if n == 1 {
        return part.to_owned();
    }
    let consonant_y = part.len() >= 2
        && part.ends_with('y')
        && !matches!(part.chars().rev().nth(1), Some('a' | 'e' | 'i' | 'o' | 'u'));
    if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|end| part.ends_with(end))
    {
        format!("{part}es")
    } else if consonant_y {
        format!("{}ies", &part[..part.len() - 1])
    } else if let Some(stem) = part.strip_suffix("fe") {
        format!("{stem}ves")
    } else if let Some(stem) = part.strip_suffix('f') {
        format!("{stem}ves")
    } else {
        format!("{part}s")
    }
}

/// The card's reason for the first unplaced line that names one (in line order): the spot a
/// line waits for (`Show where "…" is`), or a parts line's count or not-found text (LC6 (i)).
fn first_unplaced_reason(placed: &[(LineSpec, Placed)]) -> Option<String> {
    placed.iter().find_map(|(spec, placed)| match placed {
        Placed::One(Placement::Unplaced(Unplaced::SpotNotFound(name))) => Some(show_where(name)),
        Placed::One(Placement::Unplaced(_)) => match &spec.rule {
            Rule::Spots {
                a: SpotRef::Named(name),
                ..
            } => Some(show_where(name)),
            _ => None,
        },
        Placed::Parts {
            placement: PartsPlacement::Unplaced(reason),
            ..
        } => {
            let Rule::Parts { part, .. } = &spec.rule else {
                return None;
            };
            match reason {
                PartsUnplaced::Count { found, wanted } => Some(format!(
                    "Found {found} {}, the field has {wanted}",
                    plural(part, *found)
                )),
                PartsUnplaced::NotFound => Some(format!("Show where each {part} starts and ends")),
                PartsUnplaced::NoOutline => None,
            }
        }
        _ => None,
    })
}

pub fn asked_line<'a>(
    lines: &'a [GuideLine],
    placed: &[(LineSpec, Placed)],
) -> Option<&'a GuideLine> {
    let unplaced: Vec<&GuideLine> = lines
        .iter()
        .zip(placed)
        .filter(|(_, (_, p))| !p.is_placed())
        .map(|(l, _)| l)
        .collect();
    unplaced
        .iter()
        .copied()
        .find(|l| matches!(line_spec(l).rule, Rule::Example))
        .or_else(|| {
            unplaced.iter().copied().find(|l| {
                placed
                    .iter()
                    .find(|(spec, _)| spec.id == l.id.to_string())
                    .is_some_and(|p| first_unplaced_reason(std::slice::from_ref(p)).is_some())
            })
        })
        .or_else(|| unplaced.first().copied())
}

/// The values the drawing shows: per field key, a Dimension's `{"value", "unit"}` (DI1.3), a
/// decimal's canonical string or a list's canonical array (LC5 (a)), absent when the item has no
/// value for it (no row, a cleared row, an invalid row, an empty list).
pub type ValuesSnapshot = BTreeMap<String, Json>;

/// The core type of a field key (the definition's, first integration); `None` when unknown.
pub(crate) fn core_type_of(
    tx: &psm_infra::sqlite::store::SqliteTx<'_>,
    key: &str,
) -> Result<Option<CoreType>> {
    let kind: Option<String> = tx
        .conn()
        .query_row(
            "SELECT core_type FROM attribute_definitions WHERE key=?1 ORDER BY integration LIMIT 1",
            [key],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    Ok(kind.as_deref().and_then(CoreType::parse))
}

/// DI1.3, LC5 (b): the current values of `keys` for the item, each in its snapshot shape
/// (`lengths::snapshot_value`; a key whose definition is unknown is read as a Dimension, as
/// before).
pub fn values_now(
    tx: &psm_infra::sqlite::store::SqliteTx<'_>,
    item_id: i64,
    keys: &[String],
) -> Result<ValuesSnapshot> {
    let rows = tx.attribute_values(item_id)?;
    let mut out = ValuesSnapshot::new();
    for key in keys {
        let Some(row) = rows.iter().find(|r| &r.key == key) else {
            continue;
        };
        if row.ai_status == Some(AiStatus::Cleared) || !row.valid {
            continue;
        }
        let Some(value) = row.json() else { continue };
        let core_type = core_type_of(tx, key)?.unwrap_or(CoreType::Dimension);
        if let Some(shown) = lengths::snapshot_value(core_type, &value) {
            out.insert(key.clone(), shown);
        }
    }
    Ok(out)
}

/// The unit lengths (tenths of a millimetre) each field's definition declares (DI1.1).
pub fn unit_lengths(
    tx: &psm_infra::sqlite::store::SqliteTx<'_>,
    keys: &[String],
) -> Result<HashMap<String, Json>> {
    let mut out = HashMap::new();
    for key in keys {
        let validations: Option<String> = tx
            .conn()
            .query_row(
                "SELECT validations FROM attribute_definitions WHERE key=?1 ORDER BY integration LIMIT 1",
                [key],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        let lengths = validations
            .and_then(|v| serde_json::from_str::<Json>(&v).ok())
            .map(|v| v["unit_lengths_dmm"].clone())
            .unwrap_or(Json::Null);
        out.insert(key.clone(), lengths);
    }
    Ok(out)
}

/// What one line shows: not drawn (no value), drawn without a number (unknown unit), or its
/// centimetre label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineLabel {
    NoValue,
    UnknownUnit,
    Label(String),
}

/// A length in centimetres as the drawing writes it (08D §5.4: one decimal, `.0` dropped).
pub fn cm_text(cm: f64) -> Option<String> {
    cm_label(&format!("{cm}"), 100)
}

/// DI1.4–DI1.5; LC5 (c), (d): a decimal is centimetres (no unit looked up); a list on a line that
/// is not a parts line shows the sum of its entries.
pub fn label_for(value: Option<&Json>, lengths: &Json) -> LineLabel {
    let Some(value) = value else {
        return LineLabel::NoValue;
    };
    if value.is_string() || value.is_array() {
        let entries = lengths::entries_cm(value);
        if entries.is_empty() {
            return LineLabel::NoValue;
        }
        return cm_text(entries.iter().sum()).map_or(LineLabel::NoValue, LineLabel::Label);
    }
    let (Some(text), Some(unit)) = (value["value"].as_str(), value["unit"].as_str()) else {
        return LineLabel::NoValue;
    };
    let Some(dmm) = lengths.get(unit).and_then(Json::as_u64) else {
        return LineLabel::UnknownUnit;
    };
    match cm_label(text, u32::try_from(dmm).unwrap_or(0)) {
        Some(label) => LineLabel::Label(label),
        None => LineLabel::UnknownUnit,
    }
}

/// The drawing layer of a stored drawing PNG: cleared (CL) for lines and composition.
pub fn cleared_drawing(png: &std::path::Path) -> Result<Cleared> {
    let rgb = image::open(png)
        .map_err(|e| Error::InvalidData(format!("drawing {}: {e}", png.display())))?
        .to_rgb8();
    Ok(clear_white(&rgb))
}

/// FR.6 (UCe): a session drawing loaded once, both layers: the unframed one (where spots,
/// parts and example answers are accepted and where stored points live) and the framed one
/// (where lines are placed and drawn; its silhouette is `Mask::from_alpha` of the framed layer).
/// Without a framing the framed layer is the unframed one and every mapping is the identity.
pub struct FramedDrawing {
    pub unframed: Cleared,
    pub framed: Cleared,
    pub frame: Option<DrawingFrame>,
    /// The unframed layer's width × height.
    pub size: (u32, u32),
    /// The framed layer's width × height (`framed_size`, the pixel rule).
    pub framed_size: (u32, u32),
}

/// FR.6: the one loading point of a session drawing to compose, show or place it.
pub fn framed_drawing(
    png: &std::path::Path,
    framing: Option<&DrawingFrame>,
) -> Result<FramedDrawing> {
    Ok(FramedDrawing::from_cleared(cleared_drawing(png)?, framing))
}

impl FramedDrawing {
    pub fn from_cleared(unframed: Cleared, framing: Option<&DrawingFrame>) -> Self {
        let size = unframed.drawing.dimensions();
        let (framed, out_size) = match framing {
            Some(frame) => {
                let drawing = frame_drawing(&unframed.drawing, frame);
                let silhouette = Mask::from_alpha(&drawing);
                (
                    Cleared {
                        drawing,
                        silhouette,
                    },
                    framed_size(frame, size),
                )
            }
            None => (
                Cleared {
                    drawing: unframed.drawing.clone(),
                    silhouette: unframed.silhouette.clone(),
                },
                size,
            ),
        };
        Self {
            unframed,
            framed,
            frame: framing.copied(),
            size,
            framed_size: out_size,
        }
    }

    /// An unframed point (normalised) in the framed layer (normalised); `None` outside the crop.
    pub fn map_norm(&self, p: (f64, f64)) -> Option<(f64, f64)> {
        match &self.frame {
            None => Some(p),
            Some(frame) => map_point(frame, self.size, p),
        }
    }

    /// A framed point (normalised) back in the unframed layer (normalised).
    pub fn unmap_norm(&self, p: (f64, f64)) -> (f64, f64) {
        match &self.frame {
            None => p,
            Some(frame) => unmap_point(frame, self.size, p),
        }
    }

    /// An unframed point (pixels) in the framed layer (pixels).
    pub fn map_px(&self, p: (f64, f64)) -> Option<(f64, f64)> {
        let Some(frame) = &self.frame else {
            return Some(p);
        };
        let (w, h) = (f64::from(self.size.0), f64::from(self.size.1));
        let (fw, fh) = (f64::from(self.framed_size.0), f64::from(self.framed_size.1));
        map_point(frame, self.size, (p.0 / w, p.1 / h)).map(|q| (q.0 * fw, q.1 * fh))
    }

    /// A framed point (pixels) back in the unframed layer (pixels).
    pub fn unmap_px(&self, p: (f64, f64)) -> (f64, f64) {
        let Some(frame) = &self.frame else {
            return p;
        };
        let (w, h) = (f64::from(self.size.0), f64::from(self.size.1));
        let (fw, fh) = (f64::from(self.framed_size.0), f64::from(self.framed_size.1));
        let q = unmap_point(frame, self.size, (p.0 / fw, p.1 / fh));
        (q.0 * w, q.1 * h)
    }

    /// FR.6 (2): accepted spots (pixels) moved into the framed layer; one outside the crop is
    /// dropped (its line takes its missing outcome).
    pub fn map_spots(&self, spots: &SpotMap) -> SpotMap {
        spots
            .iter()
            .filter_map(|(name, p)| self.map_px(*p).map(|q| (name.clone(), q)))
            .collect()
    }

    /// FR.6 (2): the model's parts moved into the framed layer, their order kept; a line with a
    /// part outside the crop loses its model parts (parts `NotFound`).
    pub fn map_parts(&self, parts: &ModelParts) -> ModelParts {
        parts
            .iter()
            .filter_map(|(id, list)| {
                list.iter()
                    .map(|p| {
                        Some(PartEnds {
                            start: self.map_norm(p.start)?,
                            end: self.map_norm(p.end)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|list| (id.clone(), list))
            })
            .collect()
    }

    /// FR.6 (2): the photographer's points moved into the framed layer; points outside the crop
    /// are dropped (the line falls back to the model or its rule).
    pub fn map_human(&self, human: &HashMap<String, NormEnds>) -> HashMap<String, NormEnds> {
        human
            .iter()
            .filter_map(|(key, ends)| {
                Some((
                    key.clone(),
                    NormEnds {
                        a: self.map_norm(ends.a)?,
                        b: self.map_norm(ends.b)?,
                    },
                ))
            })
            .collect()
    }

    /// FR.6 (4): a geometry placed on the framed layer, stored in unframed coordinates (every
    /// placed end, rule lines included; model parts normalised; the beside side as it landed).
    pub fn unmap_geometry(&self, framed: &str) -> String {
        if self.frame.is_none() {
            return framed.to_owned();
        }
        let mut geometry: Json = serde_json::from_str(framed).unwrap_or(Json::Null);
        let px = |v: &mut Json| {
            if let Some((x, y)) = point_of(v) {
                let (x, y) = self.unmap_px((x, y));
                *v = json!([x, y]);
            }
        };
        let norm = |v: &mut Json| {
            if let Some((x, y)) = point_of(v) {
                let (x, y) = self.unmap_norm((x, y));
                *v = json!([x, y]);
            }
        };
        if let Some(entries) = geometry.as_object_mut() {
            for entry in entries.values_mut() {
                px(&mut entry["a"]);
                px(&mut entry["b"]);
                if let Some(parts) = entry.get_mut("parts").and_then(Json::as_array_mut) {
                    for part in parts {
                        px(&mut part["a"]);
                        px(&mut part["b"]);
                    }
                }
                if let Some(parts) = entry.get_mut("model_parts").and_then(Json::as_array_mut) {
                    for part in parts {
                        norm(&mut part["start"]);
                        norm(&mut part["end"]);
                    }
                }
            }
        }
        geometry.to_string()
    }

    /// FR.6: a stored (unframed) geometry in the framed layer, for what is drawn or shown from
    /// it; a line with an end outside the crop becomes unplaced.
    pub fn map_geometry(&self, stored: &str) -> String {
        if self.frame.is_none() {
            return stored.to_owned();
        }
        let mut geometry: Json = serde_json::from_str(stored).unwrap_or(Json::Null);
        let px = |v: &Json| point_of(v).map(|p| self.map_px(p));
        if let Some(entries) = geometry.as_object_mut() {
            for entry in entries.values_mut() {
                if entry["rule"] == "parts" {
                    let mapped: Option<Vec<Json>> = entry["parts"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|part| {
                            let a = px(&part["a"]).flatten()?;
                            let b = px(&part["b"]).flatten()?;
                            let mut part = part.clone();
                            part["a"] = json!([a.0, a.1]);
                            part["b"] = json!([b.0, b.1]);
                            Some(part)
                        })
                        .collect();
                    match mapped {
                        Some(parts) => entry["parts"] = Json::Array(parts),
                        None => {
                            entry["parts"] = json!([]);
                            entry["unplaced"] = json!("parts_not_found");
                        }
                    }
                    let model: Option<Vec<PartEnds>> =
                        serde_json::from_value(entry["model_parts"].clone()).ok();
                    entry["model_parts"] = model
                        .and_then(|model| {
                            self.map_parts(&ModelParts::from([(String::new(), model)]))
                                .remove("")
                        })
                        .map_or(Json::Null, |parts| json!(parts));
                    continue;
                }
                match (px(&entry["a"]), px(&entry["b"])) {
                    (Some(Some(a)), Some(Some(b))) => {
                        entry["a"] = json!([a.0, a.1]);
                        entry["b"] = json!([b.0, b.1]);
                    }
                    (Some(_), Some(_)) => {
                        entry["a"] = Json::Null;
                        entry["b"] = Json::Null;
                        entry["origin"] = Json::Null;
                        entry["unplaced"] = json!("no_outline");
                    }
                    _ => {}
                }
            }
        }
        geometry.to_string()
    }
}

fn point_of(v: &Json) -> Option<(f64, f64)> {
    Some((v.get(0)?.as_f64()?, v.get(1)?.as_f64()?))
}

/// FR.6 (1): the model's answers a stored (unframed) geometry keeps: each model-placed `spots`
/// line's named ends, each `example` line's ends, each parts line's model parts. Rule ends,
/// floor ends and human ends are not answers (they are placed again, or come from the
/// photographer's points).
pub fn stored_answers(geometry: &str, lines: &[GuideLine]) -> (SpotMap, ModelParts) {
    let geometry: Json = serde_json::from_str(geometry).unwrap_or(Json::Null);
    let mut spots = SpotMap::new();
    let mut parts = ModelParts::new();
    for line in lines {
        let spec = line_spec(line);
        let entry = &geometry[&spec.id];
        let model = entry["origin"] == "model";
        let (a, b) = (point_of(&entry["a"]), point_of(&entry["b"]));
        match &spec.rule {
            Rule::Spots { a: ra, b: rb } if model => {
                for (r, p) in [(ra, a), (rb, b)] {
                    if let (SpotRef::Named(name), Some(p)) = (r, p) {
                        spots.entry(name.clone()).or_insert(p);
                    }
                }
            }
            Rule::Example if model => {
                if let (Some(a), Some(b)) = (a, b) {
                    spots.entry(format!("example:{}:a", spec.id)).or_insert(a);
                    spots.entry(format!("example:{}:b", spec.id)).or_insert(b);
                }
            }
            Rule::Parts { .. } => {
                if let Ok(model) =
                    serde_json::from_value::<Vec<PartEnds>>(entry["model_parts"].clone())
                {
                    parts.insert(spec.id.clone(), model);
                }
            }
            _ => {}
        }
    }
    (spots, parts)
}

/// FR.2 / FR.6: a drawing's lines placed again from what its stored geometry keeps (model
/// answers, `stored_answers`) and the photographer's points, mapped into the framed layer, with
/// rule lines placed on the framed silhouette (`place_lines_measured`, once): how a framed view's
/// settled recompositions (values, shape, points shown) read their stored geometry.
pub fn restored_placements(
    geometry: &str,
    drawing: &FramedDrawing,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<(LineSpec, Placed)> {
    let (spots, parts) = stored_answers(geometry, lines);
    place_framed(drawing, guide, lines, &spots, &parts, human, values).0
}

/// `settled_placements` on the framed layer: unchanged without a framing; with one, the lines
/// are placed again from the stored answers mapped into the framed layer (`restored_placements`).
pub fn settled_framed(
    geometry: &str,
    drawing: &FramedDrawing,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> Vec<(LineSpec, Placed)> {
    if drawing.frame.is_none() {
        settled_placements(
            geometry,
            &drawing.unframed.silhouette,
            guide,
            lines,
            human,
            values,
        )
    } else {
        restored_placements(geometry, drawing, guide, lines, human, values)
    }
}

/// FR.6: `place_lines_measured` for accepted answers and human points in unframed coordinates:
/// mapped into the framed layer, placed once on its silhouette.
#[allow(clippy::too_many_arguments)] // The placing inputs of `place_lines_measured` plus the drawing.
pub fn place_framed(
    drawing: &FramedDrawing,
    guide: &DimensionGuide,
    lines: &[GuideLine],
    spots: &SpotMap,
    parts: &ModelParts,
    human: &HashMap<String, NormEnds>,
    values: &ValuesSnapshot,
) -> (Vec<(LineSpec, Placed)>, Vec<Measured>) {
    place_lines_measured(
        &drawing.framed.silhouette,
        guide,
        lines,
        &drawing.map_spots(spots),
        &drawing.map_parts(parts),
        &drawing.map_human(human),
        values,
    )
}

/// One view drawn: its lines with labels, and whether a unit was unknown.
pub struct Drawn {
    pub lines: Vec<DrawnLine>,
    pub unknown_unit: bool,
}

/// What a line that is no parts line shows now: its field's value, or its sum.
fn line_label(
    guide: &DimensionGuide,
    line: &GuideLine,
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
) -> LineLabel {
    if line.spec.is_sum() {
        return match sum_value(guide, line, values, lengths, &HashMap::new()) {
            SumValue::Missing(_) => LineLabel::NoValue,
            SumValue::UnknownUnit => LineLabel::UnknownUnit,
            SumValue::Cm(cm) => cm_text(cm).map_or(LineLabel::NoValue, LineLabel::Label),
        };
    }
    let key = line_key(guide, line).unwrap_or_default();
    label_for(values.get(&key), lengths.get(&key).unwrap_or(&Json::Null))
}

/// DS7 (MC-DI11): the numbers a line prints, for the sheet key: one per part of a parts line, else
/// its label (`?` for an unknown unit); empty when it has no value.
pub fn printed_numbers(
    guide: &DimensionGuide,
    line: &GuideLine,
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
) -> Vec<String> {
    if matches!(line_spec(line).rule, Rule::Parts { .. }) {
        return part_entries_cm(guide, line, values)
            .into_iter()
            .map(|cm| cm_text(cm).unwrap_or_default())
            .collect();
    }
    match line_label(guide, line, values, lengths) {
        LineLabel::NoValue => Vec::new(),
        LineLabel::UnknownUnit => vec!["?".to_owned()],
        LineLabel::Label(label) => vec![label],
    }
}

/// The lines to draw: a placed line with a value (a number, or none for an unknown unit); a line
/// without a value is not drawn (08D §5.4). A parts line draws one segment per placed part with
/// its entry's number, grouped by the line (LA4: never a total; a sum line draws it).
pub fn drawn_lines(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    placed: &[(LineSpec, Placed)],
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
    highlight: Option<i64>,
) -> Drawn {
    let mut out = Vec::new();
    let mut unknown_unit = false;
    for (line, (spec, placed)) in lines.iter().zip(placed) {
        let key = line_key(guide, line).unwrap_or_default();
        let highlighted = highlight == Some(line.id);
        let placement = match placed {
            Placed::One(placement @ Placement::Placed(_)) => placement,
            Placed::One(Placement::Unplaced(_)) => continue,
            Placed::Parts {
                placement: PartsPlacement::Placed(segments),
                ..
            } => {
                let entries = values
                    .get(&key)
                    .map(lengths::entries_cm)
                    .unwrap_or_default();
                let drawn_line = |ends: &Ends, label: Option<String>, total: bool| DrawnLine {
                    spec: spec.clone(),
                    placement: Placement::Placed(ends.clone()),
                    label,
                    highlight: highlighted,
                    group: Some(spec.id.clone()),
                    total,
                };
                for (ends, entry) in segments.iter().zip(&entries) {
                    out.push(drawn_line(ends, cm_text(*entry), false));
                }
                continue;
            }
            Placed::Parts { .. } => continue,
        };
        let label = match line_label(guide, line, values, lengths) {
            LineLabel::NoValue => continue,
            LineLabel::UnknownUnit => {
                unknown_unit = true;
                None
            }
            LineLabel::Label(label) => Some(label),
        };
        out.push(DrawnLine {
            spec: spec.clone(),
            placement: placement.clone(),
            label,
            highlight: highlighted,
            group: None,
            total: false,
        });
    }
    Drawn {
        lines: out,
        unknown_unit,
    }
}

/// §4.29: the drawn lines of one view from its stored geometry, with their rows stacked (LS.7,
/// a parts line's segments sharing one row, LC6 (g)): what `compose_view` and every recompose
/// draw. `values` is a values snapshot object, `lengths` the unit lengths by field key.
pub fn drawn_view(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    geometry: &Json,
    values: &Json,
    lengths: &Json,
) -> Vec<DrawnLine> {
    let placed = placements_from(geometry, lines);
    let values: ValuesSnapshot = serde_json::from_value(values.clone()).unwrap_or_default();
    let lengths: HashMap<String, Json> =
        serde_json::from_value(lengths.clone()).unwrap_or_default();
    let mut drawn = drawn_lines(guide, lines, &placed, &values, &lengths, None).lines;
    let rows = stacked_rows(&drawn);
    for (line, row) in drawn.iter_mut().zip(rows) {
        line.spec.row = row;
    }
    drawn
}

/// Drawing + lines → reduced colours → lossless WebP (the engine's pipeline, ID1 §4.1).
pub fn webp(
    drawing: &image::RgbaImage,
    lines: &[DrawnLine],
    numbers: bool,
    frame: Frame,
) -> Vec<u8> {
    let composed = compose(
        drawing,
        lines,
        ComposeOptions {
            numbers,
            max_edge: 1600,
            frame,
        },
    );
    webp_lossless(&reduce_colours(&composed, MAX_COLOURS))
}

/// DI3.7: a view's state and reason, first match wins: the drawing failed → failed; the check
/// found something, hit the backstop or could not run → needs check; a line is unplaced → needs
/// points; else to check. A code drawing's reason says it was drawn without style.
pub fn view_outcome(
    drawing: Option<&IllustrationDrawing>,
    placed: &[(LineSpec, Placed)],
    unknown_unit: bool,
) -> (IllustrationState, Option<String>) {
    let Some(drawing) = drawing else {
        return (IllustrationState::Failed, Some(NO_CUTOUT_REASON.to_owned()));
    };
    let (state, reason) = match drawing.check {
        CheckOutcome::Findings | CheckOutcome::Backstop | CheckOutcome::NotRun => {
            (IllustrationState::NeedsCheck, drawing.reason.clone())
        }
        _ if placed.iter().any(|(_, p)| !p.is_placed()) => (
            IllustrationState::NeedsPoints,
            Some(
                first_unplaced_reason(placed)
                    .unwrap_or_else(|| "Place the points of a line".to_owned()),
            ),
        ),
        _ => (
            IllustrationState::ToCheck,
            match drawing.source {
                DrawingSource::Code => drawing.reason.clone(),
                DrawingSource::Styled => None,
            },
        ),
    };
    let reason = match (reason, unknown_unit) {
        (Some(reason), true) => Some(format!("{reason}; {UNKNOWN_UNIT}")),
        (None, true) => Some(UNKNOWN_UNIT.to_owned()),
        (reason, false) => reason,
    };
    (state, reason)
}

/// `view_outcome` over the lines that count, the reason naming the line the card asks for.
pub fn counted_outcome(
    guide: &DimensionGuide,
    drawing: &IllustrationDrawing,
    counted: &[GuideLine],
    placed: &[(LineSpec, Placed)],
    unknown_unit: bool,
) -> (IllustrationState, Option<String>) {
    let (state, reason) = view_outcome(Some(drawing), placed, unknown_unit);
    if state != IllustrationState::NeedsPoints {
        return (state, reason);
    }
    let Some(line) = asked_line(counted, placed) else {
        return (state, reason);
    };
    let reason = if matches!(line_spec(line).rule, Rule::Example) {
        format!(
            "Show where \"{}\" goes",
            dimension_name(guide, line.dimension_id, &HashMap::new())
        )
    } else {
        placed
            .iter()
            .find(|(spec, _)| spec.id == line.id.to_string())
            .and_then(|p| first_unplaced_reason(std::slice::from_ref(p)))
            .unwrap_or_else(|| "Place the points of a line".to_owned())
    };
    (state, Some(reason))
}

/// The values a view's lines show now: its lines' keys that have a value (DI1.3).
pub fn shown_values(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    values: &ValuesSnapshot,
) -> ValuesSnapshot {
    lines
        .iter()
        .flat_map(|l| line_keys(guide, l))
        .filter_map(|k| values.get(&k).map(|v| (k, v.clone())))
        .collect()
}

/// One delivered view composed from its drawing (DI1, DI2, DI3.7): state, reason, the stored
/// geometry and values snapshot, and the WebP bytes.
pub struct Composed {
    pub state: IllustrationState,
    pub reason: Option<String>,
    pub geometry: String,
    pub values_snapshot: String,
    pub webp: Vec<u8>,
    pub shape: super::config::ExportShape,
    /// XG8 (a) (CR40): the lines that cross on this composition, for Settings only (not stored).
    pub crossings: Vec<psm_illustrate::cross::LinePair>,
}

#[allow(clippy::too_many_arguments)] // The export shape is required at every composition boundary.
pub fn compose_view(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    drawing: &IllustrationDrawing,
    cleared: &Cleared,
    placed: &[(LineSpec, Placed)],
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
    shape: super::config::ExportShape,
    marked: &HashSet<i64>,
) -> Composed {
    let shown = shown_values(guide, lines, values);
    let counted = counted_lines(guide, lines, values, marked);
    let counted_placed: Vec<(LineSpec, Placed)> = lines
        .iter()
        .zip(placed)
        .filter(|(l, _)| counts(guide, l, values, marked))
        .map(|(_, p)| p.clone())
        .collect();
    let unknown_unit =
        drawn_lines(guide, &counted, &counted_placed, &shown, lengths, None).unknown_unit;
    let geometry = geometry_json(placed);
    let drawn = drawn_view(
        guide,
        &counted,
        &serde_json::from_str(&geometry).unwrap_or(Json::Null),
        &json!(shown),
        &json!(lengths),
    );
    let webp = webp(&cleared.drawing, &drawn, true, shape.frame());
    // XG8 (a): the pairs over what was just drawn: the cleared drawing's size and mask, its bbox.
    let mask = Mask::from_alpha(&cleared.drawing);
    let crossings = psm_illustrate::cross::pairs(
        cleared.drawing.width(),
        cleared.drawing.height(),
        &drawn,
        true,
        mask.bbox().unwrap_or(psm_illustrate::mask::PxBox {
            x0: 0,
            y0: 0,
            x1: 0,
            y1: 0,
        }),
        Some(&mask),
    );
    let (state, reason) = counted_outcome(guide, drawing, &counted, &counted_placed, unknown_unit);
    Composed {
        state,
        reason,
        geometry,
        values_snapshot: serde_json::to_string(&shown).unwrap_or_default(),
        webp,
        shape,
        crossings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_guide() -> (DimensionGuide, GuideLine, GuideLine, GuideLine) {
        use psm_core::domain::dimension_guide::{GuideDimension, GuideLineSpec};
        let mut guide = DimensionGuide::empty("test");
        for (id, key) in [(1, "w"), (2, "l")] {
            guide.dimensions.push(GuideDimension {
                id,
                item_type: "test".into(),
                position: id,
                attribute_key: key.into(),
                label: None,
                hint: None,
                required: false,
                field_missing: false,
                count_key: None,
            });
        }
        let mk = |id, dimension_id, spec: Json| GuideLine {
            id,
            view_id: 1,
            dimension_id,
            position: id,
            spec: serde_json::from_value::<GuideLineSpec>(spec).unwrap(),
        };
        let w = mk(1, 1, json!({"rule":"extent","side":"bottom"}));
        let l = mk(2, 2, json!({"rule":"extent","side":"right"}));
        let sum = mk(3, 1, json!({"rule":"extent","side":"top","sum_of":[1,2]}));
        (guide, w, l, sum)
    }

    #[test]
    fn cr37_c1a_single_line_value() {
        let (guide, w, l, _) = value_guide();
        let values =
            ValuesSnapshot::from([("w".into(), json!({"value":"45","unit":"CENTIMETERS"}))]);
        assert!(has_value(&guide, &w, &values));
        assert!(!has_value(&guide, &l, &values));
    }

    #[test]
    fn cr37_c1b_list_and_zero() {
        let (guide, _, l, _) = value_guide();
        for value in [json!(["50.0"]), json!("0")] {
            assert!(has_value(
                &guide,
                &l,
                &ValuesSnapshot::from([("l".into(), value)])
            ));
        }
        assert!(!has_value(&guide, &l, &ValuesSnapshot::new()));
    }

    #[test]
    fn cr37_c1c_sum_requires_every_member() {
        let (guide, _, _, sum) = value_guide();
        let mut values = ValuesSnapshot::from([("w".into(), json!("45"))]);
        assert!(!has_value(&guide, &sum, &values));
        values.insert("l".into(), json!("50"));
        assert!(has_value(&guide, &sum, &values));
    }

    fn drawing(
        source: DrawingSource,
        check: CheckOutcome,
        reason: Option<&str>,
    ) -> IllustrationDrawing {
        IllustrationDrawing {
            id: 1,
            session_id: 1,
            item_id: 1,
            source_photo_id: 1,
            run_id: None,
            drawing_sha: "a".into(),
            other_sha: None,
            source,
            check,
            reason: reason.map(str::to_owned),
            findings: Vec::new(),
            iou: None,
            created_at: 0,
        }
    }

    fn spec() -> LineSpec {
        serde_json::from_value(json!({"id": "1", "rule": "extent", "side": "bottom"})).unwrap()
    }

    fn placed() -> Vec<(LineSpec, Placed)> {
        vec![(
            spec(),
            Placed::One(Placement::Placed(Ends {
                a: (0.0, 0.0),
                b: (1.0, 0.0),
                origin: Origin::Rule,
            })),
        )]
    }

    fn unplaced() -> Vec<(LineSpec, Placed)> {
        vec![(
            spec(),
            Placed::One(Placement::Unplaced(Unplaced::SpotNotFound("seat".into()))),
        )]
    }

    #[test]
    fn view_outcome_precedence() {
        use CheckOutcome::*;
        use IllustrationState as S;
        assert_eq!(view_outcome(None, &placed(), false).0, S::Failed);
        for check in [Findings, Backstop, NotRun] {
            let d = drawing(DrawingSource::Styled, check, Some("x"));
            assert_eq!(
                view_outcome(Some(&d), &unplaced(), false),
                (S::NeedsCheck, Some("x".into()))
            );
        }
        let d = drawing(DrawingSource::Styled, Passed, None);
        assert_eq!(
            view_outcome(Some(&d), &unplaced(), false),
            (S::NeedsPoints, Some("Show where \"seat\" is".into()))
        );
        assert_eq!(view_outcome(Some(&d), &placed(), false), (S::ToCheck, None));
        let code = drawing(
            DrawingSource::Code,
            NotChecked,
            Some("Drawn without style — no key"),
        );
        assert_eq!(
            view_outcome(Some(&code), &unplaced(), false).0,
            S::NeedsPoints
        );
        assert_eq!(
            view_outcome(Some(&code), &placed(), false),
            (S::ToCheck, Some("Drawn without style — no key".into()))
        );
        assert_eq!(
            view_outcome(Some(&d), &placed(), true),
            (S::ToCheck, Some(UNKNOWN_UNIT.into()))
        );
    }

    #[test]
    fn value_snapshot_comparison_reads_only_shown_values() {
        let lengths = json!({"CENTIMETERS": 100, "INCHES": 254});
        assert_eq!(label_for(None, &lengths), LineLabel::NoValue);
        assert_eq!(
            label_for(
                Some(&json!({"value": "45", "unit": "CENTIMETERS"})),
                &lengths
            ),
            LineLabel::Label("45 cm".into())
        );
        assert_eq!(
            label_for(Some(&json!({"value": "80", "unit": "FURLONGS"})), &lengths),
            LineLabel::UnknownUnit
        );
        let mut a = ValuesSnapshot::new();
        a.insert("w".into(), json!({"value": "45", "unit": "CENTIMETERS"}));
        let mut b = a.clone();
        assert_eq!(a, b);
        b.insert("w".into(), json!({"value": "50", "unit": "CENTIMETERS"}));
        assert_ne!(a, b);
    }
}

#[cfg(test)]
mod cr39_tests {
    use super::*;
    use psm_core::domain::dimension_guide::{DimensionGuide, GuideLineSpec, LineSide};

    fn bench(left: bool) -> Mask {
        let mut m = Mask::new(400, 300);
        for y in 40..=259 {
            for x in 40..=359 {
                let xx = if left { x } else { 399 - x };
                if (xx <= 139) || (y >= 160 && xx >= 140) {
                    m.set(x, y, true);
                }
            }
        }
        m
    }
    fn pillar(p: u32) -> Mask {
        let mut m = Mask::new(101, 60);
        for y in 0..60 {
            for x in 0..=100 {
                if y >= 50 || x == p {
                    m.set(x, y, true);
                }
            }
        }
        m
    }
    fn table(top: bool) -> Mask {
        let mut m = Mask::new(101, 101);
        for y in 0..=100 {
            for x in 0..=100 {
                let yy = if top { y } else { 100 - y };
                if yy <= 9 || ((10..=19).contains(&x) || (81..=90).contains(&x)) && yy >= 10 {
                    m.set(x, y, true);
                }
            }
        }
        m
    }
    fn extent(side: LineSide) -> GuideLine {
        let mut spec = GuideLineSpec::extent(side);
        spec.beside = true;
        GuideLine {
            id: 1,
            view_id: 1,
            dimension_id: 1,
            position: 0,
            spec,
        }
    }
    fn put(mask: &Mask, line: &GuideLine, human: Option<NormEnds>) -> (LineSpec, Placed) {
        let mut humans = HashMap::new();
        if let Some(h) = human {
            humans.insert("1".into(), h);
        }
        place_lines(
            mask,
            &DimensionGuide::empty("t"),
            std::slice::from_ref(line),
            &SpotMap::new(),
            &ModelParts::new(),
            &humans,
            &ValuesSnapshot::new(),
        )
        .remove(0)
    }
    fn ends(a: (f64, f64), b: (f64, f64), origin: Origin) -> Placed {
        Placed::One(Placement::Placed(Ends { a, b, origin }))
    }
    #[test]
    fn cr39_c1d_engine_reads_beside() {
        let line = extent(LineSide::Right);
        let spec = line_spec(&line);
        assert_eq!(spec.side, Side::Right);
        assert!(spec.beside && !spec.moved);
        let mut fixed = line;
        fixed.spec.beside = false;
        let spec = line_spec(&fixed);
        assert!(!spec.beside && !spec.moved);
    }
    #[test]
    fn cr39_c2a_height_reach() {
        let line = extent(LineSide::Right);
        let (s, p) = put(&bench(true), &line, None);
        assert_eq!(s.side, Side::Left);
        assert!(s.moved);
        assert!(matches!(
            p,
            Placed::One(Placement::Placed(Ends {
                a: (40.0, 40.0),
                b: (40.0, 259.0),
                ..
            }))
        ));
        let (s, p) = put(&bench(false), &line, None);
        assert_eq!(s.side, Side::Right);
        assert!(!s.moved);
        assert!(matches!(
            p,
            Placed::One(Placement::Placed(Ends {
                a: (359.0, 40.0),
                b: (359.0, 259.0),
                ..
            }))
        ));
    }
    #[test]
    fn cr39_c2b_dead_zone_edges() {
        let mut line = extent(LineSide::Right);
        assert_eq!(put(&pillar(39), &line, None).0.side, Side::Left);
        assert_eq!(put(&pillar(40), &line, None).0.side, Side::Right);
        line.spec.side = LineSide::Left;
        assert_eq!(put(&pillar(60), &line, None).0.side, Side::Left);
        assert_eq!(put(&pillar(61), &line, None).0.side, Side::Right);
    }
    #[test]
    fn cr39_c2c_width_widest_row() {
        let line = extent(LineSide::Bottom);
        assert_eq!(put(&table(true), &line, None).0.side, Side::Top);
        let mut line = line;
        line.spec.side = LineSide::Top;
        assert_eq!(put(&table(false), &line, None).0.side, Side::Bottom);
    }
    #[test]
    fn cr39_c2d_other_lines_from_ends() {
        let mask = bench(true);
        let mut spec = line_spec(&extent(LineSide::Right));
        spec.rule = Rule::Spots {
            a: SpotRef::Named("a".into()),
            b: SpotRef::Named("b".into()),
        };
        assert_eq!(
            landed_side(
                &mask,
                &spec,
                &ends((60.0, 40.0), (60.0, 259.0), Origin::Model)
            ),
            Side::Left
        );
        spec.side = Side::Left;
        spec.rule = Rule::Parts {
            part: "extension".into(),
            total: false,
        };
        let parts = Placed::Parts {
            placement: PartsPlacement::Placed(vec![
                Ends {
                    a: (300.0, 171.0),
                    b: (300.0, 201.0),
                    origin: Origin::Model,
                },
                Ends {
                    a: (300.0, 210.0),
                    b: (300.0, 249.0),
                    origin: Origin::Model,
                },
            ]),
            model: None,
        };
        assert_eq!(landed_side(&mask, &spec, &parts), Side::Right);
        assert!(land(spec, Side::Right).moved);
    }
    #[test]
    fn cr39_c2e_human_ends_and_unplaced() {
        let mask = bench(true);
        let human = NormEnds {
            a: (0.85, 0.2),
            b: (0.85, 0.85),
        };
        let (spec, _) = put(&mask, &extent(LineSide::Left), Some(human));
        assert_eq!(spec.side, Side::Right);
        assert!(spec.moved);
        let mut spots = extent(LineSide::Right);
        spots.spec.rule = psm_core::domain::dimension_guide::LineRule::Spots {
            a: psm_core::domain::dimension_guide::SpotEnd::Named("a".into()),
            b: psm_core::domain::dimension_guide::SpotEnd::Named("b".into()),
        };
        let (spec, p) = put(&mask, &spots, None);
        assert_eq!(spec.side, Side::Right);
        assert!(!spec.moved && !p.is_placed());
        let (spec, p) = put(&Mask::new(400, 300), &extent(LineSide::Right), None);
        assert_eq!(spec.side, Side::Right);
        assert!(matches!(
            p,
            Placed::One(Placement::Unplaced(Unplaced::NoOutline))
        ));
    }
}
