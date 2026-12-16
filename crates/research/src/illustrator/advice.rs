//! MV.5 (08D §28.3; UCc): advice on a guide line's setup, read by the research tool's
//! `guide-advice`. The owner's stored guides are never rewritten (D14): the advice is printed, the
//! owner changes the lines in Settings › Views.
use psm_core::domain::dimension_guide::{GuideLineSpec, LineRule, SpotEnd};

/// A width line placed by spots.
pub const WIDTH_ADVICE: &str = "use Extent (outermost left to outermost right of the silhouette)";
/// A seat-depth line whose named ends do not say front and backrest.
pub const SEAT_DEPTH_ADVICE: &str =
    "name both ends: \"front edge of the seat\" → \"where the seat meets the backrest\"";
/// A parts line whose part word is its field's name.
pub const PARTS_ADVICE: &str = "name the parts (e.g. \"leaf\"), not the field";

/// The advice for one line, from its dimension's `label` (as the guide shows it), its field
/// `key` and its spec; `None` when the line already follows the suggestions.
/// - a width line (label or key containing "width", neither containing "seat" or "backrest")
///   on `spots` → `WIDTH_ADVICE`;
/// - a seat-depth line (label or key containing both "seat" and "depth") on `spots` whose named
///   ends do not mention both "front" and "backrest" → `SEAT_DEPTH_ADVICE`;
/// - a `parts` line whose part word equals the field's key or label (ASCII case-insensitive), or
///   whose key ends with ".<word>" → `PARTS_ADVICE`.
pub fn spec_advice(label: &str, key: &str, spec: &GuideLineSpec) -> Option<&'static str> {
    let (label, key) = (label.to_lowercase(), key.to_lowercase());
    let names = [label.as_str(), key.as_str()];
    let any = |word: &str| names.iter().any(|n| n.contains(word));
    match &spec.rule {
        LineRule::Spots { a, b } => {
            if any("width") && !any("seat") && !any("backrest") {
                return Some(WIDTH_ADVICE);
            }
            let seat_depth = names
                .iter()
                .any(|n| n.contains("seat") && n.contains("depth"));
            let ends = [a, b]
                .iter()
                .filter_map(|end| match end {
                    SpotEnd::Named(name) => Some(name.to_lowercase()),
                    SpotEnd::Floor => None,
                })
                .collect::<Vec<_>>()
                .join(" ");
            (seat_depth && !(ends.contains("front") && ends.contains("backrest")))
                .then_some(SEAT_DEPTH_ADVICE)
        }
        LineRule::Parts { part, .. } => {
            let word = part.trim().to_lowercase();
            (!word.is_empty()
                && (word == key || word == label || key.ends_with(&format!(".{word}"))))
            .then_some(PARTS_ADVICE)
        }
        _ => None,
    }
}
