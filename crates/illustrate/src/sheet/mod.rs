//! The drawing sheet (book 08D §32, §32A, §32B): every exported drawing on a fixed
//! 1600 × 1600 transparent canvas, the piece fitted exactly to its size in centimetres at
//! its group's scale (MC-DI8). It stands beside the old composition (`compose`, `layer`),
//! which reference drawings, examples and the measuring page keep (MC-DI13, PC-6). Lines and
//! numbers are laid out at fixed sizes and rows (`lines`, MC-DI9) with numbers measured from the
//! shaped text (`text`); a group's scale is lowered until every view keeps the safe area
//! (`scale`, MC-DI10).
//!
//! Coordinates are sheet pixels: x to the right, y down, (0, 0) the top-left corner;
//! `FLOOR = 1360` is the edge between pixel rows 1359 and 1360.
pub mod fit;
pub mod lines;
pub mod png;
pub mod scale;
pub mod text;

use crate::mask::PxBox;

/// The sheet's edge in pixels (MC-DI13).
pub const SHEET: u32 = 1600;
/// The floor line a standing view's feet stand on (§32 point 7).
pub const FLOOR: u32 = 1360;
/// The sheet's centre on both axes (§32 point 7).
pub const CENTRE: u32 = 800;
/// The safe area's margin (§32 point 10, MC-DI10).
pub const MARGIN: u32 = 100;

/// Where a view sits on the sheet (MC-DI7, MC-DI8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// Centred at x = 800, the box's bottom on `FLOOR`.
    Standing,
    /// Seen from above: centred on (800, 800).
    FromAbove,
    /// A detail view: centred on (800, 800).
    Detail,
}

/// The exact fit of one drawing (MC-DI8): the target box `width × height` placed at
/// `(x0, y0)`, the silhouette box of the framed drawing it comes from, and the factors that
/// carry a framed pixel onto the sheet (`width / source_box.width()`, the same for y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub x0: i64,
    pub y0: i64,
    pub width: u32,
    pub height: u32,
    pub source_box: PxBox,
    pub factor_x: f64,
    pub factor_y: f64,
}
