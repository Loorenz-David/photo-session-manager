//! Validated, whole-guide edits. Each public mutation commits one replacement transaction.
use crate::mechanisms::drawing_size::{FieldValues, suggest_drawn_at};
use crate::{
    Error, Result,
    domain::attribute::CoreType,
    domain::dimension_guide::{
        Confirmed, DimensionGuide, DraftPatch, DraftState, DrawnAt, EligibleDimensionField,
        GuideDimension, GuideEntity, GuideLine, GuideLineSpec, GuideSetChange, GuideSetDiff,
        GuideSetView, GuideShot, GuideShotGroup, GuideView, LineDraft, LineRule, LineSide,
        NewDraft, SetupEnd,
    },
    mechanisms::{
        dimension_guide::{
            effective as effective_guide, is_height, marked, next_free_row, starting_lines,
            suggested_place,
        },
        template::{effective as effective_template, type_key},
    },
    ports::store::Store,
};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize)]
pub struct DrawnAtView {
    pub view_id: i64,
    pub drawn_at: Option<DrawnAt>,
    pub follows_original: bool,
    pub sizable: bool,
    pub reason: Option<String>,
    pub suggestion: DrawnAt,
}

pub struct DimensionGuideService<'a> {
    store: &'a dyn Store,
}

impl<'a> DimensionGuideService<'a> {
    pub fn field_values(&self, item_id: i64, guide: &DimensionGuide) -> Result<FieldValues> {
        let mut out = FieldValues::default();
        self.store.transaction(&mut |tx| {
            let rows = tx.attribute_values(item_id)?;
            let mut definitions = tx.attribute_definitions("shopify")?;
            definitions.extend(tx.attribute_definitions("local")?);
            for d in &guide.dimensions {
                if let Some(def) = definitions.iter().find(|def| def.key == d.attribute_key) {
                    out.unit_lengths_dmm.insert(
                        d.attribute_key.clone(),
                        def.validations["unit_lengths_dmm"].clone(),
                    );
                }
                if let Some(row) = rows.iter().find(|r| {
                    r.key == d.attribute_key
                        && r.valid
                        && r.ai_status != Some(crate::domain::attribute::AiStatus::Cleared)
                }) && let Some(value) = row.json()
                {
                    out.values.insert(d.attribute_key.clone(), value);
                }
                if let Some(count_key) = &d.count_key
                    && let Some(row) = rows.iter().find(|r| {
                        r.key == *count_key
                            && r.valid
                            && r.ai_status != Some(crate::domain::attribute::AiStatus::Cleared)
                    })
                    && let Some(value) = row.json()
                {
                    out.counts.insert(d.attribute_key.clone(), value);
                }
            }
            Ok(())
        })?;
        Ok(out)
    }

    pub fn drawn_at_view(&self, item_type: &str, set_id: Option<i64>) -> Result<Vec<DrawnAtView>> {
        let original = self.get(item_type)?;
        let (guide, diff) = if let Some(set_id) = set_id {
            if self.set_context(set_id)?.0.item_type != item_type {
                return Err(Error::InvalidValue("set is outside this type".into()));
            }
            let diff = self.store.dimension_guide_set_get(set_id, item_type)?;
            (effective_guide(&original, Some(&diff)), Some(diff))
        } else {
            (original.clone(), None)
        };
        let mut values = None;
        self.store.transaction(&mut |tx| {
            if let Some(id) = tx.active_session_id()?
                && let Some(item_id) = tx.session(id)?.item_id
                && tx.item(item_id)?.item_type == item_type
            {
                values = Some(item_id);
            }
            Ok(())
        })?;
        let values = values.map(|id| self.field_values(id, &guide)).transpose()?;
        Ok(guide
            .views
            .iter()
            .map(|view| {
                let sizable = view.drawn_at.as_ref().is_some_and(|d| {
                    d.horizontal
                        .iter()
                        .chain(&d.vertical)
                        .all(|key| guide.dimensions.iter().any(|dim| dim.attribute_key == *key))
                });
                DrawnAtView {
                    view_id: view.id,
                    drawn_at: view.drawn_at.clone(),
                    follows_original: diff.as_ref().is_some_and(|d| {
                        original.views.iter().any(|v| v.id == view.id)
                            && !d.changes.iter().any(|c| {
                                c.entity == GuideEntity::View
                                    && c.target_id == view.id
                                    && c.drawn_at.is_some()
                            })
                    }),
                    sizable,
                    reason: if sizable {
                        None
                    } else if view.drawn_at.is_none() {
                        Some("not_confirmed".into())
                    } else {
                        Some("field_not_in_guide".into())
                    },
                    suggestion: suggest_drawn_at(&guide, view, values.as_ref()),
                }
            })
            .collect())
    }
    pub fn view_guide(&self, view_id: i64, set_id: Option<i64>) -> Result<DimensionGuide> {
        let home = if set_id.is_none() {
            self.store.dimension_guide_set_of_view(view_id)?
        } else {
            None
        };
        let guide = if let Some(set_id) = set_id.or(home) {
            let (template, _) = self.set_context(set_id)?;
            self.set_get(&template.item_type, set_id)?.guide
        } else {
            self.get(&self.owner(GuideEntity::View, view_id)?)?
        };
        if !guide.views.iter().any(|v| v.id == view_id) {
            return Err(Error::NotFound("view".into()));
        }
        Ok(guide)
    }
    fn draft_end(end: &SetupEnd) -> Result<()> {
        if !end.x.is_finite()
            || !end.y.is_finite()
            || !(0.0..=1.0).contains(&end.x)
            || !(0.0..=1.0).contains(&end.y)
        {
            Err(Error::InvalidValue("an end must lie on the drawing".into()))
        } else {
            Ok(())
        }
    }
    pub fn drafts(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<LineDraft>> {
        self.view_guide(view_id, set_id)?;
        self.store.guide_drafts(view_id, set_id)
    }
    pub fn draft_get(&self, id: i64) -> Result<LineDraft> {
        self.store
            .guide_draft_get(id)?
            .ok_or_else(|| Error::NotFound("draft".into()))
    }
    pub fn draft_add(&self, new: NewDraft) -> Result<LineDraft> {
        let guide = self.view_guide(new.view_id, new.set_id)?;
        for id in new
            .dimension_id
            .into_iter()
            .chain(new.sum_of.iter().copied())
        {
            if !guide.dimensions.iter().any(|d| d.id == id) {
                return Err(Error::NotFound("dimension".into()));
            }
        }
        if let Some(id) = new.line_id
            && !guide
                .lines
                .iter()
                .any(|l| l.id == id && l.view_id == new.view_id)
        {
            return Err(Error::NotFound("line".into()));
        }
        Self::draft_end(&new.a)?;
        Self::draft_end(&new.b)?;
        self.store.guide_draft_put(&LineDraft {
            id: 0,
            view_id: new.view_id,
            set_id: new.set_id,
            line_id: new.line_id,
            dimension_id: new.dimension_id,
            sum_of: new.sum_of,
            kind: new.kind,
            placement: new.placement,
            side: new.side,
            beside: new.beside,
            a: new.a,
            b: new.b,
            state: DraftState::Unplaced,
            sentence: None,
            question: None,
            add_field: None,
            part: new.part,
            reason: None,
            history: Vec::new(),
            last_proposal: None,
            created_at: 0,
        })
    }
    pub fn draft_update(&self, id: i64, patch: DraftPatch) -> Result<LineDraft> {
        let mut d = self
            .store
            .guide_draft_get(id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        let guide = self.view_guide(d.view_id, d.set_id)?;
        if let Some(value) = patch.dimension_id {
            d.dimension_id = value;
        }
        if let Some(value) = patch.sum_of {
            d.sum_of = value;
        }
        for id in d.dimension_id.into_iter().chain(d.sum_of.iter().copied()) {
            if !guide.dimensions.iter().any(|dimension| dimension.id == id) {
                return Err(Error::NotFound("dimension".into()));
            }
        }
        if let Some(value) = patch.kind {
            d.kind = value;
        }
        if let Some(value) = patch.placement {
            d.placement = value;
        }
        if let Some(value) = patch.side {
            d.side = value;
        }
        if let Some(value) = patch.beside {
            d.beside = value;
        }
        if let Some(mut value) = patch.a {
            Self::draft_end(&value)?;
            if (value.x, value.y) != (d.a.x, d.a.y) {
                value.words = None;
            }
            d.a = value;
        }
        if let Some(mut value) = patch.b {
            Self::draft_end(&value)?;
            if (value.x, value.y) != (d.b.x, d.b.y) {
                value.words = None;
            }
            d.b = value;
        }
        if let Some(value) = patch.state
            && value == DraftState::Unplaced
        {
            d.state = value;
        }
        if let Some(value) = patch.part {
            d.part = value;
        }
        self.store.guide_draft_put(&d)
    }
    pub fn draft_remove(&self, id: i64) -> Result<()> {
        if self.store.guide_draft_get(id)?.is_none() {
            return Err(Error::NotFound("draft".into()));
        }
        self.store.guide_draft_remove(id)
    }
    pub fn draft_confirm(&self, id: i64, mut spec: GuideLineSpec) -> Result<Confirmed> {
        let draft = self
            .store
            .guide_draft_get(id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        if draft.dimension_id.is_none() && draft.sum_of.is_empty() {
            return Err(Error::InvalidValue("pick a measurement first".into()));
        }
        let guide = self.view_guide(draft.view_id, draft.set_id)?;
        if !draft.sum_of.is_empty() {
            spec.sum_of =
                ordered_sum_members_for_draft(&guide, draft.view_id, &draft.sum_of, draft.line_id)?;
        }
        spec.beside = draft.beside
            && spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
            && spec.direction == crate::domain::dimension_guide::LineDirection::Straight;
        spec.validate().map_err(Error::InvalidValue)?;
        spec = spec.trimmed();
        let target = draft.dimension_id;
        if let Some(dimension_id) = target {
            let dimension = guide
                .dimensions
                .iter()
                .find(|d| d.id == dimension_id)
                .ok_or_else(|| Error::NotFound("dimension".into()))?;
            let existing = guide
                .lines
                .iter()
                .find(|l| l.view_id == draft.view_id && l.dimension_id == dimension_id);
            if existing.is_some_and(|l| Some(l.id) != draft.line_id) {
                return Err(Error::DimensionAlreadyInView);
            }
            rule_allowed(
                &self.fields()?,
                &dimension.attribute_key,
                &spec,
                existing.map(|l| &l.spec),
            )?;
        }
        if let Some(line_id) = draft.line_id
            && !guide
                .lines
                .iter()
                .any(|l| l.id == line_id && l.view_id == draft.view_id)
        {
            return Err(Error::NotFound("line".into()));
        }
        // DR.4 (review r1 F1): the drawn line has a side, never a row. A new Outside line takes
        // the next free row of its side among the view's effective lines; a revision keeps its
        // line's row unless its side or placement changed (then the next free row, as `line_set`).
        if spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside {
            let revised = draft.line_id.and_then(|line_id| {
                guide
                    .lines
                    .iter()
                    .find(|l| l.id == line_id && l.view_id == draft.view_id)
            });
            spec.row = match revised {
                Some(line)
                    if line.spec.placement()
                        == crate::domain::dimension_guide::LinePlacement::Outside
                        && line.spec.side == spec.side =>
                {
                    line.spec.row
                }
                _ => next_free_row(
                    &guide
                        .lines
                        .iter()
                        .filter(|l| l.view_id == draft.view_id && Some(l.id) != draft.line_id)
                        .map(|l| l.spec.clone())
                        .collect::<Vec<_>>(),
                    spec.side,
                ),
            };
        }
        if spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
            && let Some(taken) = guide.lines.iter().find(|l| {
                l.view_id == draft.view_id
                    && Some(l.id) != draft.line_id
                    && l.spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
                    && l.spec.side == spec.side
                    && l.spec.row == spec.row
            })
        {
            return Err(Error::LinePlaceTaken {
                side: format!("{:?}", spec.side).to_lowercase(),
                row: spec.row,
                line_id: taken.id,
            });
        }
        let line_id = self.store.guide_draft_commit(&draft, &spec)?;
        let (guide, set_view) = if let Some(set_id) = draft.set_id {
            let set = self.set_get(&guide.item_type, set_id)?;
            (set.guide.clone(), Some(set))
        } else {
            (self.get(&guide.item_type)?, None)
        };
        Ok(Confirmed {
            guide,
            set_view,
            line_id,
        })
    }
    pub fn line_move(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        spec: GuideLineSpec,
    ) -> Result<Confirmed> {
        let guide = self.view_guide(view_id, set_id)?;
        let line = guide
            .lines
            .iter()
            .find(|l| l.view_id == view_id && l.dimension_id == dimension_id)
            .ok_or_else(|| Error::NotFound("line".into()))?;
        let line_id = line.id;
        if let Some(set_id) = set_id {
            let set = self.set_line_set(set_id, view_id, dimension_id, spec)?;
            Ok(Confirmed {
                guide: set.guide.clone(),
                set_view: Some(set),
                line_id,
            })
        } else {
            Ok(Confirmed {
                guide: self.line_set(view_id, dimension_id, spec)?,
                set_view: None,
                line_id,
            })
        }
    }
    pub fn new(store: &'a dyn Store) -> Self {
        Self { store }
    }

    pub fn fields(&self) -> Result<Vec<EligibleDimensionField>> {
        self.store.eligible_dimension_fields()
    }

    fn next_sum_slot(&self, item_type: &str, view_id: i64) -> Result<i64> {
        use crate::mechanisms::dimension_guide::SUM_SLOT_BASE;
        let mut largest = self
            .get(item_type)?
            .lines
            .iter()
            .filter(|l| l.view_id == view_id && l.dimension_id >= SUM_SLOT_BASE)
            .map(|l| l.dimension_id)
            .max()
            .unwrap_or(SUM_SLOT_BASE - 1);
        if let Some(template) = self.store.template_get(&type_key(item_type))? {
            let mut ids = Vec::new();
            self.store.transaction(&mut |tx| {
                ids = tx
                    .template_rules(template.id)?
                    .into_iter()
                    .map(|r| r.id)
                    .collect();
                Ok(())
            })?;
            for set_id in ids {
                let diff = self.store.dimension_guide_set_get(set_id, item_type)?;
                for line in diff
                    .lines
                    .iter()
                    .filter(|l| l.view_id == view_id && l.dimension_id >= SUM_SLOT_BASE)
                {
                    largest = largest.max(line.dimension_id);
                }
            }
        }
        Ok(largest + 1)
    }

    pub fn line_sum_add(&self, view_id: i64, dimension_ids: &[i64]) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, view_id)?;
        let slot = self.next_sum_slot(&item_type, view_id)?;
        self.mutate(&item_type, |guide| {
            let members = ordered_sum_members(guide, view_id, dimension_ids)?;
            let mut spec = GuideLineSpec::extent(LineSide::Bottom);
            spec.sum_of = members;
            spec.row = next_free_row(
                &guide
                    .lines
                    .iter()
                    .filter(|l| l.view_id == view_id)
                    .map(|l| l.spec.clone())
                    .collect::<Vec<_>>(),
                LineSide::Bottom,
            );
            let position = guide
                .lines
                .iter()
                .filter(|l| l.view_id == view_id)
                .map(|l| l.position)
                .max()
                .map_or(0, |p| p + 1);
            guide.lines.push(GuideLine {
                id: -1,
                view_id,
                dimension_id: slot,
                position,
                spec,
            });
            Ok(())
        })
    }

    pub fn set_line_sum_add(
        &self,
        set_id: i64,
        view_id: i64,
        dimension_ids: &[i64],
    ) -> Result<GuideSetView> {
        let (template, _) = self.set_context(set_id)?;
        let slot = self.next_sum_slot(&template.item_type, view_id)?;
        self.mutate_set(set_id, |original, diff, _, _| {
            let guide = effective_guide(original, Some(diff));
            let members = ordered_sum_members(&guide, view_id, dimension_ids)?;
            let mut spec = GuideLineSpec::extent(LineSide::Bottom);
            spec.sum_of = members;
            spec.row = next_free_row(
                &guide
                    .lines
                    .iter()
                    .filter(|l| l.view_id == view_id)
                    .map(|l| l.spec.clone())
                    .collect::<Vec<_>>(),
                LineSide::Bottom,
            );
            let position = guide
                .lines
                .iter()
                .filter(|l| l.view_id == view_id)
                .map(|l| l.position)
                .max()
                .map_or(0, |p| p + 1);
            diff.lines.push(GuideLine {
                id: -1,
                view_id,
                dimension_id: slot,
                position,
                spec,
            });
            Ok(())
        })
    }

    pub fn get(&self, item_type: &str) -> Result<DimensionGuide> {
        let mut guide = self.store.dimension_guide_get(item_type)?;
        let keys: HashSet<_> = self.fields()?.into_iter().map(|field| field.key).collect();
        for dimension in &mut guide.dimensions {
            dimension.field_missing = !keys.contains(&dimension.attribute_key);
        }
        Ok(guide)
    }

    fn mutate(
        &self,
        item_type: &str,
        change: impl FnOnce(&mut DimensionGuide) -> Result<()>,
    ) -> Result<DimensionGuide> {
        let mut guide = self.get(item_type)?;
        change(&mut guide)?;
        self.store.dimension_guide_replace(&guide)?;
        self.get(item_type)
    }

    fn owner(&self, entity: GuideEntity, id: i64) -> Result<String> {
        self.store
            .dimension_guide_owner(entity, id)?
            .ok_or_else(|| Error::NotFound(format!("guide {entity:?} {id}")))
    }

    fn valid_source(&self, item_type: &str, container_id: Option<i64>) -> Result<()> {
        let Some(container_id) = container_id else {
            return Ok(());
        };
        let template = self.store.template_get(&type_key(item_type))?;
        let valid = template
            .as_ref()
            .is_some_and(|template| template.containers.iter().any(|c| c.id == container_id));
        let mut added = false;
        if let Some(template) = template {
            self.store.transaction(&mut |tx| {
                added = tx
                    .template_rules(template.id)?
                    .iter()
                    .any(|r| r.added.iter().any(|s| s.id == container_id));
                Ok(())
            })?;
        }
        if valid || added {
            Ok(())
        } else {
            Err(Error::ViewSourceInvalid(container_id.to_string()))
        }
    }

    fn set_context(
        &self,
        set_id: i64,
    ) -> Result<(
        crate::domain::template::Template,
        crate::domain::template::Rule,
    )> {
        let mut context = None;
        self.store.transaction(&mut |tx| {
            let template_id = tx
                .template_rule_owner(set_id)?
                .ok_or_else(|| Error::InvalidValue("unknown set".into()))?;
            let template = tx.template_by_id(template_id)?;
            let rule = tx
                .template_rules(template_id)?
                .into_iter()
                .find(|r| r.id == set_id)
                .ok_or_else(|| Error::InvalidValue("unknown set".into()))?;
            context = Some((template, rule));
            Ok(())
        })?;
        Ok(context.expect("set context"))
    }

    fn set_view_of(
        &self,
        item_type: &str,
        name: &str,
        diff: &GuideSetDiff,
    ) -> Result<GuideSetView> {
        let original = self.get(item_type)?;
        let mut view = marked(&original, diff);
        view.set_name = name.into();
        Ok(view)
    }

    pub fn set_get(&self, item_type: &str, set_id: i64) -> Result<GuideSetView> {
        let (template, rule) = self.set_context(set_id)?;
        if type_key(&template.item_type) != type_key(item_type) {
            return Err(Error::InvalidValue("set is outside this item type".into()));
        }
        let diff = self.store.dimension_guide_set_get(set_id, item_type)?;
        self.set_view_of(
            item_type,
            rule.name.as_deref().unwrap_or(&rule.auto_name),
            &diff,
        )
    }

    fn mutate_set(
        &self,
        set_id: i64,
        change: impl FnOnce(
            &DimensionGuide,
            &mut GuideSetDiff,
            &crate::domain::template::Template,
            &crate::domain::template::Rule,
        ) -> Result<()>,
    ) -> Result<GuideSetView> {
        let (template, rule) = self.set_context(set_id)?;
        let original = self.get(&template.item_type)?;
        let mut diff = self
            .store
            .dimension_guide_set_get(set_id, &template.item_type)?;
        change(&original, &mut diff, &template, &rule)?;
        let diff = self
            .store
            .dimension_guide_set_replace(&diff, &template.item_type)?;
        self.set_view_of(
            &template.item_type,
            rule.name.as_deref().unwrap_or(&rule.auto_name),
            &diff,
        )
    }

    fn set_valid_source(
        template: &crate::domain::template::Template,
        rule: &crate::domain::template::Rule,
        container_id: Option<i64>,
    ) -> Result<()> {
        if let Some(id) = container_id
            && !effective_template(template, Some(rule))
                .containers
                .iter()
                .any(|c| c.id == id)
        {
            return Err(Error::ViewSourceInvalid(id.to_string()));
        }
        Ok(())
    }

    pub fn set_leave_out(&self, set_id: i64, entity: GuideEntity, id: i64) -> Result<GuideSetView> {
        self.mutate_set(set_id, |original, diff, _, _| {
            let added = match entity {
                GuideEntity::Dimension => diff.dimensions.iter().any(|d| d.id == id),
                GuideEntity::View => diff.views.iter().any(|v| v.id == id),
                GuideEntity::Line => diff.lines.iter().any(|l| l.id == id),
            };
            if added {
                match entity {
                    GuideEntity::Dimension => {
                        diff.dimensions.retain(|d| d.id != id);
                        diff.lines
                            .retain(|l| l.dimension_id != id && !l.spec.sum_of.contains(&id));
                    }
                    GuideEntity::View => {
                        diff.views.retain(|v| v.id != id);
                        diff.lines.retain(|l| l.view_id != id);
                    }
                    GuideEntity::Line => diff.lines.retain(|l| l.id != id),
                }
                return Ok(());
            }
            let exists = match entity {
                GuideEntity::Dimension => original.dimensions.iter().any(|d| d.id == id),
                GuideEntity::View => original.views.iter().any(|v| v.id == id),
                GuideEntity::Line => original.lines.iter().any(|l| l.id == id),
            };
            if !exists {
                return Err(Error::NotFound(format!("guide {entity:?} {id}")));
            }
            let change = diff
                .changes
                .iter_mut()
                .find(|c| c.entity == entity && c.target_id == id);
            if let Some(change) = change {
                change.left_out = true;
            } else {
                diff.changes.push(GuideSetChange {
                    set_id,
                    entity,
                    target_id: id,
                    left_out: true,
                    container_id: None,
                    spec: None,
                    count_key: None,
                    count_changed: false,
                    drawn_at: None,
                });
            }
            Ok(())
        })
    }

    pub fn set_restore(&self, set_id: i64, entity: GuideEntity, id: i64) -> Result<GuideSetView> {
        self.mutate_set(set_id, |_, diff, _, _| {
            diff.changes
                .retain(|c| !(c.entity == entity && c.target_id == id));
            Ok(())
        })
    }

    pub fn set_dimension_add(&self, set_id: i64, attribute_key: &str) -> Result<GuideSetView> {
        if !self.fields()?.iter().any(|f| f.key == attribute_key) {
            return Err(Error::NotADimensionField(attribute_key.into()));
        }
        self.mutate_set(set_id, |original, diff, _, _| {
            if let Some(d) = original
                .dimensions
                .iter()
                .find(|d| d.attribute_key == attribute_key)
            {
                if diff.changes.iter().any(|c| {
                    c.entity == GuideEntity::Dimension && c.target_id == d.id && c.left_out
                }) {
                    diff.changes
                        .retain(|c| !(c.entity == GuideEntity::Dimension && c.target_id == d.id));
                    return Ok(());
                }
                return Err(Error::InvalidValue("dimension already in set".into()));
            }
            if diff
                .dimensions
                .iter()
                .any(|d| d.attribute_key == attribute_key)
            {
                return Err(Error::InvalidValue("dimension already in set".into()));
            }
            diff.dimensions.push(GuideDimension {
                id: -1,
                item_type: original.item_type.clone(),
                position: original.dimensions.len() as i64 + diff.dimensions.len() as i64,
                attribute_key: attribute_key.into(),
                label: None,
                hint: None,
                required: true,
                field_missing: false,
                count_key: None,
            });
            Ok(())
        })
    }

    pub fn set_view_add(
        &self,
        set_id: i64,
        name: &str,
        container_id: Option<i64>,
        detail_of: Option<i64>,
    ) -> Result<GuideSetView> {
        if name.trim().is_empty() {
            return Err(Error::InvalidValue("view name is empty".into()));
        }
        let fields = self.fields()?;
        self.mutate_set(set_id, |original, diff, template, rule| {
            Self::set_valid_source(template, rule, container_id)?;
            let guide = effective_guide(original, Some(diff));
            if detail_of.is_some_and(|id| !guide.views.iter().any(|v| v.id == id)) {
                return Err(Error::ViewSourceInvalid(
                    "detail view is outside this guide".into(),
                ));
            }
            let view_id = -1;
            diff.views.push(GuideView {
                id: view_id,
                item_type: original.item_type.clone(),
                position: original.views.len() as i64 + diff.views.len() as i64,
                name: name.into(),
                container_id,
                detail_of,
                drawn_at: None,
            });
            let starts = starting_lines(
                &guide
                    .dimensions
                    .iter()
                    .filter(|d| !is_list(&fields, &d.attribute_key))
                    .map(|d| {
                        let label = d.label.as_deref().or_else(|| {
                            fields
                                .iter()
                                .find(|f| f.key == d.attribute_key)
                                .map(|f| f.label.as_str())
                        });
                        (d.id, is_height(&d.attribute_key, label))
                    })
                    .collect::<Vec<_>>(),
            );
            for (index, (dimension_id, side)) in starts.into_iter().enumerate() {
                diff.lines.push(GuideLine {
                    id: -(index as i64 + 1),
                    view_id,
                    dimension_id,
                    position: index as i64,
                    spec: GuideLineSpec::extent(side),
                });
            }
            Ok(())
        })
    }

    pub fn set_view_update(
        &self,
        set_id: i64,
        view_id: i64,
        name: &str,
        container_id: Option<i64>,
    ) -> Result<GuideSetView> {
        self.mutate_set(set_id, |original, diff, template, rule| {
            Self::set_valid_source(template, rule, container_id)?;
            if let Some(view) = diff.views.iter_mut().find(|v| v.id == view_id) {
                if name.trim().is_empty() {
                    return Err(Error::InvalidValue("view name is empty".into()));
                }
                view.name = name.into();
                view.container_id = container_id;
                return Ok(());
            }
            let view = original
                .views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or_else(|| Error::NotFound("view".into()))?;
            if name != view.name {
                return Err(Error::InvalidValue(
                    "Original view name changes in Original only".into(),
                ));
            }
            let drawn_at = diff
                .changes
                .iter()
                .find(|c| c.entity == GuideEntity::View && c.target_id == view_id)
                .and_then(|c| c.drawn_at.clone());
            diff.changes
                .retain(|c| !(c.entity == GuideEntity::View && c.target_id == view_id));
            if container_id != view.container_id || drawn_at.is_some() {
                diff.changes.push(GuideSetChange {
                    set_id,
                    entity: GuideEntity::View,
                    target_id: view_id,
                    left_out: false,
                    container_id,
                    spec: None,
                    count_key: None,
                    count_changed: false,
                    drawn_at,
                });
            }
            Ok(())
        })
    }

    pub fn set_line_set(
        &self,
        set_id: i64,
        view_id: i64,
        dimension_id: i64,
        spec: GuideLineSpec,
    ) -> Result<GuideSetView> {
        spec.validate().map_err(Error::InvalidValue)?;
        let spec = spec.trimmed();
        let fields = self.fields()?;
        self.mutate_set(set_id, |original, diff, _, _| {
            let guide = effective_guide(original, Some(diff));
            if !guide.views.iter().any(|v| v.id == view_id) {
                return Err(Error::NotFound("view".into()));
            }
            let dimension = guide.dimensions.iter().find(|d| d.id == dimension_id);
            if dimension_id < crate::mechanisms::dimension_guide::SUM_SLOT_BASE
                && dimension.is_none()
            {
                return Err(Error::NotFound("dimension".into()));
            }
            validate_sum(&guide, dimension_id, &spec)?;
            let existing = guide
                .lines
                .iter()
                .find(|l| l.view_id == view_id && l.dimension_id == dimension_id);
            if let Some(dimension) = dimension {
                rule_allowed(
                    &fields,
                    &dimension.attribute_key,
                    &spec,
                    existing.map(|l| &l.spec),
                )?;
            }
            let mut spec = spec.clone();
            let changed_place = existing.is_none_or(|l| {
                l.spec.side != spec.side
                    || l.spec.row != spec.row
                    || l.spec.placement() != spec.placement()
            });
            if changed_place
                && spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
                && let Some(taken) = guide.lines.iter().find(|l| {
                    l.view_id == view_id
                        && l.dimension_id != dimension_id
                        && l.spec.placement()
                            == crate::domain::dimension_guide::LinePlacement::Outside
                        && l.spec.side == spec.side
                        && l.spec.row == spec.row
                })
            {
                if existing.is_some_and(|l| {
                    l.spec.placement() == crate::domain::dimension_guide::LinePlacement::Across
                }) {
                    while guide.lines.iter().any(|l| {
                        l.view_id == view_id
                            && l.dimension_id != dimension_id
                            && l.spec.placement()
                                == crate::domain::dimension_guide::LinePlacement::Outside
                            && l.spec.side == spec.side
                            && l.spec.row == spec.row
                    }) {
                        spec.row += 1;
                    }
                } else {
                    return Err(Error::LinePlaceTaken {
                        side: format!("{:?}", spec.side).to_lowercase(),
                        row: spec.row,
                        line_id: taken.id,
                    });
                }
            }
            if let Some(line) = diff
                .lines
                .iter_mut()
                .find(|l| l.view_id == view_id && l.dimension_id == dimension_id)
            {
                line.spec = spec;
                return Ok(());
            }
            if let Some(line) = original
                .lines
                .iter()
                .find(|l| l.view_id == view_id && l.dimension_id == dimension_id)
            {
                diff.changes
                    .retain(|c| !(c.entity == GuideEntity::Line && c.target_id == line.id));
                if spec != line.spec {
                    diff.changes.push(GuideSetChange {
                        set_id,
                        entity: GuideEntity::Line,
                        target_id: line.id,
                        left_out: false,
                        container_id: None,
                        spec: Some(spec),
                        count_key: None,
                        count_changed: false,
                        drawn_at: None,
                    });
                }
                return Ok(());
            }
            diff.lines.push(GuideLine {
                id: -1,
                view_id,
                dimension_id,
                position: guide.lines.iter().filter(|l| l.view_id == view_id).count() as i64,
                spec,
            });
            Ok(())
        })
    }

    pub fn set_line_add(
        &self,
        set_id: i64,
        view_id: i64,
        dimension_id: i64,
    ) -> Result<GuideSetView> {
        let fields = self.fields()?;
        let (template, _) = self.set_context(set_id)?;
        let original = self.get(&template.item_type)?;
        let diff = self
            .store
            .dimension_guide_set_get(set_id, &template.item_type)?;
        let guide = effective_guide(&original, Some(&diff));
        let dimension = guide
            .dimensions
            .iter()
            .find(|d| d.id == dimension_id)
            .ok_or_else(|| Error::NotFound("dimension".into()))?;
        if guide
            .lines
            .iter()
            .any(|l| l.view_id == view_id && l.dimension_id == dimension_id)
        {
            return Err(Error::DimensionAlreadyInView);
        }
        let label = dimension.label.as_deref().or_else(|| {
            fields
                .iter()
                .find(|f| f.key == dimension.attribute_key)
                .map(|f| f.label.as_str())
        });
        let mut spec = new_line_spec(&fields, &dimension.attribute_key, label);
        (spec.side, spec.row) = suggested_place(
            &guide
                .lines
                .iter()
                .filter(|l| l.view_id == view_id)
                .map(|l| l.spec.clone())
                .collect::<Vec<_>>(),
            spec.side,
        );
        self.set_line_set(set_id, view_id, dimension_id, spec)
    }

    pub fn for_session(&self, session_id: i64) -> Result<DimensionGuide> {
        let session = self.store.session(session_id)?.session;
        let Some(item_id) = session.item_id else {
            return Ok(DimensionGuide::empty(""));
        };
        let item = self.store.item(item_id)?;
        let original = self.get(&item.item_type)?;
        let view = crate::services::template_placement::session_view(self.store, session_id)?;
        let Some(set_id) = view.rule_id else {
            return Ok(original);
        };
        let diff = self
            .store
            .dimension_guide_set_get(set_id, &item.item_type)?;
        Ok(effective_guide(&original, Some(&diff)))
    }

    pub fn dimension_add(&self, item_type: &str, attribute_key: &str) -> Result<DimensionGuide> {
        if !self
            .fields()?
            .iter()
            .any(|field| field.key == attribute_key)
        {
            return Err(Error::NotADimensionField(attribute_key.into()));
        }
        self.mutate(item_type, |guide| {
            if guide
                .dimensions
                .iter()
                .any(|d| d.attribute_key == attribute_key)
            {
                return Err(Error::InvalidValue(format!(
                    "duplicate dimension {attribute_key}"
                )));
            }
            guide.dimensions.push(GuideDimension {
                id: -1,
                item_type: item_type.into(),
                position: guide.dimensions.len() as i64,
                attribute_key: attribute_key.into(),
                label: None,
                hint: None,
                required: true,
                field_missing: false,
                count_key: None,
            });
            Ok(())
        })
    }

    pub fn dimension_update(
        &self,
        id: i64,
        label: Option<String>,
        hint: Option<String>,
        required: bool,
    ) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        self.mutate(&item_type, |guide| {
            let dimension = guide
                .dimensions
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| Error::NotFound("dimension".into()))?;
            dimension.label = label;
            dimension.hint = hint;
            dimension.required = required;
            Ok(())
        })
    }

    fn count_field_allowed(
        &self,
        item_type: &str,
        dimension: &GuideDimension,
        count_key: Option<&str>,
        integration: Option<&str>,
    ) -> Result<()> {
        let length = self
            .fields()?
            .into_iter()
            .find(|f| f.key == dimension.attribute_key);
        if length
            .as_ref()
            .is_none_or(|f| f.core_type != CoreType::DecimalList)
        {
            return Err(Error::InvalidValue(
                "a count field needs a list measurement".into(),
            ));
        }
        let Some(key) = count_key else {
            return Ok(());
        };
        let mut allowed = false;
        self.store.transaction(&mut |tx| {
            let definition = integration
                .and_then(|name| tx.attribute_definitions(name).ok())
                .unwrap_or_default()
                .into_iter()
                .find(|d| d.key == key);
            if let Some(definition) = definition
                && definition.core_type == CoreType::Integer
            {
                allowed = tx
                    .attribute_preset(item_type, definition.group)?
                    .is_none_or(|preset| preset.layout.iter().any(|f| f.key == key));
            }
            Ok(())
        })?;
        if allowed {
            Ok(())
        } else {
            Err(Error::InvalidValue(
                "the count field must be a whole-number field of this item type".into(),
            ))
        }
    }

    pub fn dimension_count_field(
        &self,
        id: i64,
        count_key: Option<&str>,
        integration: Option<&str>,
    ) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        let guide = self.get(&item_type)?;
        let dimension = guide
            .dimensions
            .iter()
            .find(|d| d.id == id)
            .ok_or_else(|| Error::NotFound("dimension".into()))?;
        self.count_field_allowed(&item_type, dimension, count_key, integration)?;
        self.mutate(&item_type, |guide| {
            guide
                .dimensions
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| Error::NotFound("dimension".into()))?
                .count_key = count_key.map(str::to_owned);
            Ok(())
        })
    }

    pub fn set_dimension_count_field(
        &self,
        set_id: i64,
        id: i64,
        count_key: Option<&str>,
        integration: Option<&str>,
    ) -> Result<GuideSetView> {
        let (template, _) = self.set_context(set_id)?;
        let original = self.get(&template.item_type)?;
        let diff = self
            .store
            .dimension_guide_set_get(set_id, &template.item_type)?;
        let effective = effective_guide(&original, Some(&diff));
        let dimension = effective
            .dimensions
            .iter()
            .find(|d| d.id == id)
            .ok_or_else(|| Error::NotFound("dimension".into()))?;
        self.count_field_allowed(&template.item_type, dimension, count_key, integration)?;
        self.mutate_set(set_id, |original, diff, _, _| {
            if let Some(added) = diff.dimensions.iter_mut().find(|d| d.id == id) {
                added.count_key = count_key.map(str::to_owned);
            } else {
                let base = original
                    .dimensions
                    .iter()
                    .find(|d| d.id == id)
                    .ok_or_else(|| Error::NotFound("dimension".into()))?;
                let index = diff
                    .changes
                    .iter()
                    .position(|c| c.entity == GuideEntity::Dimension && c.target_id == id);
                if count_key == base.count_key.as_deref() {
                    if let Some(index) = index {
                        diff.changes[index].count_changed = false;
                        diff.changes[index].count_key = None;
                        if !diff.changes[index].left_out {
                            diff.changes.remove(index);
                        }
                    }
                } else if let Some(index) = index {
                    diff.changes[index].count_changed = true;
                    diff.changes[index].count_key = count_key.map(str::to_owned);
                } else {
                    diff.changes.push(GuideSetChange {
                        set_id,
                        entity: GuideEntity::Dimension,
                        target_id: id,
                        left_out: false,
                        container_id: None,
                        spec: None,
                        count_key: count_key.map(str::to_owned),
                        count_changed: true,
                        drawn_at: None,
                    });
                }
            }
            Ok(())
        })
    }

    /// LC4 (CR34; book `08D` §19 rule 2): the Original dimension `id` shows `attribute_key` from now
    /// on; its id, position, hint, required flag and every line keyed by it stay, its label
    /// follows the new field only when it was the old field's own name, and no delivered drawing
    /// is redrawn by the change itself (the store re-keys their snapshots). Refused, nothing
    /// changed: a key not eligible (`NotADimensionField`), a key another dimension of the guide
    /// shows (`duplicate dimension <key>`). The same key: no change.
    pub fn dimension_field(&self, id: i64, attribute_key: &str) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        let guide = self.get(&item_type)?;
        let dimension = guide
            .dimensions
            .iter()
            .find(|d| d.id == id)
            .ok_or_else(|| Error::NotFound("dimension".into()))?;
        if dimension.attribute_key == attribute_key {
            return Ok(guide);
        }
        self.field_change_allowed(&guide, id, attribute_key)?;
        self.store.guide_dimension_field(id, attribute_key)?;
        self.get(&item_type)
    }

    /// LC4: the same for a set's own dimension `id` (one the set added); the duplicate check reads
    /// the set's effective guide.
    pub fn set_dimension_field(
        &self,
        set_id: i64,
        id: i64,
        attribute_key: &str,
    ) -> Result<GuideSetView> {
        let (template, rule) = self.set_context(set_id)?;
        let original = self.get(&template.item_type)?;
        let diff = self
            .store
            .dimension_guide_set_get(set_id, &template.item_type)?;
        let dimension = diff
            .dimensions
            .iter()
            .find(|d| d.id == id)
            .ok_or_else(|| Error::NotFound("dimension".into()))?;
        if dimension.attribute_key != attribute_key {
            let guide = effective_guide(&original, Some(&diff));
            self.field_change_allowed(&guide, id, attribute_key)?;
            self.store
                .guide_set_dimension_field(set_id, id, attribute_key)?;
        }
        let diff = self
            .store
            .dimension_guide_set_get(set_id, &template.item_type)?;
        self.set_view_of(
            &template.item_type,
            rule.name.as_deref().unwrap_or(&rule.auto_name),
            &diff,
        )
    }

    /// LC4 (d): the new key is eligible (LC3 (a)) and no other dimension of `guide` shows it.
    fn field_change_allowed(
        &self,
        guide: &DimensionGuide,
        id: i64,
        attribute_key: &str,
    ) -> Result<()> {
        if !self.fields()?.iter().any(|f| f.key == attribute_key) {
            return Err(Error::NotADimensionField(attribute_key.into()));
        }
        if guide
            .dimensions
            .iter()
            .any(|d| d.id != id && d.attribute_key == attribute_key)
        {
            return Err(Error::InvalidValue(format!(
                "duplicate dimension {attribute_key}"
            )));
        }
        Ok(())
    }

    pub fn dimension_usage(&self, id: i64) -> Result<Vec<String>> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        let guide = self.get(&item_type)?;
        Ok(guide
            .views
            .iter()
            .filter(|view| {
                guide.lines.iter().any(|line| {
                    line.view_id == view.id
                        && (line.dimension_id == id || line.spec.sum_of.contains(&id))
                })
            })
            .map(|view| view.name.clone())
            .collect())
    }

    pub fn dimension_remove(&self, id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        self.mutate(&item_type, |guide| {
            guide.dimensions.retain(|d| d.id != id);
            guide
                .lines
                .retain(|line| line.dimension_id != id && !line.spec.sum_of.contains(&id));
            for (position, dimension) in guide.dimensions.iter_mut().enumerate() {
                dimension.position = position as i64;
            }
            Ok(())
        })
    }

    pub fn dimensions_reorder(&self, item_type: &str, ids: &[i64]) -> Result<DimensionGuide> {
        self.mutate(item_type, |guide| {
            check_order(ids, guide.dimensions.iter().map(|d| d.id))?;
            for dimension in &mut guide.dimensions {
                dimension.position = ids
                    .iter()
                    .position(|id| *id == dimension.id)
                    .expect("checked") as i64;
            }
            guide.dimensions.sort_by_key(|d| d.position);
            Ok(())
        })
    }

    pub fn view_add(
        &self,
        item_type: &str,
        name: &str,
        container_id: Option<i64>,
        detail_of: Option<i64>,
    ) -> Result<DimensionGuide> {
        self.valid_source(item_type, container_id)?;
        if name.trim().is_empty() {
            return Err(Error::InvalidValue("view name is empty".into()));
        }
        let fields = self.fields()?;
        self.mutate(item_type, |guide| {
            if detail_of.is_some_and(|id| !guide.views.iter().any(|view| view.id == id)) {
                return Err(Error::ViewSourceInvalid(
                    "detail view is outside this guide".into(),
                ));
            }
            let view_id = -1;
            guide.views.push(GuideView {
                id: view_id,
                item_type: item_type.into(),
                position: guide.views.len() as i64,
                name: name.into(),
                container_id,
                detail_of,
                drawn_at: None,
            });
            let starts = starting_lines(
                &guide
                    .dimensions
                    .iter()
                    .filter(|d| !is_list(&fields, &d.attribute_key))
                    .map(|d| {
                        let label = d.label.as_deref().or_else(|| {
                            fields
                                .iter()
                                .find(|f| f.key == d.attribute_key)
                                .map(|f| f.label.as_str())
                        });
                        (d.id, is_height(&d.attribute_key, label))
                    })
                    .collect::<Vec<_>>(),
            );
            for (index, (dimension_id, side)) in starts.into_iter().enumerate() {
                guide.lines.push(GuideLine {
                    id: -(index as i64 + 1),
                    view_id,
                    dimension_id,
                    position: index as i64,
                    spec: GuideLineSpec::extent(side),
                });
            }
            Ok(())
        })
    }

    pub fn view_update(
        &self,
        id: i64,
        name: &str,
        container_id: Option<i64>,
    ) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, id)?;
        self.valid_source(&item_type, container_id)?;
        if name.trim().is_empty() {
            return Err(Error::InvalidValue("view name is empty".into()));
        }
        self.mutate(&item_type, |guide| {
            let view = guide
                .views
                .iter_mut()
                .find(|view| view.id == id)
                .ok_or_else(|| Error::NotFound("view".into()))?;
            view.name = name.into();
            view.container_id = container_id;
            Ok(())
        })
    }

    fn valid_drawn_at(guide: &DimensionGuide, drawn_at: &DrawnAt) -> Result<()> {
        for side in [&drawn_at.horizontal, &drawn_at.vertical] {
            if side.is_empty() {
                return Err(Error::InvalidValue(
                    "Drawn at needs a field on each side".into(),
                ));
            }
            let mut used = HashSet::new();
            for key in side {
                if !guide.dimensions.iter().any(|d| d.attribute_key == *key) {
                    return Err(Error::InvalidValue(format!(
                        "{key} is not a measurement of this type"
                    )));
                }
                if !used.insert(key) {
                    return Err(Error::InvalidValue(format!(
                        "duplicate Drawn at field {key}"
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn view_drawn_at_set(
        &self,
        view_id: i64,
        drawn_at: Option<DrawnAt>,
    ) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, view_id)?;
        self.mutate(&item_type, |guide| {
            if let Some(value) = &drawn_at {
                Self::valid_drawn_at(guide, value)?;
            }
            let view = guide
                .views
                .iter_mut()
                .find(|v| v.id == view_id)
                .ok_or_else(|| Error::NotFound("view".into()))?;
            view.drawn_at = drawn_at;
            Ok(())
        })
    }

    pub fn set_view_drawn_at_set(
        &self,
        set_id: i64,
        view_id: i64,
        drawn_at: Option<DrawnAt>,
    ) -> Result<GuideSetView> {
        self.mutate_set(set_id, |original, diff, _, _| {
            let guide = effective_guide(original, Some(diff));
            if !guide.views.iter().any(|v| v.id == view_id) {
                return Err(Error::NotFound("view".into()));
            }
            if let Some(value) = &drawn_at {
                Self::valid_drawn_at(&guide, value)?;
            }
            if let Some(view) = diff.views.iter_mut().find(|v| v.id == view_id) {
                view.drawn_at = drawn_at;
                return Ok(());
            }
            if let Some(change) = diff
                .changes
                .iter_mut()
                .find(|c| c.entity == GuideEntity::View && c.target_id == view_id)
            {
                change.drawn_at = drawn_at;
            } else if drawn_at.is_some() {
                diff.changes.push(GuideSetChange {
                    set_id,
                    entity: GuideEntity::View,
                    target_id: view_id,
                    left_out: false,
                    container_id: None,
                    spec: None,
                    count_key: None,
                    count_changed: false,
                    drawn_at,
                });
            }
            Ok(())
        })
    }

    pub fn view_remove(&self, id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, id)?;
        self.mutate(&item_type, |guide| {
            guide.views.retain(|view| view.id != id);
            guide.lines.retain(|line| line.view_id != id);
            guide.references.retain(|reference| reference.view_id != id);
            for view in &mut guide.views {
                if view.detail_of == Some(id) {
                    view.detail_of = None;
                }
            }
            for (position, view) in guide.views.iter_mut().enumerate() {
                view.position = position as i64;
            }
            Ok(())
        })
    }

    pub fn views_reorder(&self, item_type: &str, ids: &[i64]) -> Result<DimensionGuide> {
        self.mutate(item_type, |guide| {
            check_order(ids, guide.views.iter().map(|v| v.id))?;
            for view in &mut guide.views {
                view.position = ids.iter().position(|id| *id == view.id).expect("checked") as i64;
            }
            guide.views.sort_by_key(|view| view.position);
            Ok(())
        })
    }

    pub fn line_set(
        &self,
        view_id: i64,
        dimension_id: i64,
        spec: GuideLineSpec,
    ) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, view_id)?;
        spec.validate().map_err(Error::InvalidValue)?;
        let spec = spec.trimmed();
        let fields = self.fields()?;
        self.mutate(&item_type, |guide| {
            let key = guide
                .dimensions
                .iter()
                .find(|d| d.id == dimension_id)
                .map(|d| d.attribute_key.clone());
            if dimension_id < crate::mechanisms::dimension_guide::SUM_SLOT_BASE && key.is_none() {
                return Err(Error::NotFound("dimension".into()));
            }
            validate_sum(guide, dimension_id, &spec)?;
            let existing = guide
                .lines
                .iter()
                .position(|line| line.view_id == view_id && line.dimension_id == dimension_id);
            if let Some(key) = &key {
                rule_allowed(&fields, key, &spec, existing.map(|i| &guide.lines[i].spec))?;
            }
            let mut spec = spec.clone();
            let changed_place = existing.is_none_or(|i| {
                guide.lines[i].spec.side != spec.side
                    || guide.lines[i].spec.row != spec.row
                    || guide.lines[i].spec.placement() != spec.placement()
            });
            if changed_place
                && spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
                && let Some(taken) = guide.lines.iter().find(|line| {
                    line.view_id == view_id
                        && Some(line.dimension_id) != existing.map(|_| dimension_id)
                        && line.spec.placement()
                            == crate::domain::dimension_guide::LinePlacement::Outside
                        && line.spec.side == spec.side
                        && line.spec.row == spec.row
                })
            {
                if existing.is_some_and(|i| {
                    guide.lines[i].spec.placement()
                        == crate::domain::dimension_guide::LinePlacement::Across
                }) {
                    while guide.lines.iter().any(|line| {
                        line.view_id == view_id
                            && line.dimension_id != dimension_id
                            && line.spec.placement()
                                == crate::domain::dimension_guide::LinePlacement::Outside
                            && line.spec.side == spec.side
                            && line.spec.row == spec.row
                    }) {
                        spec.row += 1;
                    }
                } else {
                    return Err(Error::LinePlaceTaken {
                        side: format!("{:?}", spec.side).to_lowercase(),
                        row: spec.row,
                        line_id: taken.id,
                    });
                }
            }
            if let Some(index) = existing {
                guide.lines[index].spec = spec;
                return Ok(());
            }
            let position = guide
                .lines
                .iter()
                .filter(|line| line.view_id == view_id)
                .count() as i64;
            guide.lines.push(GuideLine {
                id: -1,
                view_id,
                dimension_id,
                position,
                spec,
            });
            Ok(())
        })
    }

    pub fn line_add(&self, view_id: i64, dimension_id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, view_id)?;
        let fields = self.fields()?;
        self.mutate(&item_type, |guide| {
            let dimension = guide
                .dimensions
                .iter()
                .find(|d| d.id == dimension_id)
                .ok_or_else(|| Error::NotFound("dimension".into()))?;
            if guide
                .lines
                .iter()
                .any(|line| line.view_id == view_id && line.dimension_id == dimension_id)
            {
                return Err(Error::DimensionAlreadyInView);
            }
            let label = dimension.label.as_deref().or_else(|| {
                fields
                    .iter()
                    .find(|f| f.key == dimension.attribute_key)
                    .map(|f| f.label.as_str())
            });
            let mut spec = new_line_spec(&fields, &dimension.attribute_key, label);
            (spec.side, spec.row) = suggested_place(
                &guide
                    .lines
                    .iter()
                    .filter(|l| l.view_id == view_id)
                    .map(|l| l.spec.clone())
                    .collect::<Vec<_>>(),
                spec.side,
            );
            let position = guide.lines.iter().filter(|l| l.view_id == view_id).count() as i64;
            guide.lines.push(GuideLine {
                id: -1,
                view_id,
                dimension_id,
                position,
                spec,
            });
            Ok(())
        })
    }

    pub fn line_remove(&self, id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Line, id)?;
        self.mutate(&item_type, |guide| {
            let view_id = guide
                .lines
                .iter()
                .find(|line| line.id == id)
                .ok_or_else(|| Error::NotFound("line".into()))?
                .view_id;
            guide.lines.retain(|line| line.id != id);
            for (position, line) in guide
                .lines
                .iter_mut()
                .filter(|line| line.view_id == view_id)
                .enumerate()
            {
                line.position = position as i64;
            }
            Ok(())
        })
    }

    pub fn reference_remove(&self, view_id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::View, view_id)?;
        self.mutate(&item_type, |guide| {
            guide
                .references
                .retain(|reference| reference.view_id != view_id);
            Ok(())
        })
    }

    /// Validate a complete guide before the single replacement write used by the dev import.
    pub fn replace(&self, guide: &DimensionGuide) -> Result<DimensionGuide> {
        let fields: HashSet<_> = self.fields()?.into_iter().map(|field| field.key).collect();
        let mut seen = HashSet::new();
        for dimension in &guide.dimensions {
            if !fields.contains(&dimension.attribute_key) {
                return Err(Error::NotADimensionField(dimension.attribute_key.clone()));
            }
            if !seen.insert(&dimension.attribute_key) {
                return Err(Error::InvalidValue(format!(
                    "duplicate dimension {}",
                    dimension.attribute_key
                )));
            }
        }
        for view in &guide.views {
            self.valid_source(&guide.item_type, view.container_id)?;
            if let Some(drawn_at) = &view.drawn_at {
                Self::valid_drawn_at(guide, drawn_at)?;
            }
        }
        let mut seen_lines = HashSet::new();
        let mut seen_places = std::collections::HashMap::new();
        for line in &guide.lines {
            line.spec.validate().map_err(Error::InvalidValue)?;
            if !guide.views.iter().any(|v| v.id == line.view_id) {
                return Err(Error::ViewSourceInvalid(line.view_id.to_string()));
            }
            if line.dimension_id < crate::mechanisms::dimension_guide::SUM_SLOT_BASE
                && !guide.dimensions.iter().any(|d| d.id == line.dimension_id)
            {
                return Err(Error::NotFound("dimension".into()));
            }
            validate_sum(guide, line.dimension_id, &line.spec)?;
            if !seen_lines.insert((line.view_id, line.dimension_id)) {
                return Err(Error::DimensionAlreadyInView);
            }
            if line.spec.placement() == crate::domain::dimension_guide::LinePlacement::Outside
                && let Some(line_id) =
                    seen_places.insert((line.view_id, line.spec.side as u8, line.spec.row), line.id)
            {
                let view = guide
                    .views
                    .iter()
                    .find(|v| v.id == line.view_id)
                    .map(|v| v.name.as_str())
                    .unwrap_or("view");
                return Err(Error::LinePlaceTakenInView {
                    view: view.to_string(),
                    side: format!("{:?}", line.spec.side),
                    row: line.spec.row,
                    line_id,
                });
            }
        }
        self.store.dimension_guide_replace(guide)?;
        self.get(&guide.item_type)
    }
}

/// LC6 (b): is `key` a `decimal_list` field (drawn as repeated parts)?
fn is_list(fields: &[EligibleDimensionField], key: &str) -> bool {
    fields
        .iter()
        .any(|f| f.key == key && f.core_type == CoreType::DecimalList)
}

/// LC6 (b): `parts` only on a list field; a list field's new line or changed spec is `parts`.
/// A line that exists and keeps its spec is never refused.
fn validate_sum(guide: &DimensionGuide, dimension_id: i64, spec: &GuideLineSpec) -> Result<()> {
    use crate::mechanisms::dimension_guide::SUM_SLOT_BASE;
    if dimension_id >= SUM_SLOT_BASE {
        if spec.sum_of.is_empty() {
            return Err(Error::InvalidValue("a sum needs a dimension".into()));
        }
        if spec
            .sum_of
            .iter()
            .any(|id| !guide.dimensions.iter().any(|d| d.id == *id))
        {
            return Err(Error::NotFound("dimension".into()));
        }
    } else if spec.is_sum() {
        return Err(Error::InvalidValue("a sum needs its own slot".into()));
    }
    Ok(())
}

fn ordered_sum_members(guide: &DimensionGuide, view_id: i64, ids: &[i64]) -> Result<Vec<i64>> {
    if !guide.views.iter().any(|v| v.id == view_id) {
        return Err(Error::NotFound("view".into()));
    }
    if ids.len() < 2 {
        return Err(Error::InvalidValue(
            "a sum needs two or more dimensions".into(),
        ));
    }
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        return Err(Error::InvalidValue("a dimension is in the sum once".into()));
    }
    for id in ids {
        if !guide.dimensions.iter().any(|d| d.id == *id) {
            return Err(Error::NotFound("dimension".into()));
        }
    }
    let mut members = ids.to_vec();
    members.sort_by_key(|id| {
        guide
            .dimensions
            .iter()
            .find(|d| d.id == *id)
            .map_or(i64::MAX, |d| d.position)
    });
    if guide
        .lines
        .iter()
        .any(|l| l.view_id == view_id && l.spec.sum_of == members)
    {
        return Err(Error::InvalidValue(
            "this sum is already on the view".into(),
        ));
    }
    Ok(members)
}

fn ordered_sum_members_for_draft(
    guide: &DimensionGuide,
    view_id: i64,
    ids: &[i64],
    revising: Option<i64>,
) -> Result<Vec<i64>> {
    let mut copy = guide.clone();
    if let Some(id) = revising {
        copy.lines.retain(|line| line.id != id);
    }
    ordered_sum_members(&copy, view_id, ids)
}

fn rule_allowed(
    fields: &[EligibleDimensionField],
    key: &str,
    spec: &GuideLineSpec,
    existing: Option<&GuideLineSpec>,
) -> Result<()> {
    let list = is_list(fields, key);
    let parts = matches!(spec.rule, LineRule::Parts { .. });
    if parts && !list {
        return Err(Error::InvalidValue(
            "repeated parts need a list field".into(),
        ));
    }
    if list && !parts && existing != Some(spec) {
        return Err(Error::InvalidValue(
            "a list field is drawn as repeated parts".into(),
        ));
    }
    Ok(())
}

/// The spec `line_add` starts a line with: a list field → `parts` named after the dimension
/// (lower-cased, one trailing `s` dropped) along the top (LC6 (b)); otherwise an `extent` at the
/// bottom, or on the right for a height. The caller picks the row, and the top for a second overall
/// width line (`suggested_place`).
fn new_line_spec(
    fields: &[EligibleDimensionField],
    key: &str,
    label: Option<&str>,
) -> GuideLineSpec {
    if is_list(fields, key) {
        let name = label.unwrap_or(key).trim().to_lowercase();
        let part: String = name
            .strip_suffix('s')
            .unwrap_or(&name)
            .chars()
            .take(40)
            .collect();
        return GuideLineSpec {
            rule: LineRule::Parts { part, total: false },
            ..GuideLineSpec::extent(LineSide::Top)
        };
    }
    GuideLineSpec::extent(if is_height(key, label) {
        LineSide::Right
    } else {
        LineSide::Bottom
    })
}

/// GS.9 (§4.6 `dimension_guide_shots`): the shots a view of `item_type` can be drawn from,
/// grouped by set: the Original first (its shots in shooting order), then the template's sets in
/// priority order, each with its effective shots (left-out ones not listed) and its own example
/// photo where it replaced one (10G §15). No template → no group.
pub fn shot_groups(
    templates: &crate::services::templates::TemplatesService<'_>,
    rules: &crate::services::template_rules::TemplateRulesService<'_>,
    item_type: &str,
) -> Result<Vec<GuideShotGroup>> {
    use crate::domain::template::{Container, ShotMark};
    let Some(template) = templates.get(item_type)? else {
        return Ok(Vec::new());
    };
    let shot = |c: &Container| GuideShot {
        container_id: c.id,
        shoot_no: c.shoot_no,
        name: c.name.clone(),
        example_path: c.example_path.clone(),
    };
    let mut original: Vec<&Container> = template.containers.iter().collect();
    original.sort_by_key(|c| (c.shoot_no, c.id));
    let mut groups = vec![GuideShotGroup {
        set_id: None,
        name: "Original".into(),
        shots: original.into_iter().map(shot).collect(),
    }];
    for rule in rules.rules(template.id)? {
        let mut shots: Vec<GuideShot> = rule
            .shots
            .iter()
            .filter(|s| s.mark != ShotMark::LeftOut)
            .map(|s| shot(&s.container))
            .collect();
        shots.sort_by_key(|s| (s.shoot_no, s.container_id));
        groups.push(GuideShotGroup {
            set_id: Some(rule.id),
            name: rule.display_name,
            shots,
        });
    }
    Ok(groups)
}

fn check_order(ids: &[i64], current: impl Iterator<Item = i64>) -> Result<()> {
    let expected: HashSet<_> = current.collect();
    if ids.len() != expected.len() || ids.iter().copied().collect::<HashSet<_>>() != expected {
        return Err(Error::InvalidValue(
            "reorder must name every row once".into(),
        ));
    }
    Ok(())
}
