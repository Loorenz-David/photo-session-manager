//! One process-wide measuring run. The adapter supplies readings; this service alone may write them.
use crate::{
    Error, Result,
    domain::{
        attribute::{CoreType, FormField, Provenance},
        dimension_guide::GuideDimension,
        measuring::{
            CloseReason, Closed, EntryView, LastWrite, MeasuringSnapshot, Notice, NoticeCode, Page,
            PhaseName, Position, RunHeader, RunView, StepDrawing, StepKind, StepView, View, Views,
        },
        tape::{REVIEW_PAUSE_MS, TapeReading},
    },
    mechanisms::measuring::{self, Decision},
    ports::{clock::Clock, store::Store},
    services::{
        attributes::AttributesService, dimension_guide::DimensionGuideService, history::History,
    },
};
use serde_json::{Value as Json, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

fn phone_grace_deadline(gone: Option<Instant>) -> Option<Instant> {
    gone.map(|at| at + Duration::from_millis(crate::domain::tape::PHONE_VIEW_GRACE_MS as u64))
}

#[cfg(test)]
mod phone_grace_tests {
    use super::*;

    #[test]
    fn last_socket_has_one_minute_grace_and_reopen_cancels_it() {
        let gone = Instant::now();
        let deadline = phone_grace_deadline(Some(gone)).unwrap();
        assert!(gone + Duration::from_millis(59_999) < deadline);
        assert_eq!(deadline, gone + Duration::from_millis(60_000));
        assert_eq!(phone_grace_deadline(None), None);
    }
}

pub struct MeasureCtx<'a> {
    pub store: &'a dyn Store,
    pub clock: &'a dyn Clock,
    pub history: &'a History,
    pub integration: Option<&'a str>,
    pub item_changed: &'a dyn Fn(i64),
    pub needs_properties: &'a dyn Fn(i64) -> bool,
}

#[derive(Clone)]
struct Step {
    dimension: GuideDimension,
    drawing: Option<StepDrawing>,
    label: String,
}

struct Run {
    id: u64,
    drawings_rev: u64,
    session_id: i64,
    item_id: i64,
    page: Page,
    steps: Vec<Step>,
    phase: PhaseName,
    position: Option<Position>,
    armed_at: Instant,
    ready_since: Instant,
    until: Option<Instant>,
    current_count: Option<u32>,
    answered_counts: BTreeMap<u32, u32>,
    mac: bool,
    phones: BTreeSet<i64>,
    phone_sockets: std::collections::BTreeMap<i64, (u32, Option<Instant>)>,
    last_write: Option<LastWrite>,
    notice: Option<Notice>,
}

pub struct MeasuringService {
    run: Option<Run>,
    socket_counts: std::collections::BTreeMap<i64, u32>,
    closed: Option<Closed>,
    next_run: u64,
    notice_id: u64,
    rev: u64,
    last: MeasuringSnapshot,
    intermediate: Vec<MeasuringSnapshot>,
}

impl MeasuringService {
    pub fn new(seed_ms: i64) -> Self {
        let rev = seed_ms.max(1) as u64 * 1_000;
        Self {
            run: None,
            socket_counts: Default::default(),
            closed: None,
            next_run: rev,
            notice_id: 0,
            rev,
            last: MeasuringSnapshot {
                rev,
                run: None,
                closed: None,
            },
            intermediate: Vec::new(),
        }
    }

    pub fn snapshot(&self) -> MeasuringSnapshot {
        self.last.clone()
    }
    pub fn next_deadline(&self) -> Option<Instant> {
        self.run.as_ref().and_then(|r| {
            r.phone_sockets
                .values()
                .filter_map(|(_, gone)| phone_grace_deadline(*gone))
                .chain(r.until)
                .min()
        })
    }
    pub fn run_id(&self) -> Option<u64> {
        self.run.as_ref().map(|r| r.id)
    }
    pub fn session_id_for(&self, run_id: u64) -> Result<i64> {
        self.run
            .as_ref()
            .filter(|r| r.id == run_id)
            .map(|r| r.session_id)
            .ok_or(Error::RunChanged)
    }
    pub fn take_intermediate(&mut self) -> Vec<MeasuringSnapshot> {
        std::mem::take(&mut self.intermediate)
    }

    fn fields(ctx: &MeasureCtx<'_>, item: i64) -> Result<Vec<FormField>> {
        Ok(
            AttributesService::new(ctx.store, ctx.clock, ctx.integration)
                .form_get(item)?
                .groups
                .into_iter()
                .flat_map(|g| g.fields)
                .collect(),
        )
    }

    fn guide(ctx: &MeasureCtx<'_>, session: i64) -> Result<Vec<Step>> {
        let guide = DimensionGuideService::new(ctx.store).for_session(session)?;
        let item = ctx
            .store
            .session(session)?
            .session
            .item_id
            .ok_or(Error::NothingToMeasure)?;
        let fields = Self::fields(ctx, item)?;
        Ok(guide
            .dimensions
            .into_iter()
            .map(|dimension| {
                let label = dimension
                    .label
                    .clone()
                    .or_else(|| {
                        fields
                            .iter()
                            .find(|f| f.definition.key == dimension.attribute_key)
                            .map(|f| f.definition.label.clone())
                    })
                    .unwrap_or_else(|| dimension.attribute_key.clone());
                let drawing = guide
                    .views
                    .iter()
                    .flat_map(|v| {
                        guide
                            .lines
                            .iter()
                            .filter(move |line| {
                                line.view_id == v.id && line.dimension_id == dimension.id
                            })
                            .map(move |line| (v, line))
                    })
                    .min_by_key(|(view, line)| (view.position, line.position))
                    .map(|(view, line)| StepDrawing {
                        view_id: view.id,
                        view_name: view.name.clone(),
                        line_id: line.id,
                    });
                Step {
                    dimension,
                    drawing,
                    label,
                }
            })
            .collect())
    }

    fn step_views(ctx: &MeasureCtx<'_>, run: &Run) -> Result<Vec<StepView>> {
        let fields = Self::fields(ctx, run.item_id)?;
        Ok(run
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let d = &step.dimension;
                let field = fields.iter().find(|f| f.definition.key == d.attribute_key);
                let kind = field
                    .map(|f| match f.definition.core_type {
                        CoreType::Decimal => StepKind::Decimal,
                        CoreType::DecimalList => StepKind::DecimalList,
                        CoreType::Dimension => StepKind::Dimension,
                        _ => StepKind::Other,
                    })
                    .unwrap_or(StepKind::Other);
                let reason = if d.field_missing {
                    Some("This field is not in the shop")
                } else if field.is_none() {
                    Some("Not in this item's form: add it with Customize fields")
                } else if kind == StepKind::Other {
                    Some("Not a length field")
                } else if kind == StepKind::Dimension
                    && field.is_some_and(|f| {
                        f.definition
                            .validations
                            .get("units")
                            .and_then(Json::as_array)
                            .is_some_and(|u| !u.iter().any(|v| v.as_str() == Some("cm")))
                    })
                {
                    Some("This field has no cm unit")
                } else {
                    None
                };
                let valid = field
                    .and_then(|f| f.value.as_ref())
                    .filter(|v| v.valid && v.is_live());
                let stored = valid.and_then(|v| v.json());
                let list = stored
                    .as_ref()
                    .and_then(Json::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str().map(str::to_owned))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let field_count = Self::count_of_field(&fields, d.count_key.as_deref());
                let count = if run.position.is_some_and(|p| p.step as usize == index) {
                    // While the step asks "How many?" its count is unknown (MC-MT7).
                    run.current_count
                } else {
                    field_count
                        .or_else(|| run.answered_counts.get(&(index as u32)).copied())
                        .or_else(|| (!list.is_empty()).then_some(list.len() as u32))
                };
                let entries = if kind == StepKind::DecimalList {
                    let shown = count.unwrap_or(0).max(list.len() as u32);
                    Some(
                        (1..=shown)
                            .map(|i| EntryView {
                                index: i,
                                value: list.get(i as usize - 1).cloned(),
                                beyond_count: count.is_some_and(|n| i > n),
                            })
                            .collect(),
                    )
                } else {
                    None
                };
                let mut view = StepView {
                    index: index as u32,
                    dimension_id: d.id,
                    key: d.attribute_key.clone(),
                    label: d
                        .label
                        .clone()
                        .or_else(|| field.map(|f| f.definition.label.clone()))
                        .unwrap_or_else(|| step.label.clone()),
                    hint: d.hint.clone(),
                    required: d.required,
                    kind,
                    available: reason.is_none(),
                    reason: reason.map(str::to_owned),
                    value: measuring::display(stored.as_ref(), kind),
                    entries,
                    count,
                    count_key: d.count_key.clone(),
                    drawing: step.drawing.clone(),
                    measured: false,
                };
                view.measured = measuring::has_value(&view);
                view
            })
            .collect())
    }

    fn count_of_field(fields: &[FormField], key: Option<&str>) -> Option<u32> {
        let field = fields.iter().find(|f| {
            Some(f.definition.key.as_str()) == key && f.definition.core_type == CoreType::Integer
        })?;
        let value = field
            .value
            .as_ref()
            .filter(|v| v.valid && v.is_live())?
            .json()?;
        value.as_u64().and_then(|n| u32::try_from(n).ok())
    }

    fn read_count(ctx: &MeasureCtx<'_>, run: &Run, step: u32) -> Result<Option<u32>> {
        let Some(d) = run.steps.get(step as usize) else {
            return Ok(None);
        };
        let fields = Self::fields(ctx, run.item_id)?;
        let field = fields
            .iter()
            .find(|f| f.definition.key == d.dimension.attribute_key);
        let list_len = field
            .and_then(|f| f.value.as_ref())
            .filter(|v| v.valid && v.is_live())
            .and_then(|v| v.json())
            .and_then(|v| v.as_array().map(|list| list.len()));
        Ok(
            Self::count_of_field(&fields, d.dimension.count_key.as_deref())
                .or_else(|| run.answered_counts.get(&step).copied())
                .or_else(|| {
                    list_len
                        .filter(|n| *n > 0)
                        .and_then(|n| u32::try_from(n).ok())
                }),
        )
    }

    fn enter(
        ctx: &MeasureCtx<'_>,
        run: &mut Run,
        position: Option<Position>,
        now: Instant,
    ) -> Result<()> {
        run.position = position;
        run.until = None;
        run.ready_since = now;
        run.current_count = position
            .map(|p| Self::read_count(ctx, run, p.step))
            .transpose()?
            .flatten();
        run.phase = match position {
            None => PhaseName::AtDone,
            Some(p)
                if run.steps.get(p.step as usize).is_some()
                    && Self::step_views(ctx, run)?[p.step as usize].kind
                        == StepKind::DecimalList
                    && run.current_count.is_none() =>
            {
                PhaseName::AskingCount
            }
            Some(_) => PhaseName::Ready,
        };
        Ok(())
    }

    fn next(ctx: &MeasureCtx<'_>, run: &Run, position: Position) -> Result<Option<Position>> {
        Ok(measuring::next_empty(
            &Self::step_views(ctx, run)?,
            position,
        ))
    }

    fn notice(&mut self, code: NoticeCode, text: String) {
        self.notice_id += 1;
        if let Some(run) = &mut self.run {
            run.notice = Some(Notice {
                id: self.notice_id,
                code,
                text,
            });
        }
    }

    fn refresh(&mut self, ctx: &MeasureCtx<'_>) -> Result<MeasuringSnapshot> {
        let view = if let Some(run) = &self.run {
            let item = ctx.store.item(run.item_id)?;
            let steps = Self::step_views(ctx, run)?;
            let empty_count = steps
                .iter()
                .filter(|s| s.available && !measuring::has_value(s))
                .count() as u32;
            Some(RunView {
                run_id: run.id,
                session_id: run.session_id,
                item_id: run.item_id,
                header: RunHeader {
                    item_type: item.item_type,
                    id_line: if item.sku.is_empty() {
                        item.barcode.unwrap_or_default()
                    } else {
                        item.sku
                    },
                },
                page: run.page,
                phase: (run.page == Page::Dimensions).then_some(run.phase),
                position: (run.page == Page::Dimensions)
                    .then_some(run.position)
                    .flatten(),
                steps,
                empty_count,
                last_write: run.last_write.clone(),
                notice: run.notice.clone(),
                views: Views {
                    mac: run.mac,
                    phones: run.phones.iter().copied().collect(),
                },
                rule_id: crate::services::template_placement::session_view(
                    ctx.store,
                    run.session_id,
                )?
                .rule_id,
                drawings_rev: run.drawings_rev,
            })
        } else {
            None
        };
        let mut next = MeasuringSnapshot {
            rev: self.rev,
            run: view,
            closed: self.closed.clone(),
        };
        if next.run != self.last.run || next.closed != self.last.closed {
            self.rev += 1;
            next.rev = self.rev;
            if let Some(run) = &mut next.run
                && let Some(last) = &mut run.last_write
                && last.rev == 0
            {
                last.rev = self.rev;
            }
            if let Some(run) = &mut self.run
                && let Some(last) = &mut run.last_write
                && last.rev == 0
            {
                last.rev = self.rev;
            }
            self.last = next;
        }
        Ok(self.last.clone())
    }

    /// 10I §13: invalidate one open run's drawing read without moving its page or step.
    pub fn drawings_changed(
        &mut self,
        ctx: &MeasureCtx<'_>,
        session_id: Option<i64>,
    ) -> Result<MeasuringSnapshot> {
        let Some(run) = &mut self.run else {
            return Ok(self.last.clone());
        };
        if session_id.is_some_and(|id| id != run.session_id) {
            return Ok(self.last.clone());
        }
        run.drawings_rev += 1;
        tracing::info!(
            "measuring.drawings_changed run={} rev={}",
            run.id,
            run.drawings_rev
        );
        self.refresh(ctx)
    }

    pub fn attach(
        &mut self,
        ctx: &MeasureCtx<'_>,
        view: View,
        session_id: i64,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        if ctx.store.active_session_id()? != Some(session_id) {
            return Err(Error::SessionChanged);
        }
        let session = ctx.store.session(session_id)?.session;
        let item_id = session.item_id.ok_or(Error::NothingToMeasure)?;
        if self
            .run
            .as_ref()
            .is_some_and(|r| r.session_id != session_id || r.item_id != item_id)
        {
            self.close(CloseReason::Rearmed);
            let closed = self.refresh(ctx)?;
            self.intermediate.push(closed);
        }
        if self.run.is_none() {
            let now = ctx.clock.mono();
            let page = if (ctx.needs_properties)(session_id) {
                Page::Properties
            } else {
                Page::Dimensions
            };
            let mut run = Run {
                id: self.next_run,
                drawings_rev: 0,
                session_id,
                item_id,
                page,
                steps: Vec::new(),
                phase: PhaseName::AtDone,
                position: None,
                armed_at: now,
                ready_since: now,
                until: None,
                current_count: None,
                answered_counts: BTreeMap::new(),
                mac: false,
                phones: BTreeSet::new(),
                phone_sockets: Default::default(),
                last_write: None,
                notice: None,
            };
            self.next_run += 1;
            self.closed = None;
            if page == Page::Dimensions {
                run.steps = Self::guide(ctx, session_id)?;
                let p = measuring::first_empty(&Self::step_views(ctx, &run)?);
                Self::enter(ctx, &mut run, p, now)?;
            }
            self.run = Some(run);
        }
        if let Some(run) = &mut self.run {
            match view {
                View::Mac => run.mac = true,
                View::Phone(id) => {
                    run.phones.insert(id);
                    let count = *self.socket_counts.get(&id).unwrap_or(&0);
                    run.phone_sockets
                        .insert(id, (count, (count == 0).then_some(ctx.clock.mono())));
                }
            }
        }
        self.refresh(ctx)
    }

    fn close(&mut self, why: CloseReason) {
        if let Some(run) = self.run.take() {
            let wire = serde_json::to_value(why).unwrap_or_default();
            tracing::info!(
                "measuring.closed run={} why={}",
                run.id,
                wire.as_str().unwrap_or("")
            );
            self.closed = Some(Closed {
                run_id: run.id,
                why,
            });
        }
    }

    pub fn detach(
        &mut self,
        ctx: &MeasureCtx<'_>,
        view: View,
        run_id: u64,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        match view {
            View::Mac => run.mac = false,
            View::Phone(id) => {
                run.phones.remove(&id);
                run.phone_sockets.remove(&id);
            }
        }
        if !run.mac && run.phones.is_empty() {
            self.close(CloseReason::ViewsLeft);
        }
        self.refresh(ctx)
    }

    pub fn forget_mac_view(&mut self, ctx: &MeasureCtx<'_>) -> Result<MeasuringSnapshot> {
        if let Some(run) = &mut self.run {
            run.mac = false;
            if run.phones.is_empty() {
                self.close(CloseReason::ViewsLeft);
            }
        }
        self.refresh(ctx)
    }

    pub fn continue_to_dimensions(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        run.steps = Self::guide(ctx, run.session_id)?;
        run.page = Page::Dimensions;
        let p = measuring::first_empty(&Self::step_views(ctx, run)?);
        Self::enter(ctx, run, p, ctx.clock.mono())?;
        self.refresh(ctx)
    }

    pub fn back_to_properties(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        run.page = Page::Properties;
        run.position = None;
        run.until = None;
        self.refresh(ctx)
    }

    pub fn choose(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        step: u32,
        entry: Option<u32>,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        if run.page != Page::Dimensions {
            return Err(Error::InvalidValue(
                "choose a dimension after Continue".into(),
            ));
        }
        let views = Self::step_views(ctx, run)?;
        let target = views
            .get(step as usize)
            .filter(|s| s.available)
            .ok_or_else(|| Error::InvalidValue("dimension unavailable".into()))?;
        let entry = if target.kind == StepKind::DecimalList {
            entry.map(|e| e.max(1))
        } else {
            None
        };
        Self::enter(ctx, run, Some(Position { step, entry }), ctx.clock.mono())?;
        if run.phase == PhaseName::Ready && views[step as usize].kind == StepKind::DecimalList {
            let refreshed = Self::step_views(ctx, run)?;
            let first_missing = refreshed[step as usize]
                .entries
                .as_ref()
                .and_then(|entries| {
                    entries
                        .iter()
                        .find(|e| !e.beyond_count && e.value.is_none())
                        .map(|e| e.index)
                });
            let requested = entry.unwrap_or(first_missing.unwrap_or(1));
            run.position = Some(Position {
                step,
                entry: Some(first_missing.map_or(requested, |missing| requested.min(missing))),
            });
        }
        self.refresh(ctx)
    }

    pub fn type_value(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        step: u32,
        entry: Option<u32>,
        text: &str,
    ) -> Result<MeasuringSnapshot> {
        let value = measuring::typed_number(text).ok_or(Error::InvalidNumber)?;
        self.choose(ctx, run_id, step, entry)?;
        // MC-MT7 typed values: the write goes to the position `choose` settled on (for a list,
        // the first missing entry when the requested one is later or absent; MC-MT8 no gaps).
        let position = self
            .run
            .as_ref()
            .and_then(|r| r.position)
            .unwrap_or(Position { step, entry });
        self.write(ctx, position, value, "Type", ctx.clock.mono())?;
        self.refresh(ctx)
    }

    pub fn answer_count(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        step: u32,
        count: i64,
    ) -> Result<MeasuringSnapshot> {
        if !(0..=99).contains(&count) {
            return Err(Error::InvalidNumber);
        }
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        if run.phase != PhaseName::AskingCount || run.position.is_none_or(|p| p.step != step) {
            return Err(Error::InvalidValue("no count requested".into()));
        }
        if let Some(key) = run
            .steps
            .get(step as usize)
            .and_then(|d| d.dimension.count_key.as_deref())
        {
            let fields = Self::fields(ctx, run.item_id)?;
            let field = fields
                .iter()
                .find(|f| f.definition.key == key)
                .ok_or_else(|| Error::InvalidValue("count field missing".into()))?;
            // The count field's own limits (MC-MT8), as numbers or numeric strings.
            let limit = |name: &str| {
                let v = field.definition.validations.get(name)?;
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|t| t.trim().parse::<f64>().ok()))
            };
            let n = count as f64;
            if limit("min").is_some_and(|min| n < min) || limit("max").is_some_and(|max| n > max) {
                return Err(Error::InvalidNumber);
            }
            let raw = json!(count);
            let value = AttributesService::new(ctx.store, ctx.clock, ctx.integration)
                .with_history(ctx.history)
                .set_value_as(run.item_id, key, raw, Provenance::Human, "Set")?;
            if !value.valid {
                return Err(Error::InvalidNumber);
            }
            (ctx.item_changed)(run.item_id);
            tracing::info!(
                "measuring.write run={} step={} key={} value={} verb=Set",
                run.id,
                step,
                key,
                count
            );
        }
        run.current_count = Some(count as u32);
        run.answered_counts.insert(step, count as u32);
        let views = Self::step_views(ctx, run)?;
        let next = if count == 0 || measuring::has_value(&views[step as usize]) {
            measuring::next_empty(&views, Position { step, entry: None })
        } else {
            Some(Position {
                step,
                entry: Some(
                    views[step as usize]
                        .entries
                        .as_ref()
                        .and_then(|entries| {
                            entries.iter().find(|e| e.value.is_none()).map(|e| e.index)
                        })
                        .unwrap_or(1),
                ),
            })
        };
        if next.is_some_and(|p| p.step != step) || next.is_none() {
            Self::enter(ctx, run, next, ctx.clock.mono())?;
        } else {
            run.position = next;
            run.phase = PhaseName::Ready;
            run.ready_since = ctx.clock.mono();
        }
        self.refresh(ctx)
    }

    /// MTC2 (book 10I §Corrections 8): Start over. Clears the value of every dimension field of
    /// the run's guide (a list to no entries) and the run's kept count answers as one history
    /// step of the session ("Start over"), through the run's write path (provenance kept human,
    /// an edit for the activity signal), and moves the run to the first step. Properties (a count
    /// field is one) are not touched. Refused, with nothing recorded, when no dimension has a value.
    pub fn start_over(&mut self, ctx: &MeasureCtx<'_>, run_id: u64) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        let run = self
            .run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)?;
        if run.page != Page::Dimensions {
            return Err(Error::InvalidValue("start over from the dimensions".into()));
        }
        // Every dimension field the run writes; one without a live value is skipped by the clear
        // (a list with some entries is cleared too, though it does not count as measured).
        let keys: Vec<String> = Self::step_views(ctx, run)?
            .into_iter()
            .filter(|s| s.available)
            .map(|s| s.key)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let cleared = AttributesService::new(ctx.store, ctx.clock, ctx.integration)
            .with_history(ctx.history)
            .clear_values(run.item_id, &keys, "Start over")?;
        if cleared == 0 {
            return Err(Error::InvalidValue("nothing to clear".into()));
        }
        (ctx.item_changed)(run.item_id);
        tracing::info!(
            "measuring.start_over run={} cleared={}",
            run.id,
            keys.join(",")
        );
        run.answered_counts.clear();
        run.last_write = None;
        run.notice = None;
        let first = measuring::first_empty(&Self::step_views(ctx, run)?);
        Self::enter(ctx, run, first, ctx.clock.mono())?;
        self.refresh(ctx)
    }

    pub fn done(&mut self, ctx: &MeasureCtx<'_>, run_id: u64) -> Result<MeasuringSnapshot> {
        self.advance(ctx, ctx.clock.mono())?;
        if self.run.as_ref().is_none_or(|r| r.id != run_id) {
            return Err(Error::RunChanged);
        }
        self.close(CloseReason::Done);
        self.refresh(ctx)
    }

    pub fn negative(&mut self, ctx: &MeasureCtx<'_>) -> Result<MeasuringSnapshot> {
        if self.run.is_some() {
            self.notice(NoticeCode::Negative, "A negative length is not used".into());
        }
        self.refresh(ctx)
    }

    pub fn reading(
        &mut self,
        ctx: &MeasureCtx<'_>,
        reading: TapeReading,
    ) -> Result<MeasuringSnapshot> {
        self.advance(ctx, reading.received_at.mono)?;
        let Some(run) = self.run.as_ref() else {
            tracing::debug!(
                "tape.no_run uuid={}",
                reading.reading_id.rsplit(':').next().unwrap_or("")
            );
            return self.refresh(ctx);
        };
        let position = run.position.unwrap_or(Position {
            step: 0,
            entry: None,
        });
        let next = if run.phase == PhaseName::Reviewing {
            Self::next(ctx, run, position)?
        } else {
            None
        };
        let next_count = next
            .and_then(|p| {
                Self::step_views(ctx, run)
                    .ok()?
                    .get(p.step as usize)
                    .cloned()
            })
            .is_some_and(|s| s.kind == StepKind::DecimalList && s.count.is_none());
        let decision = measuring::decide(
            Some((run.page, run.phase, position, run.armed_at, run.ready_since)),
            reading.origin,
            reading.received_at.mono,
            next,
            next_count,
        );
        match decision {
            Decision::NoRun => {}
            Decision::Stored => {
                self.notice(NoticeCode::Syncing, "Tape memory still loading".into())
            }
            Decision::BeforeArming => {
                tracing::debug!("tape.ignored run={} why=before_arming", run.id)
            }
            Decision::Properties => {
                self.notice(NoticeCode::Properties, "Continue to measure first".into())
            }
            Decision::CountNeeded => {
                let label = self
                    .last
                    .run
                    .as_ref()
                    .and_then(|v| v.steps.get(position.step as usize))
                    .map(|s| s.label.clone())
                    .unwrap_or_default();
                self.notice(
                    NoticeCode::CountNeeded,
                    format!("How many {label}? Enter the number first"),
                );
            }
            Decision::AtDone => self.notice(
                NoticeCode::AtDone,
                "Choose a dimension to measure it again".into(),
            ),
            Decision::NothingLeft => {
                let run = self.run.as_mut().unwrap();
                run.phase = PhaseName::AtDone;
                run.position = None;
                run.until = None;
                self.notice(NoticeCode::NothingLeft, "Nothing left to measure".into());
            }
            Decision::NextCount => {
                Self::enter(ctx, self.run.as_mut().unwrap(), next, ctx.clock.mono())?;
                let label = self
                    .last
                    .run
                    .as_ref()
                    .and_then(|v| next.and_then(|p| v.steps.get(p.step as usize)))
                    .map(|s| s.label.clone())
                    .unwrap_or_default();
                self.notice(
                    NoticeCode::CountNeeded,
                    format!("How many {label}? Enter the number first"),
                );
            }
            Decision::BeforeReady => {
                tracing::debug!("tape.ignored run={} why=before_ready", run.id)
            }
            Decision::WriteNext(p) | Decision::WriteCurrent(p) => {
                if matches!(decision, Decision::WriteNext(_)) {
                    let run = self.run.as_mut().unwrap();
                    let previous = run.position;
                    let count = run.current_count;
                    Self::enter(ctx, run, Some(p), ctx.clock.mono())?;
                    if previous.is_some_and(|old| old.step == p.step) {
                        run.current_count = count;
                        run.phase = PhaseName::Ready;
                    }
                }
                let cm = measuring::cm_from_um(reading.length_um);
                self.write(ctx, p, cm.to_string(), "Measure", reading.received_at.mono)?;
            }
        }
        self.refresh(ctx)
    }

    fn write(
        &mut self,
        ctx: &MeasureCtx<'_>,
        p: Position,
        number: String,
        verb: &str,
        at: Instant,
    ) -> Result<()> {
        if let Some(run) = &self.run
            && let Some(step) = Self::step_views(ctx, run)?
                .get(p.step as usize)
                .filter(|s| !s.available)
                .cloned()
        {
            let next = Self::next(ctx, run, p)?;
            Self::enter(ctx, self.run.as_mut().unwrap(), next, at)?;
            self.notice(
                NoticeCode::WriteFailed,
                format!("{} could not be saved", step.label),
            );
            return Ok(());
        }
        let Some(run) = &mut self.run else {
            return Ok(());
        };
        let steps = Self::step_views(ctx, run)?;
        let Some(step) = steps.get(p.step as usize) else {
            return Ok(());
        };
        let stored = Self::fields(ctx, run.item_id)?
            .into_iter()
            .find(|f| f.definition.key == step.key)
            .and_then(|f| f.value)
            .filter(|v| v.valid && v.is_live())
            .and_then(|v| v.json());
        let list = stored.as_ref().and_then(Json::as_array).map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        });
        let entry = (step.kind == StepKind::DecimalList).then(|| p.entry.unwrap_or(1));
        let raw = measuring::reading_value(step.kind, &number, list.as_deref(), entry)
            .ok_or_else(|| Error::InvalidValue("not a writable entry of a length field".into()))?;
        let label = step.label.clone();
        let saved = match AttributesService::new(ctx.store, ctx.clock, ctx.integration)
            .with_history(ctx.history)
            .set_value_as(run.item_id, &step.key, raw, Provenance::Human, verb)
        {
            Ok(saved) => saved,
            Err(error) => {
                // MC-MT7: a failed write leaves the value as it was and moves on to next-empty.
                tracing::warn!(
                    "measuring.write_failed run={} step={} key={} error={}",
                    run.id,
                    p.step,
                    step.key,
                    error.code()
                );
                let next = Self::next(ctx, run, p)?;
                Self::enter(ctx, run, next, at)?;
                self.notice(
                    NoticeCode::WriteFailed,
                    format!("{label} could not be saved"),
                );
                return Ok(());
            }
        };
        (ctx.item_changed)(run.item_id);
        tracing::info!(
            "measuring.write run={} step={} key={} value={} verb={}",
            run.id,
            p.step,
            step.key,
            number,
            verb
        );
        run.phase = PhaseName::Reviewing;
        run.position = Some(p);
        run.until = Some(at + Duration::from_millis(REVIEW_PAUSE_MS as u64));
        run.last_write = Some(LastWrite {
            step: p.step,
            entry: p.entry,
            value: number.clone(),
            rev: 0,
        });
        run.notice = None;
        if !saved.valid {
            self.notice(
                NoticeCode::OutOfLimits,
                format!("{}: {} is outside the field's limits", step.label, number),
            );
        }
        Ok(())
    }

    pub fn session_changed(
        &mut self,
        ctx: &MeasureCtx<'_>,
        session_id: i64,
    ) -> Result<MeasuringSnapshot> {
        if let Some(run) = &self.run
            && run.session_id == session_id
        {
            let current = ctx
                .store
                .session(session_id)
                .ok()
                .and_then(|s| s.session.item_id);
            if current != Some(run.item_id) || ctx.store.item(run.item_id).is_err() {
                self.close(CloseReason::ItemChanged);
            }
        }
        self.refresh(ctx)
    }
    pub fn active_changed(
        &mut self,
        ctx: &MeasureCtx<'_>,
        active: Option<i64>,
    ) -> Result<MeasuringSnapshot> {
        if self
            .run
            .as_ref()
            .is_some_and(|r| Some(r.session_id) != active)
        {
            self.close(CloseReason::SessionSwitched);
        }
        self.refresh(ctx)
    }
    pub fn phone_sockets(
        &mut self,
        ctx: &MeasureCtx<'_>,
        pairing: i64,
        open: bool,
    ) -> Result<MeasuringSnapshot> {
        let count = self.socket_counts.entry(pairing).or_default();
        *count = if open {
            count.saturating_add(1)
        } else {
            count.saturating_sub(1)
        };
        if let Some(run) = &mut self.run {
            let state = run.phone_sockets.entry(pairing).or_insert((0, None));
            if open {
                state.0 = *count;
                state.1 = None;
            } else {
                state.0 = *count;
                if state.0 == 0 && run.phones.contains(&pairing) {
                    state.1 = Some(ctx.clock.mono());
                }
            }
        }
        self.refresh(ctx)
    }

    pub fn advance(&mut self, ctx: &MeasureCtx<'_>, now: Instant) -> Result<MeasuringSnapshot> {
        if let Some(run) = &mut self.run {
            let expired: Vec<i64> = run
                .phone_sockets
                .iter()
                .filter_map(|(&id, (_, gone))| {
                    phone_grace_deadline(*gone)
                        .filter(|at| now >= *at)
                        .map(|_| id)
                })
                .collect();
            for id in expired {
                run.phones.remove(&id);
                run.phone_sockets.remove(&id);
            }
            if !run.mac && run.phones.is_empty() {
                self.close(CloseReason::ViewsLeft);
            }
        }
        if let Some(run) = &mut self.run
            && run.phase == PhaseName::Reviewing
            && run
                .until
                .is_some_and(|until| measuring::pause_elapsed(now, until))
        {
            let old = run.position;
            let count = run.current_count;
            let next = old.map(|p| Self::next(ctx, run, p)).transpose()?.flatten();
            Self::enter(ctx, run, next, now)?;
            if next.is_some_and(|p| old.is_some_and(|old| p.step == old.step)) {
                run.current_count = count;
                run.phase = PhaseName::Ready;
            }
        }
        self.refresh(ctx)
    }
}
