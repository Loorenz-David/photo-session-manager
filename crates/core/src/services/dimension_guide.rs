//! Validated, whole-guide edits. Each public mutation commits one replacement transaction.
use crate::{
    Error, Result,
    domain::dimension_guide::{
        DimensionGuide, EligibleDimensionField, GuideDimension, GuideEntity, GuideLine,
        GuideLineSpec, GuideView, LineSide,
    },
    mechanisms::{
        dimension_guide::{is_height, next_free_row, starting_lines},
        template::type_key,
    },
    ports::store::Store,
};
use std::collections::HashSet;

pub struct DimensionGuideService<'a> {
    store: &'a dyn Store,
}

impl<'a> DimensionGuideService<'a> {
    pub fn new(store: &'a dyn Store) -> Self {
        Self { store }
    }

    pub fn fields(&self) -> Result<Vec<EligibleDimensionField>> {
        self.store.eligible_dimension_fields()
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
        if template
            .as_ref()
            .is_some_and(|template| template.containers.iter().any(|c| c.id == container_id))
        {
            Ok(())
        } else {
            Err(Error::ViewSourceInvalid(container_id.to_string()))
        }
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

    pub fn dimension_usage(&self, id: i64) -> Result<Vec<String>> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        let guide = self.get(&item_type)?;
        Ok(guide
            .views
            .iter()
            .filter(|view| {
                guide
                    .lines
                    .iter()
                    .any(|line| line.view_id == view.id && line.dimension_id == id)
            })
            .map(|view| view.name.clone())
            .collect())
    }

    pub fn dimension_remove(&self, id: i64) -> Result<DimensionGuide> {
        let item_type = self.owner(GuideEntity::Dimension, id)?;
        self.mutate(&item_type, |guide| {
            guide.dimensions.retain(|d| d.id != id);
            guide.lines.retain(|line| line.dimension_id != id);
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
            });
            let starts = starting_lines(
                &guide
                    .dimensions
                    .iter()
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
        self.mutate(&item_type, |guide| {
            if !guide.dimensions.iter().any(|d| d.id == dimension_id) {
                return Err(Error::NotFound("dimension".into()));
            }
            let existing = guide
                .lines
                .iter()
                .position(|line| line.view_id == view_id && line.dimension_id == dimension_id);
            let changed_place = existing.is_none_or(|i| {
                guide.lines[i].spec.side != spec.side || guide.lines[i].spec.row != spec.row
            });
            if changed_place
                && let Some(taken) = guide.lines.iter().find(|line| {
                    line.view_id == view_id
                        && Some(line.dimension_id) != existing.map(|_| dimension_id)
                        && line.spec.side == spec.side
                        && line.spec.row == spec.row
                })
            {
                return Err(Error::LinePlaceTaken {
                    side: format!("{:?}", spec.side).to_lowercase(),
                    row: spec.row,
                    line_id: taken.id,
                });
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
            let side = if is_height(&dimension.attribute_key, label) {
                LineSide::Right
            } else {
                LineSide::Bottom
            };
            let mut spec = GuideLineSpec::extent(side);
            spec.row = next_free_row(
                &guide
                    .lines
                    .iter()
                    .filter(|l| l.view_id == view_id)
                    .map(|l| l.spec.clone())
                    .collect::<Vec<_>>(),
                side,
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
        }
        let mut seen_lines = HashSet::new();
        let mut seen_places = std::collections::HashMap::new();
        for line in &guide.lines {
            line.spec.validate().map_err(Error::InvalidValue)?;
            if !guide.views.iter().any(|v| v.id == line.view_id) {
                return Err(Error::ViewSourceInvalid(line.view_id.to_string()));
            }
            if !guide.dimensions.iter().any(|d| d.id == line.dimension_id) {
                return Err(Error::NotFound("dimension".into()));
            }
            if !seen_lines.insert((line.view_id, line.dimension_id)) {
                return Err(Error::DimensionAlreadyInView);
            }
            if let Some(line_id) =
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

fn check_order(ids: &[i64], current: impl Iterator<Item = i64>) -> Result<()> {
    let expected: HashSet<_> = current.collect();
    if ids.len() != expected.len() || ids.iter().copied().collect::<HashSet<_>>() != expected {
        return Err(Error::InvalidValue(
            "reorder must name every row once".into(),
        ));
    }
    Ok(())
}
