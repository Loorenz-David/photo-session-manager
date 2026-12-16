pub use crate::spots::SpotAnswer;
use serde::{Deserialize, Serialize};
pub const STYLE_INSTRUCTION: &str = "Redraw only the furniture piece in this photo as a clean, minimalist technical product illustration, like the drawings in a modern furniture catalogue. Smooth outlines of even width in dark warm brown-grey (#3B3430). Only two flat fill colours: wood, frame, legs, doors, drawers and every handle, knob, pull and metal fitting in light cream (#EFE8DE); upholstery, cushions and fabric in a slightly darker warm greige (#DDD5CA). Handles and other small parts are shown only by their outlines and are never filled with a darker colour. No ground shadow, no gradients, no shading, no wood grain, no fabric pattern, no reflections. Leave out the wall, the skirting board and the floor completely: plain pure white background (#FFFFFF), nothing else in the image. Keep exactly the same viewpoint, perspective, proportions and silhouette as the photo, and every visible part: every leg, rail, stretcher, door, drawer, handle, cushion, button and gap. Count the drawers, doors and legs in the photo and draw exactly that many. Do not add, remove, move or straighten any part. No text, no numbers, no dimension lines, no arrows.";
pub const E9_STYLE_INSTRUCTION: &str = "Redraw only the furniture piece in this photo as a clean, minimalist technical product illustration, like the drawings in a modern furniture catalogue. Smooth outlines of even width in dark warm brown-grey (#3B3430). Flat colour fills with no texture: wood, frame and legs in light cream (#EFE8DE); upholstery, cushions and fabric in warm greige (#CDC3B6); metal handles, knobs and buttons in mid warm grey (#9E968D). No ground shadow, no gradients, no wood grain, no fabric pattern, no reflections. Leave out the wall, the skirting board and the floor completely: plain pure white background (#FFFFFF), nothing else in the image. Keep exactly the same viewpoint, perspective, proportions and silhouette as the photo, and every visible part: every leg, rail, stretcher, door, drawer, handle, cushion, button and gap. Do not add, remove, move or straighten any part. No text, no numbers, no dimension lines, no arrows.";
pub const LEGACY_STYLE_INSTRUCTION: &str = "Redraw only the furniture piece in this photo as a clean, minimalist technical product illustration, like the line drawings in a design catalogue. Thin uniform dark grey outlines (#262626), flat very light warm grey fill (#F1EEE9), no shading, no gradients, no texture, no wood grain, no fabric pattern, no reflections, no shadow. Leave out the wall, the skirting board and the floor completely: plain pure white background (#FFFFFF), nothing else in the image. Keep exactly the same viewpoint, perspective, proportions and silhouette as the photo, and every visible part: every leg, rail, stretcher, door, drawer, handle, cushion and gap. Do not add, remove, move or straighten any part. No text, no numbers, no dimension lines, no arrows.";
pub const CHECK_INSTRUCTION: &str = "You check a product line drawing against the photo it was drawn from. The drawing is meant to be simplified: no colour, texture, grain, fabric, shadow or background. Ignore those. Report only structural differences a buyer would care about: a part visible in the photo that is missing in the drawing (a leg, rail, stretcher, door, drawer, handle, armrest, cushion, shelf), a part in the drawing that is not in the photo, or a clearly different shape or proportion. faithful = true only if there are none.";
pub const SPOTS_INSTRUCTION: &str = "You locate named spots on a furniture line drawing. For each name give the exact spot as x, y in normalised image coordinates (0,0 top-left, 1,1 bottom-right), on the drawn outline of the piece. found=false (x=y=0) if the spot is not visible or you are unsure. For each Parts line, find every separate <part> of the piece along the named side and give where each one starts and ends, in the order given. Return none if you cannot see them.";
pub fn style_prompt(instruction: &str, correction: Option<&str>) -> String {
    match correction {
        None => instruction.to_owned(),
        Some(note) => format!("{instruction}\n\nCorrections: {note}"),
    }
}
/// The spots call's input: the spot names (when any), then one `Parts:` line per parts question
/// (LC6 (d)), each telling how many parts are expected (PM.2).
pub fn spots_input_text(names: &[String], parts: &[crate::spots::PartsQuestion]) -> String {
    use crate::lines::Side;
    let mut lines = Vec::new();
    if !names.is_empty() || parts.is_empty() {
        lines.push(format!("Spots, answer in this order: {}", names.join("; ")));
    }
    for question in parts {
        let (side, order) = match question.side {
            Side::Top => ("top", "left to right"),
            Side::Bottom => ("bottom", "left to right"),
            Side::Left => ("left", "top to bottom"),
            Side::Right => ("right", "top to bottom"),
        };
        lines.push(format!(
            "Parts: {} — along the {side}, {order} — {} expected",
            question.name, question.count
        ));
    }
    lines.join("\n")
}
pub fn check_schema() -> serde_json::Value {
    serde_json::json!({"type":"object","additionalProperties":false,"required":["faithful","missing_parts","extra_parts","shape_differences"],"properties":{"faithful":{"type":"boolean"},"missing_parts":{"type":"array","items":{"type":"string"}},"extra_parts":{"type":"array","items":{"type":"string"}},"shape_differences":{"type":"array","items":{"type":"string"}}}})
}
pub fn spots_schema() -> serde_json::Value {
    serde_json::json!({"type":"object","additionalProperties":false,"required":["points","parts"],"properties":{"points":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","found","x","y"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"x":{"type":"number"},"y":{"type":"number"}}}},"parts":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","side","found"],"properties":{"name":{"type":"string"},"side":{"type":"string"},"found":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["start_x","start_y","end_x","end_y"],"properties":{"start_x":{"type":"number"},"start_y":{"type":"number"},"end_x":{"type":"number"},"end_y":{"type":"number"}}}}}}}}})
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckAnswer {
    pub faithful: bool,
    pub missing_parts: Vec<String>,
    pub extra_parts: Vec<String>,
    pub shape_differences: Vec<String>,
}
impl CheckAnswer {
    pub fn findings(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.extend(self.missing_parts.iter().cloned());
        out.extend(self.extra_parts.iter().cloned());
        out.extend(self.shape_differences.iter().cloned());
        if !self.faithful && out.is_empty() {
            out.push("The drawing does not match the photo".into());
        }
        out
    }
}
