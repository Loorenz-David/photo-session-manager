//! One process-wide measuring run. The adapter supplies readings; this service alone may write them.
use crate::{
    Error, Result,
    domain::{
        attribute::{CoreType, FormField, Provenance},
        dimension_guide::{DimensionGuide, GuideDimension},
        measuring::{
            CloseReason, Closed, EntryView, LastWrite, MeasuringSnapshot, Notice, NoticeCode, Page,
            PhaseName, Position, RunHeader, RunView, StepDrawing, StepKind, StepView, View, Views,
        },
        tape::{REVIEW_PAUSE_MS, TapeReading},
    },
    mechanisms::{
        dimension_guide::effective as effective_guide,
        measuring::{self, Decision, RunState},
    },
    ports::{clock::Clock, store::Store},
    services::{
        attributes::AttributesService, current_shot::template_of,
        dimension_guide::DimensionGuideService, history::History,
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
    chooses_set: bool,
}
impl Step {
    fn key(&self) -> &str {
        &self.dimension.attribute_key
    }
}

/// What the last rebuild of the list read (MC-MT18). Kept only to compare and to show: the set in
/// use is chosen again from the stored values every time.
#[derive(Clone, PartialEq)]
struct Built {
    rule_id: Option<i64>,
    /// The effective guide without its reference drawings (the run shows none).
    guide: DimensionGuide,
    order: Vec<String>,
}

/// Where the current step stands after a rebuild.
enum Place {
    /// Still in the list (or the run has no current step).
    Listed,
    /// It left the list: the next empty is counted from this place; `late_only` when the run had
    /// reached the step as a late one.
    Gone { start: usize, late_only: bool },
}

struct Run {
    id: u64,
    drawings_rev: u64,
    session_id: i64,
    item_id: i64,
    page: Page,
    steps: Vec<Step>,
    built: Built,
    /// What the screens' `drawings_rev` stands for (it rises when `built` differs from it).
    shown: Built,
    /// MC-MT18: the keys that joined the list after the run had passed their place.
    late: BTreeSet<String>,
    phase: PhaseName,
    position: Option<Position>,
    armed_at: Instant,
    ready_since: Instant,
    until: Option<Instant>,
    /// While reviewing: where the run goes next, to see whether a change of the list moves it.
    target: Option<Position>,
    /// MC-MT18: until then a press is answered "The list changed — press again".
    steps_changed_until: Option<Instant>,
    current_count: Option<u32>,
    /// By attribute key: a step's answer outlives its being hidden (MC-MT17).
    answered_counts: BTreeMap<String, u32>,
    mac: bool,
    phones: BTreeSet<i64>,
    phone_sockets: std::collections::BTreeMap<i64, (u32, Option<Instant>)>,
    last_write: Option<LastWrite>,
    notice: Option<Notice>,
}

impl Run {
    fn index_of(&self, key: &str) -> Option<usize> {
        self.steps.iter().position(|s| s.key() == key)
    }
    fn current_key(&self) -> Option<&str> {
        self.position.as_ref().map(|p| p.key.as_str())
    }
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

    /// MC-MT17, MC-MT18: chooses the set again (10G §11's one resolver, from the stored values) and
    /// builds the list. `None`: the session's item is no longer the run's (the run is about to close).
    fn build(ctx: &MeasureCtx<'_>, session: i64, item: i64) -> Result<Option<(Vec<Step>, Built)>> {
        if ctx.store.session(session)?.session.item_id != Some(item) {
            return Ok(None);
        }
        let item_type = ctx.store.item(item)?.item_type;
        let mut rule_id = None;
        let mut rules = Vec::new();
        ctx.store.transaction(&mut |tx| {
            rule_id = template_of(tx, session)?
                .and_then(|t| t.rule)
                .map(|rule| rule.id);
            rules = match tx.template_for_session(session)? {
                Some(template) => tx.template_rules(template.id)?,
                None => Vec::new(),
            };
            Ok(())
        })?;
        let original = DimensionGuideService::new(ctx.store).get(&item_type)?;
        let diffs = rules
            .iter()
            .map(|rule| ctx.store.dimension_guide_set_get(rule.id, &item_type))
            .collect::<Result<Vec<_>>>()?;
        let in_use = diffs.iter().find(|diff| Some(diff.set_id) == rule_id);
        let mut guide = effective_guide(&original, in_use);
        guide.references.clear();
        let condition_keys: Vec<String> = rules
            .iter()
            .flat_map(|rule| rule.conditions.iter().map(|c| c.key.clone()))
            .collect();
        let fields = Self::fields(ctx, item)?;
        let sets: Vec<Vec<GuideDimension>> = diffs.into_iter().map(|d| d.dimensions).collect();
        let measuring = measuring::measuring_fields(&original.dimensions, &sets, &fields);
        let steps: Vec<Step> =
            measuring::ordered_steps(&guide.dimensions, &measuring, &condition_keys)
                .into_iter()
                .map(|dimension| Self::step(&guide, &fields, &condition_keys, dimension))
                .collect();
        let order = steps.iter().map(|s| s.key().to_owned()).collect();
        Ok(Some((
            steps,
            Built {
                rule_id,
                guide,
                order,
            },
        )))
    }

    fn step(
        guide: &DimensionGuide,
        fields: &[FormField],
        condition_keys: &[String],
        dimension: GuideDimension,
    ) -> Step {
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
        // The first line of the field, whichever of its definitions in the guide holds it.
        let same_field: Vec<i64> = guide
            .dimensions
            .iter()
            .filter(|d| d.attribute_key == dimension.attribute_key)
            .map(|d| d.id)
            .collect();
        let drawing = guide
            .views
            .iter()
            .flat_map(|v| {
                guide
                    .lines
                    .iter()
                    .filter(|line| line.view_id == v.id && same_field.contains(&line.dimension_id))
                    .map(move |line| (v, line))
            })
            .min_by_key(|(view, line)| (view.position, line.position))
            .map(|(view, line)| StepDrawing {
                view_id: view.id,
                view_name: view.name.clone(),
                line_id: line.id,
            });
        let chooses_set = condition_keys.contains(&dimension.attribute_key)
            || dimension
                .count_key
                .as_ref()
                .is_some_and(|key| condition_keys.contains(key));
        Step {
            dimension,
            drawing,
            label,
            chooses_set,
        }
    }

    /// MC-MT18: the set chosen again and the list rebuilt, with the marks of the steps that joined
    /// late. Moves nothing: says where the current step stands now.
    fn relist(ctx: &MeasureCtx<'_>, run: &mut Run) -> Result<Place> {
        let Some((mut steps, built)) = Self::build(ctx, run.session_id, run.item_id)? else {
            return Ok(Place::Listed);
        };
        // A field that left the form keeps the name the run knew it by.
        for step in &mut steps {
            if step.label == step.key()
                && let Some(known) = run.steps.iter().find(|s| s.key() == step.key())
            {
                step.label.clone_from(&known.label);
            }
        }
        let old: Vec<String> = run.steps.iter().map(|s| s.key().to_owned()).collect();
        run.steps = steps;
        run.built = built;
        let mut late = std::mem::take(&mut run.late);
        late.retain(|key| run.index_of(key).is_some());
        let mut place = Place::Listed;
        if run.page == Page::Dimensions {
            let was = |key: &str| old.iter().position(|k| k == key);
            let current = run.position.as_ref().map(|p| p.key.clone());
            // The current step's place in the old list, and the index in the new one from which
            // steps are still ahead. At Done, and on a step reached as a late one, the run has
            // passed the whole list.
            let (from, ahead) = match &current {
                None => (None, usize::MAX),
                Some(key) => {
                    let from = was(key);
                    let late_only = late.contains(key);
                    let ahead = match run.index_of(key) {
                        Some(at) => at,
                        None => {
                            // Just after the nearest earlier step still listed (top if none).
                            let start = old[..from.unwrap_or(0)]
                                .iter()
                                .rev()
                                .find_map(|k| run.index_of(k))
                                .map_or(0, |at| at + 1);
                            place = Place::Gone { start, late_only };
                            start
                        }
                    };
                    if late_only {
                        (None, usize::MAX)
                    } else {
                        (from, ahead)
                    }
                }
            };
            for (at, step) in run.steps.iter().enumerate() {
                let key = step.key();
                if at >= ahead || current.as_deref() == Some(key) {
                    continue;
                }
                let joined = match (was(key), from) {
                    (None, _) => true,
                    // It was still ahead of the run and is now above it.
                    (Some(old_at), Some(from)) => old_at > from,
                    (Some(_), None) => false,
                };
                if joined {
                    late.insert(key.to_owned());
                }
            }
        }
        run.late = late;
        Ok(place)
    }

    /// MC-MT18 around [`Self::relist`]: the position follows the list. A current step still listed
    /// stays, unless a review pause's next step is another one now; a step that left the list gives
    /// the next empty one. A press inside 500 ms of such a move is not used: it was meant for the
    /// step that was next before. `at`: the reading's time for its own write, else the clock's.
    fn choose_again(ctx: &MeasureCtx<'_>, run: &mut Run, at: Instant) -> Result<()> {
        let place = Self::relist(ctx, run)?;
        if run.page != Page::Dimensions {
            return Ok(());
        }
        let Some(position) = run.position.clone() else {
            return Ok(());
        };
        let reviewing = run.phase == PhaseName::Reviewing;
        let next = match &place {
            Place::Listed if !reviewing => return Ok(()),
            Place::Listed => Self::next(ctx, run, &position)?,
            Place::Gone { start, late_only } => {
                measuring::next_from(&Self::step_views(ctx, run)?, *start, *late_only)
            }
        };
        let unchanged = reviewing && next == run.target;
        if matches!(place, Place::Listed) && (unchanged || next.is_none()) {
            run.target = next;
            return Ok(());
        }
        Self::go(ctx, run, next, &place, at)?;
        if !unchanged && run.phase == PhaseName::Ready {
            let until = at + Duration::from_millis(REVIEW_PAUSE_MS as u64);
            run.ready_since = until;
            run.steps_changed_until = Some(until);
        }
        Ok(())
    }

    /// Moves to `next` by the next-empty rule: a step entered going forward loses its late mark, one
    /// reached as a late one keeps it (its own next is then another late one).
    fn go(
        ctx: &MeasureCtx<'_>,
        run: &mut Run,
        next: Option<Position>,
        place: &Place,
        at: Instant,
    ) -> Result<()> {
        if let Some(next) = &next {
            if run.current_key() == Some(next.key.as_str()) {
                // The next entry of the same list: it keeps the count this visit read (MC-MT8).
                let count = run.current_count;
                Self::enter(ctx, run, Some(next.clone()), at)?;
                run.current_count = count;
                run.phase = PhaseName::Ready;
                return Ok(());
            }
            let (start, late_only) = match place {
                Place::Gone { start, late_only } => (*start, *late_only),
                Place::Listed => {
                    let key = run.current_key().unwrap_or_default();
                    (run.index_of(key).unwrap_or(0), run.late.contains(key))
                }
            };
            if !late_only && run.index_of(&next.key).is_some_and(|i| i >= start) {
                run.late.remove(&next.key);
            }
        }
        Self::enter(ctx, run, next, at)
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
                let (kind, reason) = measuring::availability(d, field);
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
                let count = if run.current_key() == Some(step.key()) {
                    // While the step asks "How many?" its count is unknown (MC-MT7).
                    run.current_count
                } else {
                    field_count
                        .or_else(|| run.answered_counts.get(step.key()).copied())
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
                    chooses_set: step.chooses_set,
                    late: run.late.contains(step.key()),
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

    fn read_count(ctx: &MeasureCtx<'_>, run: &Run, key: &str) -> Result<Option<u32>> {
        let Some(d) = run.steps.iter().find(|s| s.key() == key) else {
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
                .or_else(|| run.answered_counts.get(key).copied())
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
        run.target = None;
        run.steps_changed_until = None;
        run.ready_since = now;
        run.current_count = match run.current_key() {
            Some(key) => Self::read_count(ctx, run, key)?,
            None => None,
        };
        run.phase = match run.current_key() {
            None => PhaseName::AtDone,
            Some(key)
                if run.current_count.is_none()
                    && Self::step_views(ctx, run)?
                        .iter()
                        .any(|s| s.key == key && s.kind == StepKind::DecimalList) =>
            {
                PhaseName::AskingCount
            }
            Some(_) => PhaseName::Ready,
        };
        Ok(())
    }

    fn next(ctx: &MeasureCtx<'_>, run: &Run, position: &Position) -> Result<Option<Position>> {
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

    /// One handled input: `f`, then the snapshot, built once at its end — also after a refusal,
    /// since a passed pause or a changed list may have moved the run before it.
    fn acted(
        &mut self,
        ctx: &MeasureCtx<'_>,
        f: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<MeasuringSnapshot> {
        let done = f(self);
        let snapshot = self.refresh(ctx);
        done?;
        snapshot
    }

    /// The run `run_id`, when it is the current one.
    fn current(&mut self, run_id: u64) -> Result<&mut Run> {
        self.run
            .as_mut()
            .filter(|r| r.id == run_id)
            .ok_or(Error::RunChanged)
    }

    fn refresh(&mut self, ctx: &MeasureCtx<'_>) -> Result<MeasuringSnapshot> {
        // MC-MT18: another set or list also means other drawings; once per handled input.
        if let Some(run) = &mut self.run
            && run.built != run.shown
        {
            run.shown = run.built.clone();
            run.drawings_rev += 1;
            tracing::info!(
                "measuring.steps_changed run={} rule={} drawings_rev={}",
                run.id,
                run.built
                    .rule_id
                    .map_or_else(|| "none".to_owned(), |id| id.to_string()),
                run.drawings_rev
            );
        }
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
                    .then(|| run.position.clone())
                    .flatten(),
                steps,
                empty_count,
                last_write: run.last_write.clone(),
                notice: run.notice.clone(),
                views: Views {
                    mac: run.mac,
                    phones: run.phones.iter().copied().collect(),
                },
                rule_id: run.built.rule_id,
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
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            if ctx.store.active_session_id()? != Some(session_id) {
                return Err(Error::SessionChanged);
            }
            let session = ctx.store.session(session_id)?.session;
            let item_id = session.item_id.ok_or(Error::NothingToMeasure)?;
            if this
                .run
                .as_ref()
                .is_some_and(|r| r.session_id != session_id || r.item_id != item_id)
            {
                this.close(CloseReason::Rearmed);
                let closed = this.refresh(ctx)?;
                this.intermediate.push(closed);
            }
            if this.run.is_none() {
                let now = ctx.clock.mono();
                let page = if (ctx.needs_properties)(session_id) {
                    Page::Properties
                } else {
                    Page::Dimensions
                };
                let (steps, built) =
                    Self::build(ctx, session_id, item_id)?.ok_or(Error::NothingToMeasure)?;
                let mut run = Run {
                    id: this.next_run,
                    drawings_rev: 0,
                    session_id,
                    item_id,
                    page,
                    steps,
                    shown: built.clone(),
                    built,
                    late: BTreeSet::new(),
                    phase: PhaseName::AtDone,
                    position: None,
                    armed_at: now,
                    ready_since: now,
                    until: None,
                    target: None,
                    steps_changed_until: None,
                    current_count: None,
                    answered_counts: BTreeMap::new(),
                    mac: false,
                    phones: BTreeSet::new(),
                    phone_sockets: Default::default(),
                    last_write: None,
                    notice: None,
                };
                this.next_run += 1;
                this.closed = None;
                if page == Page::Dimensions {
                    let p = measuring::first_empty(&Self::step_views(ctx, &run)?);
                    Self::enter(ctx, &mut run, p, now)?;
                }
                this.run = Some(run);
            }
            if let Some(run) = &mut this.run {
                match view {
                    View::Mac => run.mac = true,
                    View::Phone(id) => {
                        run.phones.insert(id);
                        let count = *this.socket_counts.get(&id).unwrap_or(&0);
                        run.phone_sockets
                            .insert(id, (count, (count == 0).then_some(ctx.clock.mono())));
                    }
                }
            }
            Ok(())
        })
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
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            match view {
                View::Mac => run.mac = false,
                View::Phone(id) => {
                    run.phones.remove(&id);
                    run.phone_sockets.remove(&id);
                }
            }
            if !run.mac && run.phones.is_empty() {
                this.close(CloseReason::ViewsLeft);
            }
            Ok(())
        })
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
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            run.page = Page::Dimensions;
            // From the top again: nothing has been passed.
            run.late.clear();
            let p = measuring::first_empty(&Self::step_views(ctx, run)?);
            Self::enter(ctx, run, p, ctx.clock.mono())
        })
    }

    pub fn back_to_properties(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
    ) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            run.page = Page::Properties;
            run.position = None;
            run.until = None;
            run.target = None;
            run.steps_changed_until = None;
            Ok(())
        })
    }

    /// Stands on the step `key` as an action names it. `by_hand`: the person chose this row, so the
    /// step left and the step chosen lose their late marks (MC-MT18); a typed value on the current
    /// step is a measurement, not a choice.
    fn stand(
        ctx: &MeasureCtx<'_>,
        run: &mut Run,
        key: &str,
        entry: Option<u32>,
        by_hand: bool,
    ) -> Result<()> {
        if run.page != Page::Dimensions {
            return Err(Error::InvalidValue(
                "choose a dimension after Continue".into(),
            ));
        }
        let index = run.index_of(key).ok_or(Error::StepGone)?;
        let target = &Self::step_views(ctx, run)?[index];
        if !target.available {
            return Err(Error::InvalidValue("dimension unavailable".into()));
        }
        let is_list = target.kind == StepKind::DecimalList;
        let entry = entry.filter(|_| is_list).map(|e| e.max(1));
        if by_hand {
            if let Some(left) = run.current_key().map(str::to_owned) {
                run.late.remove(&left);
            }
            run.late.remove(key);
        }
        let key = key.to_owned();
        Self::enter(
            ctx,
            run,
            Some(Position {
                key: key.clone(),
                entry,
            }),
            ctx.clock.mono(),
        )?;
        if is_list && run.phase == PhaseName::Ready {
            let first_missing = Self::step_views(ctx, run)?[index]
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
                key,
                entry: Some(first_missing.map_or(requested, |missing| requested.min(missing))),
            });
        }
        Ok(())
    }

    /// MC-MT17: a step is named by its attribute key; one that is not in the list now is refused
    /// (`step_gone`) and nothing is written.
    pub fn choose(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        key: &str,
        entry: Option<u32>,
    ) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            Self::stand(ctx, this.current(run_id)?, key, entry, true)
        })
    }

    pub fn type_value(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        key: &str,
        entry: Option<u32>,
        text: &str,
    ) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            let value = measuring::typed_number(text).ok_or(Error::InvalidNumber)?;
            let by_hand = run.current_key() != Some(key);
            Self::stand(ctx, run, key, entry, by_hand)?;
            // MC-MT7 typed values: the write goes to the position `stand` settled on (for a list,
            // the first missing entry when the requested one is later or absent; MC-MT8 no gaps).
            let position = run.position.clone().unwrap_or(Position {
                key: key.to_owned(),
                entry,
            });
            this.write(ctx, position, value, "Type", ctx.clock.mono())
        })
    }

    pub fn answer_count(
        &mut self,
        ctx: &MeasureCtx<'_>,
        run_id: u64,
        key: &str,
        count: i64,
    ) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            if !(0..=99).contains(&count) {
                return Err(Error::InvalidNumber);
            }
            if run.page != Page::Dimensions {
                return Err(Error::InvalidValue("no count requested".into()));
            }
            let index = run.index_of(key).ok_or(Error::StepGone)?;
            if run.phase != PhaseName::AskingCount || run.current_key() != Some(key) {
                return Err(Error::InvalidValue("no count requested".into()));
            }
            if let Some(count_key) = run.steps[index].dimension.count_key.clone() {
                Self::write_count(ctx, run, key, &count_key, count)?;
            }
            run.current_count = Some(count as u32);
            run.answered_counts.insert(key.to_owned(), count as u32);
            // The count may choose the set (MC-MT18), which may leave this very step out.
            let place = Self::relist(ctx, run)?;
            let views = Self::step_views(ctx, run)?;
            let next = match &place {
                Place::Gone { start, late_only } => {
                    measuring::next_from(&views, *start, *late_only)
                }
                Place::Listed => {
                    let own = views.iter().find(|s| s.key == key).ok_or(Error::StepGone)?;
                    if count == 0 || measuring::has_value(own) {
                        measuring::next_empty(
                            &views,
                            &Position {
                                key: key.to_owned(),
                                entry: None,
                            },
                        )
                    } else {
                        let missing = own.entries.as_ref().and_then(|entries| {
                            entries.iter().find(|e| e.value.is_none()).map(|e| e.index)
                        });
                        Some(Position {
                            key: key.to_owned(),
                            entry: Some(missing.unwrap_or(1)),
                        })
                    }
                }
            };
            Self::go(ctx, run, next, &place, ctx.clock.mono())
        })
    }

    /// The answer written to the list's count field, within that field's own limits (MC-MT8).
    fn write_count(
        ctx: &MeasureCtx<'_>,
        run: &Run,
        step_key: &str,
        count_key: &str,
        count: i64,
    ) -> Result<()> {
        let fields = Self::fields(ctx, run.item_id)?;
        let field = fields
            .iter()
            .find(|f| f.definition.key == count_key)
            .ok_or_else(|| Error::InvalidValue("count field missing".into()))?;
        // The limits as numbers or numeric strings.
        let limit = |name: &str| {
            let v = field.definition.validations.get(name)?;
            v.as_f64()
                .or_else(|| v.as_str().and_then(|t| t.trim().parse::<f64>().ok()))
        };
        let n = count as f64;
        if limit("min").is_some_and(|min| n < min) || limit("max").is_some_and(|max| n > max) {
            return Err(Error::InvalidNumber);
        }
        let value = AttributesService::new(ctx.store, ctx.clock, ctx.integration)
            .with_history(ctx.history)
            .set_value_as(
                run.item_id,
                count_key,
                json!(count),
                Provenance::Human,
                "Set",
            )?;
        if !value.valid {
            return Err(Error::InvalidNumber);
        }
        (ctx.item_changed)(run.item_id);
        tracing::info!(
            "measuring.write run={} step={} key={} value={} verb=Set",
            run.id,
            step_key,
            count_key,
            count
        );
        Ok(())
    }

    /// MTC2 (book 10I §Corrections 8, MC-MT18): Start over. Clears the value of every dimension
    /// field listed at this moment (a list to no entries) and their kept count answers as one
    /// history step of the session ("Start over"), through the run's write path (provenance kept
    /// human, an edit for the activity signal), then chooses the set again and moves the run to the
    /// first empty step of the new list. A field the set in use leaves out keeps its value;
    /// Properties (a count field is one) are not touched. Refused, with nothing recorded, when no
    /// listed dimension has a value.
    pub fn start_over(&mut self, ctx: &MeasureCtx<'_>, run_id: u64) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            let run = this.current(run_id)?;
            if run.page != Page::Dimensions {
                return Err(Error::InvalidValue("start over from the dimensions".into()));
            }
            // Every listed field the run writes; one without a live value is skipped by the clear
            // (a list with some entries is cleared too, though it does not count as measured).
            let keys: Vec<String> = Self::step_views(ctx, run)?
                .into_iter()
                .filter(|s| s.available)
                .map(|s| s.key)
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
            for step in &run.steps {
                run.answered_counts.remove(step.key());
            }
            run.last_write = None;
            run.notice = None;
            run.position = None;
            Self::relist(ctx, run)?;
            run.late.clear();
            let first = measuring::first_empty(&Self::step_views(ctx, run)?);
            Self::enter(ctx, run, first, ctx.clock.mono())
        })
    }

    pub fn done(&mut self, ctx: &MeasureCtx<'_>, run_id: u64) -> Result<MeasuringSnapshot> {
        self.acted(ctx, |this| {
            this.step_time(ctx, ctx.clock.mono())?;
            this.current(run_id)?;
            this.close(CloseReason::Done);
            Ok(())
        })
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
        self.acted(ctx, |this| this.take_reading(ctx, reading))
    }

    fn take_reading(&mut self, ctx: &MeasureCtx<'_>, reading: TapeReading) -> Result<()> {
        let received = reading.received_at.mono;
        self.step_time(ctx, received)?;
        let Some(run) = self.run.as_mut() else {
            tracing::debug!(
                "tape.no_run uuid={}",
                reading.reading_id.rsplit(':').next().unwrap_or("")
            );
            return Ok(());
        };
        let views = Self::step_views(ctx, run)?;
        let step_of = |key: Option<&str>| views.iter().find(|s| Some(s.key.as_str()) == key);
        let next = match &run.position {
            Some(p) if run.phase == PhaseName::Reviewing => measuring::next_empty(&views, p),
            _ => None,
        };
        let next_count = step_of(next.as_ref().map(|p| p.key.as_str()))
            .is_some_and(|s| s.kind == StepKind::DecimalList && s.count.is_none());
        let count_text = |key: Option<&str>| {
            let label = step_of(key).map(|s| s.label.as_str()).unwrap_or_default();
            format!("How many {label}? Enter the number first")
        };
        let decision = measuring::decide(
            Some(RunState {
                page: run.page,
                phase: run.phase,
                armed: run.armed_at,
                ready_since: run.ready_since,
                steps_changed_until: run.steps_changed_until,
            }),
            reading.origin,
            received,
            next,
            next_count,
        );
        let cm = || measuring::cm_from_um(reading.length_um).to_string();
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
                let text = count_text(run.current_key());
                self.notice(NoticeCode::CountNeeded, text);
            }
            Decision::AtDone => self.notice(
                NoticeCode::AtDone,
                "Choose a dimension to measure it again".into(),
            ),
            Decision::NothingLeft => {
                Self::enter(ctx, run, None, received)?;
                self.notice(NoticeCode::NothingLeft, "Nothing left to measure".into());
            }
            Decision::NextCount(p) => {
                let text = count_text(Some(&p.key));
                Self::go(ctx, run, Some(p), &Place::Listed, ctx.clock.mono())?;
                self.notice(NoticeCode::CountNeeded, text);
            }
            Decision::BeforeReady => {
                tracing::debug!("tape.ignored run={} why=before_ready", run.id)
            }
            Decision::StepsChanged => {
                tracing::debug!("tape.ignored run={} why=steps_changed", run.id);
                self.notice(
                    NoticeCode::StepsChanged,
                    "The list changed — press again".into(),
                );
            }
            Decision::WriteNext(p) => {
                Self::go(ctx, run, Some(p.clone()), &Place::Listed, ctx.clock.mono())?;
                self.write(ctx, p, cm(), "Measure", received)?;
            }
            Decision::WriteCurrent => {
                if let Some(p) = run.position.clone() {
                    self.write(ctx, p, cm(), "Measure", received)?;
                }
            }
        }
        Ok(())
    }

    fn write(
        &mut self,
        ctx: &MeasureCtx<'_>,
        p: Position,
        number: String,
        verb: &str,
        at: Instant,
    ) -> Result<()> {
        let Some(run) = &mut self.run else {
            return Ok(());
        };
        let steps = Self::step_views(ctx, run)?;
        let Some(step) = steps.iter().find(|s| s.key == p.key) else {
            return Ok(());
        };
        // Where the run goes from here; a change of the set below may say otherwise (MC-MT18).
        let next = measuring::next_empty(&steps, &p);
        if !step.available {
            Self::go(ctx, run, next, &Place::Listed, at)?;
            self.notice(
                NoticeCode::WriteFailed,
                format!("{} could not be saved", step.label),
            );
            return Ok(());
        }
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
                    "measuring.write_failed run={} step={} error={}",
                    run.id,
                    step.key,
                    error.code()
                );
                Self::go(ctx, run, next, &Place::Listed, at)?;
                self.notice(
                    NoticeCode::WriteFailed,
                    format!("{label} could not be saved"),
                );
                return Ok(());
            }
        };
        (ctx.item_changed)(run.item_id);
        tracing::info!(
            "measuring.write run={} step={} value={} verb={}",
            run.id,
            step.key,
            number,
            verb
        );
        run.phase = PhaseName::Reviewing;
        run.position = Some(p.clone());
        run.until = Some(at + Duration::from_millis(REVIEW_PAUSE_MS as u64));
        run.target = next;
        run.last_write = Some(LastWrite {
            key: p.key,
            entry: p.entry,
            value: number.clone(),
            rev: 0,
        });
        run.notice = None;
        // MC-MT18: the value may choose another set, before anything goes on from here.
        Self::choose_again(ctx, run, at)?;
        if !saved.valid {
            self.notice(
                NoticeCode::OutOfLimits,
                format!("{label}: {number} is outside the field's limits"),
            );
        }
        Ok(())
    }

    /// MC-MT18: a value of the run's item, or its session, changed outside the run (the product
    /// form, an undo, the research): the set is chosen again.
    pub fn session_changed(
        &mut self,
        ctx: &MeasureCtx<'_>,
        session_id: i64,
    ) -> Result<MeasuringSnapshot> {
        let Some(run) = self.run.as_mut().filter(|r| r.session_id == session_id) else {
            return self.refresh(ctx);
        };
        let current = ctx
            .store
            .session(session_id)
            .ok()
            .and_then(|s| s.session.item_id);
        if current != Some(run.item_id) || ctx.store.item(run.item_id).is_err() {
            self.close(CloseReason::ItemChanged);
        } else {
            Self::choose_again(ctx, run, ctx.clock.mono())?;
        }
        self.refresh(ctx)
    }

    /// [`Self::session_changed`] for a write that names only the item (`ItemValuesChanged`).
    pub fn item_changed(&mut self, ctx: &MeasureCtx<'_>, item_id: i64) -> Result<()> {
        match self.run.as_ref().filter(|r| r.item_id == item_id) {
            Some(run) => {
                let session = run.session_id;
                self.session_changed(ctx, session).map(drop)
            }
            None => Ok(()),
        }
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
        self.acted(ctx, |this| this.step_time(ctx, now))
    }

    /// The start of every action, reading and wake: phones that went away, the set chosen again
    /// (an action can overtake the message about an outside change), then a passed review pause.
    fn step_time(&mut self, ctx: &MeasureCtx<'_>, now: Instant) -> Result<()> {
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
        let Some(run) = &mut self.run else {
            return Ok(());
        };
        Self::choose_again(ctx, run, ctx.clock.mono())?;
        if run.phase == PhaseName::Reviewing
            && run
                .until
                .is_some_and(|until| measuring::pause_elapsed(now, until))
        {
            let next = run.target.clone();
            Self::go(ctx, run, next, &Place::Listed, now)?;
        }
        Ok(())
    }
}
