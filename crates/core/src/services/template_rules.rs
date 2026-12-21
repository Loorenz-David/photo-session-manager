//! CR8 (corrections master plan §5 ET, RE1, RU; 10G §11): property rules on a shooting template —
//! the rules service the editor calls (one transaction per call, each returning the template's
//! rules as the editor shows them) and `settle`, which gives a session its effective template.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    Error, Result,
    domain::{
        attribute::{CoreType, Definition},
        composition::Shape,
        property_rule::{Condition, ConditionState, Field, Properties, TestKind},
        template::{
            AddedShot, Container, OrderKind, Presets, Rule, RuleShotView, RuleView, ShotChange,
            ShotMark, Template,
        },
    },
    mechanisms::{
        name_key::name_key,
        property_rules::{convert_measure, fits, number_text, rule_text, state},
        template::{Entry, effective, entry_container, left_out, sequences},
    },
    ports::{
        clock::Clock,
        images::Imaging,
        store::{Store, StoreTx},
    },
    services::{attributes::form_fields, property_rules, templates::TemplatesService},
};

/// RE1: one condition as the editor sends it (the property's integration and kind are the
/// definition's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionInput {
    pub key: String,
    pub test: TestKind,
    pub values: Vec<String>,
    pub unit: Option<String>,
}

/// RE1: a type shot as the rule should have it (stored as its differences, ET1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotChangeInput {
    pub left_out: bool,
    pub presets: Presets,
}

pub struct TemplateRulesService<'a> {
    store: &'a dyn Store,
    clock: &'a dyn Clock,
    imaging: &'a dyn Imaging,
    folder: PathBuf,
    integration: Option<&'a str>,
}

fn invalid(message: &str) -> Error {
    Error::InvalidValue(message.to_owned())
}

/// As `TemplatesService::container_presets_set`.
fn check_presets(presets: &Presets) -> Result<()> {
    if presets.zoom > 80
        || presets.shape == Some(Shape::Free)
        || presets.frame_position.x > 100
        || presets.frame_position.y > 100
    {
        return Err(invalid("preset is out of range"));
    }
    Ok(())
}

/// Blank text (after trimming) is `None`.
fn clean(text: &str) -> Option<String> {
    Some(text.trim())
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

/// The form fields of the configured integration, without values: what a condition's state and
/// text are read against (RE1).
fn form_properties(
    tx: &dyn StoreTx,
    item_type: &str,
    integration: Option<&str>,
) -> Result<Properties> {
    Ok(form_fields(tx, item_type, integration)?
        .into_iter()
        .map(|definition| {
            (
                definition.key.clone(),
                Field {
                    definition,
                    value: None,
                },
            )
        })
        .collect())
}

/// RE1 (v7) validation and normalisation of one condition against its definition: made-up
/// values are stored; texts trimmed, empty ones and `name_key` duplicates dropped; numbers through
/// `number_text`; a boolean `any_of` value is `yes` or `no`.
fn condition_of(input: ConditionInput, definition: &Definition) -> Result<Condition> {
    let kind = definition.core_type;
    if !fits(kind, input.test) {
        return Err(invalid("the condition does not fit the property"));
    }
    let mut values: Vec<String> = Vec::new();
    // NC3 (CR19): a number test's values are numbers on every kind (a choice or text included).
    let number_test = !matches!(input.test, TestKind::AnyOf | TestKind::Yes | TestKind::No);
    match kind {
        _ if number_test => {
            for value in input.values {
                values.push(number_text(&value).ok_or_else(|| invalid("not a number"))?);
            }
        }
        CoreType::Boolean => {
            if input.test == TestKind::AnyOf {
                for value in input.values {
                    let value = value.trim().to_owned();
                    if value != "yes" && value != "no" {
                        return Err(invalid("not yes or no"));
                    }
                    if !values.contains(&value) {
                        values.push(value);
                    }
                }
            }
        }
        CoreType::Integer
        | CoreType::Decimal
        | CoreType::DecimalList
        | CoreType::Rating
        | CoreType::Dimension
        | CoreType::Weight
        | CoreType::Money => {
            for value in input.values {
                values.push(number_text(&value).ok_or_else(|| invalid("not a number"))?);
            }
        }
        _ => {
            for value in input.values {
                let value = value.trim().to_owned();
                if !value.is_empty() && !values.iter().any(|v| name_key(v) == name_key(&value)) {
                    values.push(value);
                }
            }
        }
    }
    let unit = match kind {
        CoreType::Dimension | CoreType::Weight => {
            let unit = input
                .unit
                .filter(|u| !u.is_empty())
                .ok_or_else(|| invalid("not one of the property's units"))?;
            if definition
                .units()
                .is_some_and(|units| !units.contains(&unit.as_str()))
            {
                return Err(invalid("not one of the property's units"));
            }
            Some(unit)
        }
        _ => None,
    };
    Ok(Condition {
        integration: definition.integration.clone(),
        key: definition.key.clone(),
        kind,
        test: input.test,
        values,
        unit,
    })
}

/// ET1: the stored difference of `wanted` from the type shot `base` (`None` = nothing differs
/// and the shot is not left out: no row).
/// OP3 (CR20): the set's own example, name and description of `stored` are kept.
fn change_of(
    container: &Container,
    input: &ShotChangeInput,
    stored: Option<&ShotChange>,
) -> Option<ShotChange> {
    let base = &container.presets;
    let wanted = &input.presets;
    let change = ShotChange {
        container_id: container.id,
        left_out: input.left_out,
        split: (wanted.split != base.split).then_some(wanted.split),
        shape: (wanted.shape != base.shape).then_some(wanted.shape),
        zoom: (wanted.zoom != base.zoom).then_some(wanted.zoom),
        frame_position: (wanted.frame_position != base.frame_position)
            .then_some(wanted.frame_position),
        example_file: stored.and_then(|s| s.example_file.clone()),
        name: stored.and_then(|s| s.name.clone()),
        description: stored.and_then(|s| s.description.clone()),
        // NE6 (projection L7): a preset edit never changes the set's look of the shot.
        look: stored.and_then(|s| s.look),
        // SC3: nor its clean-up.
        cleanup: stored.and_then(|s| s.cleanup.clone()),
    };
    kept(change)
}

/// ET1 / OP1: a change row stays while it leaves the shot out or stores any field.
fn kept(change: ShotChange) -> Option<ShotChange> {
    (change.left_out || stores_field(&change)).then_some(change)
}

fn stores_field(change: &ShotChange) -> bool {
    change.split.is_some()
        || change.shape.is_some()
        || change.zoom.is_some()
        || change.frame_position.is_some()
        || change.example_file.is_some()
        || change.name.is_some()
        || change.description.is_some()
        || change.look.is_some()
        || change.cleanup.is_some()
}

/// The next rank among the rule's added shots anchored at `after` in one order.
fn next_rank(
    added: &[AddedShot],
    after: Option<i64>,
    place: impl Fn(&AddedShot) -> (Option<i64>, i64),
) -> i64 {
    added
        .iter()
        .filter(|a| place(a).0 == after)
        .map(|a| place(a).1 + 1)
        .max()
        .unwrap_or(0)
}

impl<'a> TemplateRulesService<'a> {
    pub fn new(
        store: &'a dyn Store,
        clock: &'a dyn Clock,
        imaging: &'a dyn Imaging,
        folder: PathBuf,
        integration: Option<&'a str>,
    ) -> Self {
        Self {
            store,
            clock,
            imaging,
            folder,
            integration,
        }
    }

    /// One store transaction; its value.
    fn run<T>(&self, mut op: impl FnMut(&mut dyn StoreTx) -> Result<T>) -> Result<T> {
        let mut out = None;
        self.store.transaction(&mut |tx| {
            out = Some(op(tx)?);
            Ok(())
        })?;
        out.ok_or_else(|| Error::InvalidData("rules transaction gave nothing".into()))
    }

    fn file_path(&self, template_id: i64, file: &str) -> PathBuf {
        self.folder.join(template_id.to_string()).join(file)
    }

    fn remove_file(&self, template_id: i64, file: Option<&str>) -> Result<()> {
        if let Some(file) = file {
            let path = self.file_path(template_id, file);
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    fn copy_example(&self, template_id: i64, source: &Path) -> Result<String> {
        TemplatesService::new(self.store, self.clock, self.imaging, self.folder.clone())
            .copy_example(template_id, source)
    }

    fn present(&self, template_id: i64, mut container: Container) -> Container {
        container.example_path = container.example_file.as_ref().map(|file| {
            self.file_path(template_id, file)
                .to_string_lossy()
                .into_owned()
        });
        container
    }

    /// RE1 "the view": the template's rules in list order.
    fn view(&self, tx: &dyn StoreTx, template_id: i64) -> Result<Vec<RuleView>> {
        let base = tx.template_by_id(template_id)?;
        let props = form_properties(tx, &base.item_type, self.integration)?;
        Ok(tx
            .template_rules(template_id)?
            .iter()
            .map(|rule| self.rule_view(&base, rule, &props))
            .collect())
    }

    fn rule_view(&self, base: &Template, rule: &Rule, props: &Properties) -> RuleView {
        let conditions: Vec<_> = rule
            .conditions
            .iter()
            .map(|c| {
                let field = props.get(&c.key);
                let state = state(c, props);
                let stale_values = match field {
                    Some(f)
                        if c.test == TestKind::AnyOf
                            && matches!(c.kind, CoreType::Choice | CoreType::MultiChoice)
                            && f.definition.core_type == c.kind =>
                    {
                        c.values
                            .iter()
                            .filter(|v| !f.definition.choices.contains(v))
                            .cloned()
                            .collect()
                    }
                    _ => Vec::new(),
                };
                crate::domain::template::ConditionView {
                    condition: c.clone(),
                    label: field.map_or_else(|| c.key.clone(), |f| f.definition.label.clone()),
                    state,
                    stale_values,
                }
            })
            .collect();
        let ready = conditions
            .iter()
            .filter(|c| c.state == ConditionState::Ready)
            .count();
        let sentence = if ready == 0 {
            format!("{}: add a condition", base.item_type)
        } else {
            let mut text = format!(
                "{} where {}",
                base.item_type,
                rule_text(&rule.conditions, props)
            );
            if ready < conditions.len() {
                text.push_str(" — not used until every condition is complete");
            }
            text
        };
        let effective = effective(base, Some(rule));
        let (finals, shoots) = sequences(base, rule);
        let shots = finals
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let id = entry.id();
                let container = effective
                    .containers
                    .iter()
                    .find(|c| c.id == id)
                    .cloned()
                    .unwrap_or_else(|| entry_container(*entry, rule));
                let mark = match entry {
                    Entry::Added(_) => ShotMark::Added,
                    Entry::Type(_) if left_out(rule, id) => ShotMark::LeftOut,
                    Entry::Type(_)
                        if rule
                            .changes
                            .iter()
                            .any(|ch| ch.container_id == id && stores_field(ch)) =>
                    {
                        ShotMark::Changed
                    }
                    Entry::Type(_) => ShotMark::Template,
                };
                let own = match entry {
                    Entry::Type(_) => rule.changes.iter().find(|ch| ch.container_id == id),
                    Entry::Added(_) => None,
                };
                RuleShotView {
                    container: self.present(base.id, container),
                    mark,
                    own_example: own.is_some_and(|ch| ch.example_file.is_some()),
                    own_name: own.and_then(|ch| ch.name.clone()),
                    own_description: own.and_then(|ch| ch.description.clone()),
                    final_index: i as i64 + 1,
                    shoot_index: shoots
                        .iter()
                        .position(|e| e.id() == id)
                        .map_or(0, |p| p as i64 + 1),
                }
            })
            .collect();
        RuleView {
            id: rule.id,
            position: rule.position,
            name: rule.name.clone(),
            // CR10 RE1 (amended): a set with no ready condition reads "New set", whatever its
            // stored auto name (older rows hold "New rule").
            display_name: rule.name.clone().unwrap_or_else(|| {
                if ready == 0 {
                    "New set".to_owned()
                } else {
                    rule.auto_name.clone()
                }
            }),
            sentence,
            usable: !conditions.is_empty() && ready == conditions.len(),
            conditions,
            shots,
            own_final: rule.final_order.is_some(),
            own_shooting: rule.shoot_order.is_some(),
        }
    }

    /// The rule, its template and that template's id.
    fn rule_of(tx: &dyn StoreTx, rule_id: i64) -> Result<(Template, Rule)> {
        let template_id = tx
            .template_rule_owner(rule_id)?
            .ok_or_else(|| Error::NotFound("rule".into()))?;
        let rule = tx
            .template_rules(template_id)?
            .into_iter()
            .find(|r| r.id == rule_id)
            .ok_or_else(|| Error::NotFound("rule".into()))?;
        Ok((tx.template_by_id(template_id)?, rule))
    }

    /// The added shot's rule and template.
    fn shot_of(tx: &dyn StoreTx, shot_id: i64) -> Result<(Template, Rule)> {
        let rule_id = tx
            .template_rule_shot_owner(shot_id)?
            .ok_or_else(|| Error::NotFound("rule shot".into()))?;
        Self::rule_of(tx, rule_id)
    }

    /// Changes one added shot of its rule and saves the rule; the template's rules.
    fn edit_shot(
        &self,
        shot_id: i64,
        mut op: impl FnMut(&mut AddedShot) -> Result<()>,
    ) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::shot_of(tx, shot_id)?;
            let shot = rule
                .added
                .iter_mut()
                .find(|a| a.id == shot_id)
                .ok_or_else(|| Error::NotFound("rule shot".into()))?;
            op(shot)?;
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    pub fn rules(&self, template_id: i64) -> Result<Vec<RuleView>> {
        self.run(|tx| self.view(tx, template_id))
    }

    pub fn rule_add(&self, template_id: i64) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            tx.template_by_id(template_id)?;
            tx.template_rule_insert(template_id, now)?;
            self.view(tx, template_id)
        })
    }

    pub fn rule_delete(&self, rule_id: i64) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        let mut files: Vec<String> = Vec::new();
        let mut owner = 0;
        let views = self.run(|tx| {
            let (template, rule) = Self::rule_of(tx, rule_id)?;
            owner = template.id;
            // OP4 (CR20): the set's own copies of type shots go with its added shots' files.
            files = rule
                .added
                .iter()
                .filter_map(|a| a.example_file.clone())
                .chain(rule.changes.iter().filter_map(|ch| ch.example_file.clone()))
                .collect();
            tx.template_rule_delete(rule_id)?;
            for (n, mut other) in tx.template_rules(template.id)?.into_iter().enumerate() {
                if other.position != n as i64 + 1 {
                    other.position = n as i64 + 1;
                    tx.template_rule_save(&other, now)?;
                }
            }
            self.view(tx, template.id)
        })?;
        for file in &files {
            self.remove_file(owner, Some(file))?;
        }
        Ok(views)
    }

    pub fn rules_reorder(&self, template_id: i64, ids: &[i64]) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            tx.template_by_id(template_id)?;
            let rules = tx.template_rules(template_id)?;
            let mut given = ids.to_vec();
            given.sort_unstable();
            given.dedup();
            let mut have: Vec<i64> = rules.iter().map(|r| r.id).collect();
            have.sort_unstable();
            if given.len() != ids.len() || given != have {
                return Err(invalid("rule order must include every rule once"));
            }
            for mut rule in rules {
                let position = ids.iter().position(|id| *id == rule.id).unwrap_or(0) as i64 + 1;
                if rule.position != position {
                    rule.position = position;
                    tx.template_rule_save(&rule, now)?;
                }
            }
            self.view(tx, template_id)
        })
    }

    pub fn rule_name_set(&self, rule_id: i64, name: &str) -> Result<Vec<RuleView>> {
        let name = clean(name);
        if name.as_ref().is_some_and(|n| n.chars().count() > 60) {
            return Err(invalid("name is too long"));
        }
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            rule.name = name.clone();
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    pub fn rule_conditions_set(
        &self,
        rule_id: i64,
        conditions: Vec<ConditionInput>,
    ) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            let fields = property_rules::rule_fields(tx, &template.item_type, self.integration)?;
            let mut written = Vec::with_capacity(conditions.len());
            for input in conditions.iter().cloned() {
                let definition = fields.iter().find(|d| d.key == input.key).ok_or_else(|| {
                    Error::InvalidValue(format!("not a property of {}", template.item_type))
                })?;
                written.push(condition_of(input, definition)?);
            }
            let props = form_properties(tx, &template.item_type, self.integration)?;
            rule.auto_name = rule_text(&written, &props);
            rule.conditions = written;
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    /// CU3 (CR25): the rule's condition at `index` replaced by `input`, whose values were typed in
    /// `from_unit` and are converted to `input.unit` (measured kinds; MC-A1's factors; values kept
    /// as typed where a unit has no factor), in one transaction (auto name and views as
    /// [`Self::rule_conditions_set`]). `InvalidValue` when there is no condition at `index`, or
    /// `from_unit` is not one of a measured field's units (nothing written).
    pub fn rule_condition_unit_set(
        &self,
        rule_id: i64,
        index: usize,
        input: ConditionInput,
        from_unit: &str,
    ) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            if index >= rule.conditions.len() {
                return Err(invalid("no condition at that place"));
            }
            let fields = property_rules::rule_fields(tx, &template.item_type, self.integration)?;
            let definition = fields.iter().find(|d| d.key == input.key).ok_or_else(|| {
                Error::InvalidValue(format!("not a property of {}", template.item_type))
            })?;
            let kind = definition.core_type;
            let mut input = input.clone();
            if matches!(kind, CoreType::Dimension | CoreType::Weight) {
                if definition
                    .units()
                    .is_some_and(|units| !units.contains(&from_unit))
                {
                    return Err(invalid("not one of the property's units"));
                }
                if let Some(to) = input.unit.clone().filter(|to| to != from_unit) {
                    input.values = input
                        .values
                        .into_iter()
                        .map(|value| match number_text(&value) {
                            Some(number) => {
                                convert_measure(kind, definition, &number, from_unit, &to)
                                    .unwrap_or(number)
                            }
                            None => value,
                        })
                        .collect();
                }
            }
            let condition = condition_of(input, definition)?;
            rule.conditions[index] = condition;
            let props = form_properties(tx, &template.item_type, self.integration)?;
            rule.auto_name = rule_text(&rule.conditions, &props);
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    pub fn rule_shot_set(
        &self,
        rule_id: i64,
        container_id: i64,
        change: ShotChangeInput,
    ) -> Result<Vec<RuleView>> {
        check_presets(&change.presets)?;
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            let container = template
                .containers
                .iter()
                .find(|c| c.id == container_id)
                .ok_or_else(|| Error::NotFound("container".into()))?;
            let stored = rule
                .changes
                .iter()
                .find(|ch| ch.container_id == container_id)
                .cloned();
            rule.changes.retain(|ch| ch.container_id != container_id);
            if let Some(stored) = change_of(container, &change, stored.as_ref()) {
                rule.changes.push(stored);
            }
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    /// OP3 (CR20): changes the set's change row of the type shot `container_id` (created when
    /// absent; dropped when it no longer stores anything) and saves the rule; the template's id
    /// and rules.
    fn edit_type_shot(
        &self,
        rule_id: i64,
        container_id: i64,
        mut op: impl FnMut(&mut ShotChange) -> Result<()>,
    ) -> Result<(i64, Vec<RuleView>)> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            if !template.containers.iter().any(|c| c.id == container_id) {
                return Err(Error::NotFound("container".into()));
            }
            let mut change = rule
                .changes
                .iter()
                .find(|ch| ch.container_id == container_id)
                .cloned()
                .unwrap_or(ShotChange {
                    container_id,
                    ..ShotChange::default()
                });
            op(&mut change)?;
            rule.changes.retain(|ch| ch.container_id != container_id);
            if let Some(change) = kept(change) {
                rule.changes.push(change);
                rule.changes.sort_by_key(|ch| ch.container_id);
            }
            tx.template_rule_save(&rule, now)?;
            Ok((template.id, self.view(tx, template.id)?))
        })
    }

    /// OP3 (CR20) "Replace photo" on a type shot in a set: a copy of `source` becomes the set's
    /// own example of the shot; the set's previous copy is removed (OP4).
    pub fn rule_type_example_set(
        &self,
        rule_id: i64,
        container_id: i64,
        source: &Path,
    ) -> Result<Vec<RuleView>> {
        let template_id = self.run(|tx| Ok(Self::rule_of(tx, rule_id)?.0.id))?;
        let file = self.copy_example(template_id, source)?;
        let mut old: Option<String> = None;
        match self.edit_type_shot(rule_id, container_id, |change| {
            old = change.example_file.replace(file.clone());
            Ok(())
        }) {
            Ok((template_id, views)) => {
                self.remove_file(template_id, old.as_deref())?;
                Ok(views)
            }
            Err(error) => {
                let _ = self.remove_file(template_id, Some(&file));
                Err(error)
            }
        }
    }

    /// OP3 (CR20) "Use the Original's photo": the set's own example of the shot is cleared and its
    /// copy removed (OP4).
    pub fn rule_type_example_reset(
        &self,
        rule_id: i64,
        container_id: i64,
    ) -> Result<Vec<RuleView>> {
        let mut old: Option<String> = None;
        let (template_id, views) = self.edit_type_shot(rule_id, container_id, |change| {
            old = change.example_file.take();
            Ok(())
        })?;
        self.remove_file(template_id, old.as_deref())?;
        Ok(views)
    }

    /// OP3 (CR20): the set's own name and description of a type shot, trimmed (blank → the
    /// Original's); RE1's limits (60 and 1000 characters).
    pub fn rule_type_label_set(
        &self,
        rule_id: i64,
        container_id: i64,
        name: &str,
        description: &str,
    ) -> Result<Vec<RuleView>> {
        let (name, description) = (clean(name), clean(description));
        if name.as_ref().is_some_and(|n| n.chars().count() > 60)
            || description
                .as_ref()
                .is_some_and(|d| d.chars().count() > 1000)
        {
            return Err(invalid("name or description is too long"));
        }
        Ok(self
            .edit_type_shot(rule_id, container_id, |change| {
                change.name = name.clone();
                change.description = description.clone();
                Ok(())
            })?
            .1)
    }

    pub fn rule_shot_add(&self, rule_id: i64, source: Option<&Path>) -> Result<Vec<RuleView>> {
        let template_id = self.run(|tx| Ok(Self::rule_of(tx, rule_id)?.0.id))?;
        let file = source
            .map(|s| self.copy_example(template_id, s))
            .transpose()?;
        let now = self.clock.now_ms();
        let result = self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            let last = |number: fn(&Container) -> i64| {
                template
                    .containers
                    .iter()
                    .max_by_key(|c| number(c))
                    .map(|c| c.id)
            };
            let final_after = last(|c| c.final_no);
            let shoot_after = last(|c| c.shoot_no);
            let id = tx.template_rule_shot_insert(rule_id)?;
            rule.added.push(AddedShot {
                id,
                example_file: file.clone(),
                example_path: None,
                name: None,
                description: None,
                presets: Presets::default(),
                final_after,
                final_rank: next_rank(&rule.added, final_after, |a| (a.final_after, a.final_rank)),
                shoot_after,
                shoot_rank: next_rank(&rule.added, shoot_after, |a| (a.shoot_after, a.shoot_rank)),
            });
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        });
        if result.is_err() {
            let _ = self.remove_file(template_id, file.as_deref());
        }
        result
    }

    pub fn rule_shot_remove(&self, shot_id: i64) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        let mut removed: Option<(i64, Option<String>)> = None;
        let views = self.run(|tx| {
            let (template, mut rule) = Self::shot_of(tx, shot_id)?;
            let file = rule
                .added
                .iter()
                .find(|a| a.id == shot_id)
                .and_then(|a| a.example_file.clone());
            rule.added.retain(|a| a.id != shot_id);
            tx.template_rule_save(&rule, now)?;
            removed = Some((template.id, file));
            self.view(tx, template.id)
        })?;
        if let Some((template_id, file)) = removed {
            self.remove_file(template_id, file.as_deref())?;
        }
        Ok(views)
    }

    pub fn rule_shot_example_set(&self, shot_id: i64, source: &Path) -> Result<Vec<RuleView>> {
        let template_id = self.run(|tx| Ok(Self::shot_of(tx, shot_id)?.0.id))?;
        let file = self.copy_example(template_id, source)?;
        let mut old: Option<String> = None;
        let result = self.edit_shot(shot_id, |shot| {
            old = shot.example_file.replace(file.clone());
            Ok(())
        });
        match result {
            Ok(views) => {
                self.remove_file(template_id, old.as_deref())?;
                Ok(views)
            }
            Err(error) => {
                let _ = self.remove_file(template_id, Some(&file));
                Err(error)
            }
        }
    }

    pub fn rule_shot_presets_set(&self, shot_id: i64, presets: Presets) -> Result<Vec<RuleView>> {
        check_presets(&presets)?;
        self.edit_shot(shot_id, |shot| {
            // NE6 (projection L7): a preset edit keeps the shot's look (SC3: and its clean-up).
            shot.presets = Presets {
                look: shot.presets.look,
                cleanup: shot.presets.cleanup.clone(),
                ..presets.clone()
            };
            Ok(())
        })
    }

    /// NE6 (MC-ND9 §1, projection L7): the set's look of the type shot `container_id`
    /// (`None` = the type shot's, `Some(None)` = no look); later arrivals only (10G §7).
    pub fn rule_shot_look_set(
        &self,
        rule_id: i64,
        container_id: i64,
        look: Option<Option<crate::domain::develop::LookId>>,
    ) -> Result<Vec<RuleView>> {
        self.edit_type_shot(rule_id, container_id, |change| {
            change.look = look;
            Ok(())
        })
        .map(|(_, rules)| rules)
    }

    /// NE6 (MC-ND9 §1, projection L7, L8): the look of a set's added shot (`None` = none).
    pub fn rule_added_shot_look_set(
        &self,
        shot_id: i64,
        look: Option<crate::domain::develop::LookId>,
    ) -> Result<Vec<RuleView>> {
        self.edit_shot(shot_id, |shot| {
            shot.presets.look = look;
            Ok(())
        })
    }

    /// SC3 (10L §Domain model): the set's clean-up of the type shot `container_id` (`None` = the
    /// type shot's, `Some(None)` = all on, no margins); later arrivals only. A margin above 0.5
    /// is refused (`InvalidData`).
    pub fn rule_shot_cleanup_set(
        &self,
        rule_id: i64,
        container_id: i64,
        cleanup: Option<Option<crate::domain::studio::CleanupPreset>>,
    ) -> Result<Vec<RuleView>> {
        let cleanup = match cleanup {
            Some(Some(preset)) => Some(Some(preset.checked()?)),
            other => other,
        };
        self.edit_type_shot(rule_id, container_id, |change| {
            change.cleanup = cleanup.clone();
            Ok(())
        })
        .map(|(_, rules)| rules)
    }

    /// SC3: the clean-up of a set's added shot (`None` = all on, no margins).
    pub fn rule_added_shot_cleanup_set(
        &self,
        shot_id: i64,
        cleanup: Option<crate::domain::studio::CleanupPreset>,
    ) -> Result<Vec<RuleView>> {
        let cleanup = cleanup.map(|preset| preset.checked()).transpose()?;
        self.edit_shot(shot_id, |shot| {
            shot.presets.cleanup = cleanup.clone();
            Ok(())
        })
    }

    pub fn rule_shot_label_set(
        &self,
        shot_id: i64,
        name: &str,
        description: &str,
    ) -> Result<Vec<RuleView>> {
        let (name, description) = (clean(name), clean(description));
        if name.as_ref().is_some_and(|n| n.chars().count() > 60)
            || description
                .as_ref()
                .is_some_and(|d| d.chars().count() > 1000)
        {
            return Err(invalid("name or description is too long"));
        }
        self.edit_shot(shot_id, |shot| {
            shot.name = name.clone();
            shot.description = description.clone();
            Ok(())
        })
    }

    /// RE1 (CR10 amended), ET1, ET6: one order of the set. `ids` lists every shot of the set once
    /// (every type shot, left-out ones included, and every added shot). While the set has no own
    /// list for that order and the type shots keep the Original's relative order, only the added
    /// shots' anchors are written (the set keeps following the Original); otherwise `ids` becomes
    /// the set's own list for that order.
    pub fn rule_shots_order_set(
        &self,
        rule_id: i64,
        order: OrderKind,
        ids: &[i64],
    ) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            let mut types: Vec<&Container> = template.containers.iter().collect();
            types.sort_by_key(|c| match order {
                OrderKind::Final => (c.final_no, c.id),
                OrderKind::Shooting => (c.shoot_no, c.id),
            });
            let type_ids: Vec<i64> = types.iter().map(|c| c.id).collect();
            let mut have: Vec<i64> = type_ids
                .iter()
                .copied()
                .chain(rule.added.iter().map(|a| a.id))
                .collect();
            have.sort_unstable();
            let mut given = ids.to_vec();
            given.sort_unstable();
            if given != have {
                return Err(invalid("the order must list every shot of the set once"));
            }
            let own = match order {
                OrderKind::Final => rule.final_order.is_some(),
                OrderKind::Shooting => rule.shoot_order.is_some(),
            };
            let given_types: Vec<i64> = ids
                .iter()
                .copied()
                .filter(|id| type_ids.contains(id))
                .collect();
            if own || given_types != type_ids {
                match order {
                    OrderKind::Final => rule.final_order = Some(ids.to_vec()),
                    OrderKind::Shooting => rule.shoot_order = Some(ids.to_vec()),
                }
                tx.template_rule_save(&rule, now)?;
                return self.view(tx, template.id);
            }
            let mut anchor: Option<i64> = None;
            let mut rank = 0;
            for id in ids {
                if type_ids.contains(id) {
                    anchor = Some(*id);
                    rank = 0;
                    continue;
                }
                if let Some(shot) = rule.added.iter_mut().find(|a| a.id == *id) {
                    match order {
                        OrderKind::Final => {
                            shot.final_after = anchor;
                            shot.final_rank = rank;
                        }
                        OrderKind::Shooting => {
                            shot.shoot_after = anchor;
                            shot.shoot_rank = rank;
                        }
                    }
                    rank += 1;
                }
            }
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    /// CR10 RE1, ET6: the set follows the Original's order again in `order` ("Use the Original's
    /// order"); its added shots keep their anchors.
    pub fn rule_order_reset(&self, rule_id: i64, order: OrderKind) -> Result<Vec<RuleView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            let (template, mut rule) = Self::rule_of(tx, rule_id)?;
            match order {
                OrderKind::Final => rule.final_order = None,
                OrderKind::Shooting => rule.shoot_order = None,
            }
            tx.template_rule_save(&rule, now)?;
            self.view(tx, template.id)
        })
    }

    /// RE1, PR1: the properties a rule of `item_type` may test (the editor's picker).
    pub fn rule_fields(&self, item_type: &str) -> Result<Vec<Definition>> {
        self.run(|tx| property_rules::rule_fields(tx, item_type, self.integration))
    }

    /// CU2 (CR25): each measured rule field's default unit (key → unit) for `item_type`.
    pub fn default_units(
        &self,
        item_type: &str,
    ) -> Result<std::collections::BTreeMap<String, String>> {
        self.run(|tx| {
            let mut out = std::collections::BTreeMap::new();
            for definition in property_rules::rule_fields(tx, item_type, self.integration)? {
                if let Some(unit) = property_rules::default_unit(tx, item_type, &definition)? {
                    out.insert(definition.key, unit);
                }
            }
            Ok(out)
        })
    }

    /// NC5 (CR19): the keys of `rule_fields`, in their order, whose field compares as a number (what
    /// the editor offers; never what holds).
    pub fn numeric_keys(&self, item_type: &str) -> Result<Vec<String>> {
        self.run(|tx| property_rules::numeric_keys(tx, item_type, self.integration))
    }

    /// CR9 RE2: the condition keys of the type's rules, distinct, in rule order then condition
    /// order (`[]` without a template or rules). The New session dialog reads them (NS).
    pub fn rule_keys(&self, item_type: &str) -> Result<Vec<String>> {
        let Some(template) = self
            .store
            .template_get(&crate::mechanisms::template::type_key(item_type))?
        else {
            return Ok(Vec::new());
        };
        let rules = self.run(|tx| tx.template_rules(template.id))?;
        let mut keys: Vec<String> = Vec::new();
        for condition in rules.iter().flat_map(|r| r.conditions.iter()) {
            if !keys.contains(&condition.key) {
                keys.push(condition.key.clone());
            }
        }
        Ok(keys)
    }
}

/// RU2: the `(final_no, container_id)` pairs of a template.
fn slots_of(template: &Template) -> Vec<(i64, i64)> {
    template
        .containers
        .iter()
        .map(|c| (c.final_no, c.id))
        .collect()
}

/// RU3, RU4 on a change of rule: every place row of the session with a slot (Main, Condition and
/// Deleted alike) is remapped by its container (`old` = the slots it was written with) to that
/// container's number in `effective`; a container `effective` lacks gives `NULL`, and a Main photo
/// in it becomes placed by hand. Main positions are re-derived from the slots (P7). No
/// composition, classification or binding is written.
fn remap(
    tx: &mut dyn StoreTx,
    session_id: i64,
    old: &[(i64, i64)],
    effective: &Template,
) -> Result<()> {
    let photos = tx.photos(session_id)?;
    for photo in &photos {
        let Some(mut row) = tx.photo_place_row(photo.id)? else {
            continue;
        };
        let Some(slot) = row.slot else {
            continue;
        };
        let next = old
            .iter()
            .find(|(n, _)| *n == slot)
            .and_then(|(_, id)| effective.containers.iter().find(|c| c.id == *id))
            .map(|c| c.final_no);
        let by_hand = row.place_by_hand
            || (next.is_none()
                && photo.classification == crate::domain::photo::Classification::Main);
        if next == row.slot && by_hand == row.place_by_hand {
            continue;
        }
        row.slot = next;
        row.place_by_hand = by_hand;
        tx.photo_place_put(&row)?;
    }
    crate::services::template_placement::renumber_main_with(tx, session_id)
}

/// RU1–RU5: the effective template of the session's item (`None` when its type has no template):
/// the type's template with the rule `choose` picks from the item's current properties. A change
/// of rule (against the stored `session_template_rules` row; no row = none) remaps the session's
/// slots by container (RU3, RU4), stores the rule with the new slots and logs `template.rule`
/// (RU5, after the commit); the same rule with other slots (a template or rule edit) only stores
/// the new slots (10G §7: editing a template moves no placed photo). Runs inside the caller's
/// transaction.
pub(crate) fn settle(tx: &mut dyn StoreTx, session_id: i64) -> Result<Option<Template>> {
    let Some(base) = tx.template_for_session(session_id)? else {
        return Ok(None);
    };
    let rules = tx.template_rules(base.id)?;
    let chosen = match tx.session(session_id)?.item_id {
        Some(item_id) if !rules.is_empty() => {
            let mut integrations: Vec<&str> = rules
                .iter()
                .flat_map(|r| r.conditions.iter().map(|c| c.integration.as_str()))
                .collect();
            integrations.sort_unstable();
            integrations.dedup();
            let props = property_rules::properties(tx, item_id, &integrations)?;
            let candidates: Vec<&[Condition]> =
                rules.iter().map(|r| r.conditions.as_slice()).collect();
            crate::mechanisms::property_rules::choose(&candidates, &props).map(|i| &rules[i])
        }
        _ => None,
    };
    let effective = effective(&base, chosen);
    let slots = slots_of(&effective);
    let stored = tx.session_rule(session_id)?;
    let chosen_id = chosen.map(|r| r.id);
    let stored_id = stored.as_ref().and_then(|row| row.rule_id);
    if chosen_id != stored_id {
        let old = stored
            .as_ref()
            .map_or_else(|| slots_of(&base), |row| row.slots.clone());
        remap(tx, session_id, &old, &effective)?;
        tx.session_rule_put(&crate::domain::template::SessionRule {
            session_id,
            rule_id: chosen_id,
            slots,
        })?;
        // CR10 RU5 (amended): logged once the change is committed; a rolled-back caller logs
        // nothing and the next read logs the change.
        let rule = chosen_id.map_or_else(|| "none".to_owned(), |id| id.to_string());
        let reason = if stored.is_none() { "first" } else { "changed" };
        tx.after_commit(Box::new(move || {
            tracing::info!(
                target: "psm::templates",
                "template.rule session={session_id} rule={rule} reason={reason}"
            );
        }));
    } else if let Some(row) = stored
        && row.slots != slots
    {
        tx.session_rule_put(&crate::domain::template::SessionRule { slots, ..row })?;
    }
    Ok(Some(effective))
}
