//! Lines, values and the delivered WebP (master plan illustrator §5 DI1, DI2, DI3.7). Every
//! number comes from the item's field values at render time (HD1); every line end comes from the
//! drawing's silhouette, the spots answer or the photographer's points (HD3); the WebP is derived
//! and rebuilt whenever a value or a point changes.

use std::collections::{BTreeMap, HashMap};

use psm_core::{
    Error, Result,
    domain::{
        attribute::{AiStatus, CoreType},
        dimension_guide::{DimensionGuide, GuideLine},
        illustration::{CheckOutcome, DrawingSource, IllustrationDrawing, IllustrationState},
    },
    mechanisms::lengths,
    ports::store::StoreTx,
};
use psm_illustrate::{
    clear::{Cleared, clear_white},
    compose::{ComposeOptions, compose},
    encode::{MAX_COLOURS, reduce_colours, webp_lossless},
    label::cm_label,
    layer::DrawnLine,
    lines::{Ends, LineSpec, NormEnds, Origin, Placement, Rule, SpotRef, Unplaced, place},
    mask::Mask,
    spots::SpotMap,
};
use rusqlite::OptionalExtension;
use serde_json::{Value as Json, json};

use crate::store::db;

/// The reason a code drawing's views carry (design §2).
pub fn code_reason(why: &str) -> String {
    format!("Drawn without style — {why}")
}
/// DI3.3: the backstop's reason.
pub const BACKSTOP_REASON: &str = "The drawing's shape differs from the photo";
/// DI3.5: no cut-out and no style.
pub const NO_CUTOUT_REASON: &str = "The piece could not be cut out of the photo";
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
    serde_json::from_value(value).unwrap_or(LineSpec {
        id: line.id.to_string(),
        rule: Rule::Extent,
        side: psm_illustrate::lines::Side::Bottom,
        row: 0,
        direction: psm_illustrate::lines::Direction::Straight,
        flip: false,
    })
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
    Json::Array(
        lines
            .iter()
            .map(|l| json!({"line_id": l.id, "dimension_id": l.dimension_id, "spec": l.spec}))
            .collect(),
    )
    .to_string()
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

/// The field key a line shows.
pub fn line_key(guide: &DimensionGuide, line: &GuideLine) -> Option<String> {
    guide
        .dimensions
        .iter()
        .find(|d| d.id == line.dimension_id)
        .map(|d| d.attribute_key.clone())
}

/// The photographer's points of an illustration, by line id (normalised 0..1 of the drawing).
pub fn human_points(text: &str) -> HashMap<String, NormEnds> {
    serde_json::from_str(text).unwrap_or_default()
}

/// DI2.7 precedence per line: human, else the model's spots, else the rule.
pub fn place_lines(
    silhouette: &Mask,
    lines: &[GuideLine],
    spots: &SpotMap,
    human: &HashMap<String, NormEnds>,
) -> Vec<(LineSpec, Placement)> {
    lines
        .iter()
        .map(|line| {
            let spec = line_spec(line);
            let placement = place(silhouette, &spec, spots, human.get(&spec.id).copied());
            (spec, placement)
        })
        .collect()
}

fn origin_name(origin: Origin) -> &'static str {
    match origin {
        Origin::Rule => "rule",
        Origin::Model => "model",
        Origin::Human => "human",
    }
}

fn unplaced_name(reason: &Unplaced) -> String {
    match reason {
        Unplaced::NoEmptySpan => "no_empty_span".into(),
        Unplaced::NoOutline => "no_outline".into(),
        Unplaced::SpotNotFound(name) => format!("spot_not_found:{name}"),
    }
}

/// DI2.9: `{"<line id>": {"a": [x, y], "b": [x, y], "origin", "unplaced"}}` in drawing pixels.
pub fn geometry_json(placed: &[(LineSpec, Placement)]) -> String {
    let mut out = serde_json::Map::new();
    for (spec, placement) in placed {
        let entry = match placement {
            Placement::Placed(ends) => json!({
                "a": [ends.a.0, ends.a.1],
                "b": [ends.b.0, ends.b.1],
                "origin": origin_name(ends.origin),
                "unplaced": null,
            }),
            Placement::Unplaced(reason) => json!({
                "a": null, "b": null, "origin": null, "unplaced": unplaced_name(reason),
            }),
        };
        out.insert(spec.id.clone(), entry);
    }
    Json::Object(out).to_string()
}

/// The stored geometry back as placements, for the given lines (a line with no entry is
/// unplaced).
pub fn placements_from_geometry(text: &str, lines: &[GuideLine]) -> Vec<(LineSpec, Placement)> {
    let geometry: Json = serde_json::from_str(text).unwrap_or(Json::Null);
    let point = |v: &Json| -> Option<(f64, f64)> { Some((v[0].as_f64()?, v[1].as_f64()?)) };
    lines
        .iter()
        .map(|line| {
            let spec = line_spec(line);
            let entry = &geometry[&spec.id];
            let placement = match (point(&entry["a"]), point(&entry["b"])) {
                (Some(a), Some(b)) => Placement::Placed(Ends {
                    a,
                    b,
                    origin: match entry["origin"].as_str() {
                        Some("human") => Origin::Human,
                        Some("model") => Origin::Model,
                        _ => Origin::Rule,
                    },
                }),
                _ => Placement::Unplaced(match entry["unplaced"].as_str() {
                    Some(text) if text.starts_with("spot_not_found:") => {
                        Unplaced::SpotNotFound(text["spot_not_found:".len()..].to_owned())
                    }
                    Some("no_empty_span") => Unplaced::NoEmptySpan,
                    _ => Unplaced::NoOutline,
                }),
            };
            (spec, placement)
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

/// The first spot name an unplaced line waits for, for the card's "Show where …".
fn first_missing_spot(placed: &[(LineSpec, Placement)]) -> Option<String> {
    placed.iter().find_map(|(spec, placement)| match placement {
        Placement::Unplaced(Unplaced::SpotNotFound(name)) => Some(name.clone()),
        Placement::Unplaced(_) => match &spec.rule {
            Rule::Spots { a, .. } => match a {
                SpotRef::Named(name) => Some(name.clone()),
                SpotRef::Floor => None,
            },
            _ => None,
        },
        Placement::Placed(_) => None,
    })
}

/// The values the drawing shows: per field key, a Dimension's `{"value", "unit"}` (DI1.3), a
/// decimal's canonical string or a list's canonical array (LC5 (a)), absent when the item has no
/// value for it (no row, a cleared row, an invalid row, an empty list).
pub type ValuesSnapshot = BTreeMap<String, Json>;

/// The core type of a field key (the definition's, first integration); `None` when unknown.
fn core_type_of(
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

/// One view drawn: its lines with labels, and whether a unit was unknown.
pub struct Drawn {
    pub lines: Vec<DrawnLine>,
    pub unknown_unit: bool,
}

/// The lines to draw: a placed line with a value (a number, or none for an unknown unit); a line
/// without a value is not drawn (08D §5.4).
pub fn drawn_lines(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    placed: &[(LineSpec, Placement)],
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
    highlight: Option<i64>,
) -> Drawn {
    let mut out = Vec::new();
    let mut unknown_unit = false;
    for (line, (spec, placement)) in lines.iter().zip(placed) {
        if !matches!(placement, Placement::Placed(_)) {
            continue;
        }
        let key = line_key(guide, line).unwrap_or_default();
        let label = match label_for(values.get(&key), lengths.get(&key).unwrap_or(&Json::Null)) {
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
            highlight: highlight == Some(line.id),
        });
    }
    Drawn {
        lines: out,
        unknown_unit,
    }
}

/// Drawing + lines → reduced colours → lossless WebP (the engine's pipeline, ID1 §4.1).
pub fn webp(drawing: &image::RgbaImage, lines: &[DrawnLine], numbers: bool) -> Vec<u8> {
    let composed = compose(
        drawing,
        lines,
        ComposeOptions {
            numbers,
            max_edge: 1600,
        },
    );
    webp_lossless(&reduce_colours(&composed, MAX_COLOURS))
}

/// DI3.7: a view's state and reason, first match wins: the drawing failed → failed; the check
/// found something, hit the backstop or could not run → needs check; a line is unplaced → needs
/// points; else to check. A code drawing's reason says it was drawn without style.
pub fn view_outcome(
    drawing: Option<&IllustrationDrawing>,
    placed: &[(LineSpec, Placement)],
    unknown_unit: bool,
) -> (IllustrationState, Option<String>) {
    let Some(drawing) = drawing else {
        return (IllustrationState::Failed, Some(NO_CUTOUT_REASON.to_owned()));
    };
    let (state, reason) = match drawing.check {
        CheckOutcome::Findings | CheckOutcome::Backstop | CheckOutcome::NotRun => {
            (IllustrationState::NeedsCheck, drawing.reason.clone())
        }
        _ if placed
            .iter()
            .any(|(_, p)| matches!(p, Placement::Unplaced(_))) =>
        {
            (
                IllustrationState::NeedsPoints,
                Some(first_missing_spot(placed).map_or_else(
                    || "Place the points of a line".to_owned(),
                    |name| show_where(&name),
                )),
            )
        }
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

/// The values a view's lines show now: its lines' keys that have a value (DI1.3).
pub fn shown_values(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    values: &ValuesSnapshot,
) -> ValuesSnapshot {
    lines
        .iter()
        .filter_map(|l| line_key(guide, l))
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
}

pub fn compose_view(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    drawing: &IllustrationDrawing,
    cleared: &Cleared,
    placed: &[(LineSpec, Placement)],
    values: &ValuesSnapshot,
    lengths: &HashMap<String, Json>,
) -> Composed {
    let shown = shown_values(guide, lines, values);
    let drawn = drawn_lines(guide, lines, placed, &shown, lengths, None);
    let webp = webp(&cleared.drawing, &drawn.lines, true);
    let (state, reason) = view_outcome(Some(drawing), placed, drawn.unknown_unit);
    Composed {
        state,
        reason,
        geometry: geometry_json(placed),
        values_snapshot: serde_json::to_string(&shown).unwrap_or_default(),
        webp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn placed() -> Vec<(LineSpec, Placement)> {
        vec![(
            spec(),
            Placement::Placed(Ends {
                a: (0.0, 0.0),
                b: (1.0, 0.0),
                origin: Origin::Rule,
            }),
        )]
    }

    fn unplaced() -> Vec<(LineSpec, Placement)> {
        vec![(
            spec(),
            Placement::Unplaced(Unplaced::SpotNotFound("seat".into())),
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
