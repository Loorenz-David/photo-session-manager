//! `IllustratorApi`: what the app asks of the dimension illustrator (master plan illustrator
//! §4.3, §5 IS, KG). Implemented for `ResearchService` in `api_impl.rs`; the wiring hands it out
//! as `AppHandles::illustrator` (ID2·U5).

use std::path::PathBuf;

use psm_core::Result;
use serde::{Deserialize, Serialize};

use super::{
    config::IllustratorSettings,
    redo::RedoStatus,
    setup::{
        AssistantStatus, ExampleLine, ExampleOutline, ExampleSourceOption, RuleDraft,
        SetupUserAnswer, TryCandidate, TryResult,
    },
};
use psm_core::domain::dimension_guide::ViewExample;

/// One card of the strip (IS1): one per guide view of the session's item type, guide order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IllustrationCard {
    /// `None`: the view has no illustration row yet (`waiting`).
    pub illustration_id: Option<i64>,
    pub view_id: i64,
    pub name: String,
    /// The container's shooting number (`None`: the view has no container).
    pub shot: Option<i64>,
    pub detail_of: Option<i64>,
    /// The stored state (snake_case); `queued` while a run for its source photo waits in the
    /// line, `drawing` while it runs (QS.2). With no row (UCl VW.1, VW.4): `waiting` when the
    /// view's container is empty, `preparing` while its photo's preview is not ready, `ready`
    /// when the photo is in place (the scan places or draws it, or Draw does). First of all, why
    /// it cannot be drawn now (MC-DI12): `not_set_up`, `waiting`, `waiting_values` (`reason`: the
    /// missing measurements), or `too_many_lines` when no scale fits its lines (DS7, MC-DI10).
    pub state: String,
    /// QS.2: with `queued`, how many runs start before it (the running run counts as one);
    /// `None` otherwise.
    pub queue_before: Option<u32>,
    pub approved: bool,
    /// True only for a currently approved drawing approved by a publish confirmation.
    pub approved_by_publish: bool,
    pub reason: Option<String>,
    /// The delivered file (the name is kept, MC-DI13): `.webp` or `.png`, the row's format.
    pub webp_path: Option<PathBuf>,
    /// "Use other attempt" is possible (the drawing kept a second attempt).
    pub other_attempt: bool,
    /// The names of the view's lines that could not be placed.
    pub unplaced: Vec<String>,
    pub offer_not_on_piece: Option<CardLine>,
    pub left_out: Vec<CardLine>,
    pub corrections_today: u32,
    pub max_corrections: u32,
    /// ID3: the photo the view is (or will be) drawn from: the illustration's source photo,
    /// else the photo in the view's container now.
    pub source_photo_id: Option<i64>,
    /// ID3: why the drawing was made by code instead of the style ("Drawn without style — …"),
    /// `None` for a styled drawing.
    pub style_note: Option<String>,
    /// IC4 (TP3): the valid tap on the source photo (0..1 of the whole, unturned preview).
    pub piece_tap: Option<(f64, f64)>,
    /// LC7 (e): one text per repeated-parts line of the view whose list has entries,
    /// `<dimension name>: 50 cm, 50 cm` (entries in order); none otherwise.
    pub captions: Vec<String>,
    /// UCm SC.5: the photo the owner chose for this view while the choice is in force (SC.2),
    /// else `None`.
    pub chosen_photo_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardLine {
    pub line_id: i64,
    pub name: String,
}

/// The strip of one session (IS1). No card: the strip is not shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IllustrationsView {
    pub needs_approval: bool,
    /// ID3: the session's item type (the guide's owner), for the "Kept as the … guide for …"
    /// words; empty when the session has no item.
    pub item_type: String,
    pub cards: Vec<IllustrationCard>,
}

/// What "Keep as guide" did (KG.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum KeepResult {
    Kept {
        kept_at: i64,
    },
    /// The view already has a reference kept at `kept_at`; nothing changed.
    NeedsConfirm {
        kept_at: i64,
    },
}

/// ID3 (08D §7.2): one line of a view as Place points shows it. Ends are in the drawing's frame,
/// 0..1 each way (what `points_set` takes); `None` while the line is unplaced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceLine {
    pub line_id: i64,
    /// The dimension's label, else its field key. Never a value (HD1).
    pub name: String,
    /// `top`, `bottom`, `left`, `right`.
    pub side: String,
    /// `straight` or `aligned`.
    pub direction: String,
    pub a: Option<(f64, f64)>,
    pub b: Option<(f64, f64)>,
    /// `rule`, `model` or `human`; `None` while unplaced.
    pub origin: Option<String>,
    /// LC7 (b): the part (1-based) of a parts line, listed once per part; `None` otherwise.
    pub part: Option<u32>,
}

/// ID3 (08D §7.2): a drawing without its lines and numbers, and the view's lines normalised on it:
/// the sheet for Place points (MC-DI8), the drawing layer alone for the measuring page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceView {
    pub drawing_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub lines: Vec<PlaceLine>,
}

/// FR (UCe, master plan §4.4): a drawing's stored framing (`CompositionValues` JSON, `None`
/// without one) and the unframed drawing layer the framing tool works on, with its size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingFrameView {
    pub framing: Option<String>,
    pub width: u32,
    pub height: u32,
    pub drawing_path: PathBuf,
}

/// ID3 (§4.5): one house-style example: its name in the research file store and a copy the
/// screen can show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleExample {
    pub sha: String,
    pub path: PathBuf,
}

pub trait IllustratorApi: Send + Sync {
    fn try_candidates(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<TryCandidate>>;
    fn try_on(&self, view_id: i64, set_id: Option<i64>, ids: &[i64]) -> Result<Vec<TryResult>>;
    fn assistant_status(&self) -> Result<AssistantStatus>;
    fn setup_begin(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft>;
    fn setup_finish(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft>;
    fn setup_answer_begin(
        &self,
        draft_id: i64,
        answer: SetupUserAnswer,
    ) -> Result<psm_core::domain::dimension_guide::LineDraft>;
    fn setup_by_hand(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft>;
    fn setup_fix_begin(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        illustration_id: i64,
        at: psm_core::domain::dimension_guide::SetupEnd,
    ) -> Result<psm_core::domain::dimension_guide::LineDraft>;
    fn example_outline(&self, view_id: i64) -> Result<Option<ExampleOutline>>;
    fn example_outline_for(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<ExampleOutline>>;
    fn lines_on_example(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<ExampleLine>>;
    /// XG8 (c) (CR40): the lines that cross on the view's ready example drawing; no call.
    fn example_crossings(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<crate::illustrator::setup::Crossing>>;
    /// RC on the view's ready example; in a set, on the example of the set's shot (EX.1).
    fn rule_for(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        draft: &RuleDraft,
    ) -> Result<psm_core::domain::dimension_guide::GuideLineSpec>;
    /// DR.5: a confirmed line's ends moved (RC again; the line's own choices stay).
    fn line_move(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        a: psm_core::domain::dimension_guide::SetupEnd,
        b: psm_core::domain::dimension_guide::SetupEnd,
    ) -> Result<psm_core::domain::dimension_guide::Confirmed>;
    /// The ready example drawing's file, or `None` (VA3b: the Views page's canvas shows it).
    fn example_path(&self, view_id: i64, container_id: i64) -> Result<Option<PathBuf>>;
    fn sample_values(
        &self,
        item_type: &str,
    ) -> Result<std::collections::BTreeMap<String, serde_json::Value>>;
    fn published_labels(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<(String, String)>>;
    fn example_render(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        highlight: Option<i64>,
    ) -> Result<PathBuf>;
    fn example_get(&self, view_id: i64, container_id: i64) -> Result<Option<ViewExample>>;
    fn example_sources(
        &self,
        item_type: &str,
        view_id: Option<i64>,
        container_id: i64,
    ) -> Result<Vec<ExampleSourceOption>>;
    fn example_begin(&self, view_id: i64, container_id: i64) -> Result<ViewExample>;
    fn example_finish(&self, view_id: i64, container_id: i64) -> Result<ViewExample>;
    fn example_use(
        &self,
        view_id: i64,
        container_id: i64,
        source: &ExampleSourceOption,
    ) -> Result<ViewExample>;
    fn list(&self, session_id: i64) -> Result<IllustrationsView>;
    fn approve(&self, id: i64) -> Result<()>;
    fn unapprove(&self, id: i64) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn draw(&self, session_id: i64, view_id: i64) -> Result<()>;
    fn redraw(&self, id: i64) -> Result<()>;
    /// UCm SC.1: the owner's shot for one view, drawn at once by Draw's rule.
    fn shot_choose(&self, session_id: i64, view_id: i64, photo_id: i64) -> Result<()>;
    /// UCm SC.3: drops the view's chosen shot; the view follows its container again.
    fn shot_follow(&self, session_id: i64, view_id: i64) -> Result<()>;
    fn cancel(&self, id: i64) -> Result<()>;
    /// ID3: cancel the run of a source photo whose view has no illustration yet.
    fn cancel_source(&self, session_id: i64, photo_id: i64) -> Result<()>;
    fn points_get(&self, id: i64) -> Result<PlaceView>;
    /// DS8: the drawing layer and the lines on it, for the measuring page.
    fn drawing_get(&self, id: i64) -> Result<PlaceView>;
    /// ID3: store an image file as a house-style example; returns its name (SHA-256).
    fn example_add(&self, path: &std::path::Path) -> Result<String>;
    /// ID3: the saved examples with a file the screen can show.
    fn examples(&self) -> Result<Vec<StyleExample>>;
    fn use_other(&self, id: i64) -> Result<()>;
    fn points_set(
        &self,
        id: i64,
        line_id: i64,
        part: Option<u32>,
        a: (f64, f64),
        b: (f64, f64),
    ) -> Result<()>;
    fn points_reset(&self, id: i64, line_id: i64, part: Option<u32>) -> Result<()>;
    fn not_on_piece(&self, id: i64, line_id: i64) -> Result<()>;
    fn show_again(&self, id: i64, line_id: i64) -> Result<()>;
    fn send_back(&self, id: i64, note: &str) -> Result<()>;
    /// IC4 (TP2, IS9): redraw from the object at `(x, y)` on the source photo, as a correction.
    fn tap_piece(&self, id: i64, x: f64, y: f64, note: Option<String>) -> Result<()>;
    fn keep_as_guide(&self, id: i64, replace: bool) -> Result<KeepResult>;
    /// FR (UCe): the drawing's framing and its unframed layer.
    fn frame_get(&self, id: i64) -> Result<DrawingFrameView>;
    /// FR.1–FR.2, FR.5 (UCe): stores a framing (validated) and recomposes once, no call.
    fn frame_set(&self, id: i64, framing: &str) -> Result<()>;
    /// FR.3 (UCe): clears the framing and recomposes once, no call.
    fn frame_clear(&self, id: i64) -> Result<()>;
    fn render(&self, id: i64, highlight: Option<i64>, numbers: bool) -> Result<PathBuf>;
    fn reference_render(&self, view_id: i64, highlight: Option<i64>) -> Result<PathBuf>;
    /// A session's photos, values or placement may have changed (the wiring's value events).
    fn noted(&self, session_id: i64);
    fn guide_saved(&self, item_type: &str);
    fn settings(&self) -> IllustratorSettings;
    /// DS9 (MC-DI13 "Before freezing"): the session's drawings brought to the present plan, no
    /// call; the illustrations whose file still is not what the plan says.
    fn bring_up_to_date(&self, session_id: i64) -> Result<std::collections::HashSet<i64>>;
    /// DS9 (MC-DI11): starts Redo published drawings; nothing while it runs.
    fn redo_published(&self) -> Result<()>;
    fn redo_status(&self) -> Result<RedoStatus>;
}
