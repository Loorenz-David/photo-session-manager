//! The stages of one run (08A §5, MC-A7). Each stage is made of units; a unit's provider calls go
//! through the gateway, and when its last call returns one transaction commits its output, its
//! steps and the run's stage reached (MC-A7 commit rule). A committed unit never runs again, so
//! `execute` resumes at the first uncommitted unit.

use psm_core::{
    Result,
    domain::{
        attribute::{AttributeGroup, Definition},
        photo::Classification,
    },
    ports::store::StoreTx,
};
use serde_json::{Map, Value as Json, json};

use crate::{
    config::ResearchConfig,
    domain::{FieldClass, RunState, RunTrigger, Stage, StepKind},
    gateway::{Answer, CallRequest, GatewayOutcome, PHOTO_REMOVED},
    images::{ResearchImage, eligible, source},
    ports::ModelRequest,
    rules::{
        confidence::field_class,
        fingerprint::fingerprint,
        mentions::{MENTION_RULE, map_mentions, token},
        photo_plan::{PhotoCandidate, PhotoPlan, Role, look_at},
        sites::{Candidate, page_identity, reading_order, site_of},
        value_map::{Mapped, Stated, map_output, same_statement},
        write_table::never_written,
    },
    service::{FormSnapshot, ResearchService},
    store::{self, NewStep, OutputRow},
};

/// How `execute` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecuteOutcome {
    Finished,
    StoppedAtCap,
    Failed,
    /// A call could not leave (offline): the run stays `running`; the job tries again.
    HoldOffline,
    /// The run is not `running` (nothing was done).
    NotRunning,
}

/// The instructions each stage sends (ours; versioned by `INSTRUCTIONS_VERSION`).
const OBSERVE: &str = "The photos show one piece. Each photo is listed in `photos`, in the order \
    the images are given, with its label (its number on the item's form, such as \"2\" or \"C1\") \
    and its role. The wide photo says what the piece is and how many there are; read wood, \
    material, colour and surface from the closer photos. Give one answer per listed field, from \
    the photo that shows it best, with the field's own choice string when one names the same \
    thing, and mark it sure or unsure; in its `photos`, give the labels of the photos that show \
    it. In `marking_photos`, give the labels of the photos that show a label, stamp or marking. \
    Also write `note`: short factual observations of what the piece is, its form, construction, \
    materials and visible details, each tagged with the keys from `note_fields` it bears on \
    (none when it bears on no field).";
/// The unit key of the one stage 1 unit.
pub const OBSERVE_UNIT: &str = "photos";
const READ: &str = "For each listed field, quote what this listing page states and give the value \
    in the field's terms, or null when it names nothing the field allows. Also say whether the \
    page lists the same kind of piece as `piece`: answer false only when it clearly lists another \
    kind, null when you cannot tell; and name the kind of piece the page lists.";
const COMPARE: &str = "Compare the piece in the photo with the listing's images: match, similar \
    or different, with the features compared.";
const LABELS: &str = "Transcribe the label, stamp or marking and give, per listed field, what it \
    states.";
const CONDITION: &str = "For each listed condition field, read the wear the condition photos show. \
    Each photo is listed in `photos`, in the order the images are given, with its label (such as \
    \"C1\"). Mark each read sure or unsure, and in its `photos` give the labels of the photos that \
    show it. Also write `note`: per photo, named in `photo` by its label, the wear it shows and \
    where, tagged with the condition keys from `note_fields` it bears on.";
pub(crate) const DECIDE: &str = "Write one short paragraph per decided field explaining the \
    decision from the evidence given. `evidence` says where the value comes from. A value whose \
    evidence is `photos` or `label_photo` was read from those photos: say so, and treat `sources` \
    only as agreeing listings; never say such a value was found on the web or in the listings.";

/// A committed unit's output and fingerprint.
#[derive(Debug, Clone)]
pub(crate) struct Committed {
    pub stage: Stage,
    pub output: Json,
    pub fingerprint: String,
}

/// What a unit's work produced.
pub(crate) enum Work {
    Commit {
        output: Json,
        steps: Vec<NewStep>,
    },
    /// Stop rule: skip the remaining reading units.
    Skip,
    Halt(ExecuteOutcome),
}

pub(crate) enum Flow {
    Done(Committed),
    Skip,
    Halt(ExecuteOutcome),
}

/// The answer to one provider call, as a unit sees it.
pub(crate) enum Asked {
    Answer(Answer),
    NotDetermined(String),
    Work(Work),
}

/// One run being executed.
pub(crate) struct Ctx<'a> {
    pub svc: &'a ResearchService,
    /// The latest earlier run of the session (the source of reuse, MC-A7).
    pub earlier_run: Option<i64>,
    pub run: store::RunRow,
    pub config: ResearchConfig,
    pub form: FormSnapshot,
    /// PN1: `(photo id, label)` of every photo of the session when the run's work started (PM2).
    pub labels: Vec<(i64, String)>,
}

/// PN1 labels of the session's photos now (`psm_core::mechanisms::photo_numbers::form_labels`).
pub(crate) fn session_labels(svc: &ResearchService, session_id: i64) -> Result<Vec<(i64, String)>> {
    let photos = svc.store.research_transaction(|tx| tx.photos(session_id))?;
    Ok(psm_core::mechanisms::photo_numbers::form_labels(&photos))
}

impl Ctx<'_> {
    /// The PN1 label of `photo_id` at the run's start, if it had one.
    pub(crate) fn label_of(&self, photo_id: i64) -> Option<&str> {
        self.labels
            .iter()
            .find(|(id, _)| *id == photo_id)
            .map(|(_, label)| label.as_str())
    }

    /// PM2: the `label → photo id` table of a call that may name any photo of the session (Decide,
    /// the writer).
    pub(crate) fn session_table(&self) -> Vec<(String, i64)> {
        self.labels
            .iter()
            .map(|(id, label)| (label.clone(), *id))
            .collect()
    }

    /// PM2: the `label → photo id` table of a call that lists `photo_ids`.
    pub(crate) fn table_of(&self, photo_ids: &[i64]) -> Vec<(String, i64)> {
        photo_ids
            .iter()
            .filter_map(|id| self.label_of(*id).map(|label| (label.to_owned(), *id)))
            .collect()
    }
}

/// A stage's instructions with the mention rule (PM2).
pub(crate) fn with_mention_rule(instructions: &str) -> String {
    format!("{instructions} {MENTION_RULE}")
}

/// PM3: the note texts of a stage 1 or stage 6 reply with each `[photo <label>]` made a token.
fn map_note(note: Json, table: &[(String, i64)]) -> Json {
    match note {
        Json::Array(entries) => Json::Array(
            entries
                .into_iter()
                .map(|mut entry| {
                    if let Some(text) = entry["text"].as_str() {
                        entry["text"] = json!(map_mentions(text, table));
                    }
                    entry
                })
                .collect(),
        ),
        other => other,
    }
}

/// The summary of a `read` step whose page could not be read (MC-A3); `StepView::unread` says it.
pub const UNREAD: &str = "could not be read";

pub(crate) fn step(stage: Stage, kind: StepKind, summary: impl Into<String>) -> NewStep {
    NewStep {
        stage: stage.as_str().to_owned(),
        kind,
        summary: summary.into(),
        detail: String::new(),
        source_url: None,
        source_title: None,
        photo_ids: Vec::new(),
        field_keys: Vec::new(),
    }
}

/// A field as a request describes it.
pub(crate) fn descriptor(definition: &Definition) -> Json {
    let mut descriptor = json!({
        "key": definition.key,
        "label": definition.label,
        "core_type": definition.core_type,
        "choices": definition.choices,
        "description": definition.description,
    });
    // CR34 LC9 (b): only a guide length gains the mark, so other descriptors stay as before.
    if definition.is_length_cm() {
        descriptor["length_cm"] = Json::Bool(true);
    }
    descriptor
}

/// The layout fields of one class, in layout order.
pub(crate) fn fields_of(ctx: &Ctx<'_>, classes: &[FieldClass]) -> Vec<Definition> {
    fields_in(&ctx.config, &ctx.form, classes)
}

/// The layout fields of `form` of one class under `config`, in layout order.
pub(crate) fn fields_in(
    config: &ResearchConfig,
    form: &FormSnapshot,
    classes: &[FieldClass],
) -> Vec<Definition> {
    form.fields
        .iter()
        .filter(|f| classes.contains(&class_in(config, &f.definition, f.step)))
        .map(|f| f.definition.clone())
        .collect()
}

pub(crate) fn class_of(ctx: &Ctx<'_>, definition: &Definition, step: AttributeGroup) -> FieldClass {
    class_in(&ctx.config, definition, step)
}

fn class_in(config: &ResearchConfig, definition: &Definition, step: AttributeGroup) -> FieldClass {
    field_class(
        definition,
        never_written(definition, Some(step)),
        &config.attribution_keys,
        &config.fill_keys,
        &config.detailed_condition.key,
    )
}

/// The MC-A7 identity of the one stage 1 unit over `plan` (W1·WC1.7 rebuilds it to compare).
pub(crate) fn observe_identity(config: &ResearchConfig, plan: &PhotoPlan) -> Json {
    let settings = config.stage(Stage::Observe);
    json!({
        "photos": plan
            .chosen
            .iter()
            .map(|c| json!([c.id, c.revision, c.role.as_str()]))
            .collect::<Vec<_>>(),
        "long_edge": settings.image_long_edge,
        "model": settings.model,
        "effort": settings.effort,
        "instructions_version": config.instructions_version,
        "language": config.language,
    })
}

/// The MC-A7 identity of the stage 6 unit over the Condition photos `(id, revision)` and the
/// Condition fields `keys` (W1·WC1.7 rebuilds it to compare).
pub(crate) fn condition_identity(photos: &[(i64, i64)], keys: &[Definition]) -> Json {
    let mut identities = photos.to_vec();
    identities.sort();
    json!({
        "photos": identities.iter().map(|(id, rev)| json!([id, rev])).collect::<Vec<_>>(),
        "definitions": keys.iter().map(descriptor).collect::<Vec<_>>(),
    })
}

/// `{"mapped": v}` or `{"unmapped": name key}`.
pub(crate) fn stated_json(stated: &Stated) -> Json {
    match stated {
        Stated::Mapped(value) => json!({ "mapped": value }),
        Stated::Unmapped(key) => json!({ "unmapped": key }),
    }
}

pub(crate) fn stated_from(json: &Json) -> Option<Stated> {
    if let Some(value) = json.get("mapped") {
        Some(Stated::Mapped(value.clone()))
    } else {
        json.get("unmapped")
            .and_then(Json::as_str)
            .map(|k| Stated::Unmapped(k.to_owned()))
    }
}

/// What one answer states for a key: `{stated, value}` or a list of them. A model value that maps
/// is the statement; otherwise the stated text counts as its own (unmapped) value. Two different
/// values state nothing.
pub(crate) fn statement_of(definition: &Definition, entry: &Json) -> Option<Stated> {
    let entries: Vec<&Json> = match entry {
        Json::Array(items) => items.iter().collect(),
        Json::Null => Vec::new(),
        other => vec![other],
    };
    let mut statements: Vec<Stated> = Vec::new();
    for entry in entries {
        let mapped = entry
            .get("value")
            .filter(|v| !v.is_null())
            .and_then(|v| map_output(definition, v).value().cloned());
        let stated = match mapped {
            Some(value) => Stated::Mapped(value),
            None => match entry.get("stated").and_then(Json::as_str) {
                Some(text) if !text.trim().is_empty() => {
                    Stated::Unmapped(psm_core::mechanisms::name_key::name_key(text))
                }
                _ => continue,
            },
        };
        statements.push(stated);
    }
    let first = statements.first()?.clone();
    statements
        .iter()
        .all(|s| same_statement(definition, &first, s))
        .then_some(first)
}

fn statements(definitions: &[Definition], answer: &Json, field: &str) -> Map<String, Json> {
    let mut out = Map::new();
    for definition in definitions {
        if let Some(stated) = answer
            .get(field)
            .and_then(|m| m.get(&definition.key))
            .and_then(|entry| statement_of(definition, entry))
        {
            out.insert(definition.key.clone(), stated_json(&stated));
        }
    }
    out
}

/// EK1A: the photo id a label the model returned names through the call's table of the photos
/// sent; an item that is not a string, or a string that is not a label of `table`, names none.
pub(crate) fn photo_of_label(item: &Json, table: &[(String, i64)]) -> Option<i64> {
    let label = item.as_str()?;
    table.iter().find(|(l, _)| l == label).map(|(_, id)| *id)
}

/// Photo reads `{key: {value, sure, photo_ids}}`, each value mapped by MC-A2 (a failed mapping is
/// dropped). EK1 (amended): a read's `photos` are PN1 labels, mapped to photo ids through the
/// call's table of the photos sent (EK1A); anything else names no photo, a repeat counts once.
fn reads(definitions: &[Definition], answer: &Json, table: &[(String, i64)]) -> Map<String, Json> {
    let mut out = Map::new();
    for definition in definitions {
        let Some(entry) = answer.get("reads").and_then(|m| m.get(&definition.key)) else {
            continue;
        };
        if let Mapped::Value { value, .. } =
            map_output(definition, entry.get("value").unwrap_or(&Json::Null))
        {
            let sure = entry.get("sure").and_then(Json::as_bool).unwrap_or(false);
            let mut photo_ids: Vec<i64> = Vec::new();
            for item in entry["photos"].as_array().into_iter().flatten() {
                if let Some(id) = photo_of_label(item, table)
                    && !photo_ids.contains(&id)
                {
                    photo_ids.push(id);
                }
            }
            out.insert(
                definition.key.clone(),
                json!({ "value": value, "sure": sure, "photo_ids": photo_ids }),
            );
        }
    }
    out
}

/// The longest observation text kept, in characters (WC1.3).
pub const NOTE_TEXT_MAX: usize = 300;
/// The most observations kept per unit (WC1.3).
pub const NOTE_MAX: usize = 20;

/// The `note_fields` of a request (WC1.1): `{key, label}` of every layout field in `steps`, in
/// layout order.
fn note_fields(ctx: &Ctx<'_>, steps: &[AttributeGroup]) -> Vec<Json> {
    ctx.form
        .fields
        .iter()
        .filter(|f| steps.contains(&f.step))
        .map(|f| json!({ "key": f.definition.key, "label": f.definition.label }))
        .collect()
}

/// The keys of a request's `note_fields`.
fn note_keys(fields: &[Json]) -> Vec<String> {
    fields
        .iter()
        .filter_map(|f| f["key"].as_str().map(str::to_owned))
        .collect()
}

/// The note of a stage 1 or stage 6 reply as it is stored (WC1.3): each text trimmed, blank ones
/// dropped, cut at [`NOTE_TEXT_MAX`] characters; `keys` kept only when in `allowed`, duplicates
/// removed, order kept; at most [`NOTE_MAX`] observations, in reply order. With `sent` (stage 6,
/// the call's table of the photos sent), each observation's `photo` label becomes the `photo_id`
/// it names there (EK1A), null for `""`, a label not in the table or a non-string. A reply without
/// `note` gives `[]`.
pub(crate) fn parse_note(
    answer: &Json,
    allowed: &[String],
    sent: Option<&[(String, i64)]>,
) -> Json {
    let mut out: Vec<Json> = Vec::new();
    for entry in answer["note"].as_array().into_iter().flatten() {
        if out.len() >= NOTE_MAX {
            break;
        }
        let Some(text) = entry["text"].as_str().map(str::trim) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        let text: String = text.chars().take(NOTE_TEXT_MAX).collect();
        let mut keys: Vec<String> = Vec::new();
        for key in entry["keys"].as_array().into_iter().flatten() {
            if let Some(key) = key.as_str()
                && allowed.iter().any(|a| a == key)
                && !keys.iter().any(|k| k == key)
            {
                keys.push(key.to_owned());
            }
        }
        let mut observation = json!({ "text": text, "keys": keys });
        if let Some(sent) = sent {
            observation["photo_id"] = json!(photo_of_label(&entry["photo"], sent));
        }
        out.push(observation);
    }
    Json::Array(out)
}

pub(crate) fn display(value: &Json) -> String {
    match value {
        Json::String(s) => s.clone(),
        Json::Array(items) => items.iter().map(display).collect::<Vec<_>>().join(", "),
        Json::Object(map) if map.contains_key("value") && map.contains_key("unit") => {
            format!("{} {}", display(&map["value"]), display(&map["unit"]))
        }
        other => other.to_string(),
    }
}

impl Ctx<'_> {
    pub(crate) fn model_request(
        &self,
        stage: Stage,
        unit_key: &str,
        instructions: &str,
        input: Json,
        images: Vec<ResearchImage>,
        listing_images: Vec<String>,
    ) -> CallRequest {
        let settings = self.config.stage(stage);
        let mut input = input;
        if let Some(object) = input.as_object_mut() {
            object.insert("language".into(), json!(self.config.language));
        }
        CallRequest::Model(ModelRequest {
            stage,
            unit_key: unit_key.to_owned(),
            model: settings.model,
            effort: settings.effort,
            language: self.config.language.clone(),
            instructions: instructions.to_owned(),
            input,
            images,
            drawings: Vec::new(),
            listing_images,
        })
    }

    /// One call through the gateway, as a unit sees it.
    pub(crate) fn ask(
        &self,
        stage: Stage,
        unit_key: &str,
        request: CallRequest,
    ) -> Result<(Asked, Vec<i64>)> {
        let called = self
            .svc
            .gateway
            .call(self.run.id, stage, unit_key, request)?;
        let asked = match called.outcome {
            GatewayOutcome::Answered(answer) => Asked::Answer(answer),
            GatewayOutcome::NotDetermined(text) => Asked::NotDetermined(text),
            GatewayOutcome::SkipToDecide | GatewayOutcome::EndAtCap => Asked::Work(Work::Skip),
            GatewayOutcome::HoldOffline => Asked::Work(Work::Halt(ExecuteOutcome::HoldOffline)),
            GatewayOutcome::RunFailed { .. } => {
                self.svc.changed(self.run.session_id);
                Asked::Work(Work::Halt(ExecuteOutcome::Failed))
            }
        };
        Ok((asked, called.dropped))
    }

    /// Runs one unit: its committed output if there is one, else its work, committed.
    pub(crate) fn unit(
        &self,
        stage: Stage,
        unit_key: &str,
        identity: Json,
        work: impl FnOnce(&Self) -> Result<Work>,
    ) -> Result<Flow> {
        let fingerprint = fingerprint(stage.number(), &identity)
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        if let Some(row) = self.svc.store.research_transaction(|tx| {
            store::output(tx.conn(), self.run.id, stage.as_str(), unit_key)
        })? {
            return Ok(Flow::Done(Committed {
                stage,
                output: serde_json::from_str(&row.output).unwrap_or(Json::Null),
                fingerprint: row.fingerprint,
            }));
        }
        if let Some(copied) = self.reuse(stage, unit_key, &fingerprint)? {
            return Ok(Flow::Done(copied));
        }
        match work(self)? {
            Work::Commit { output, steps } => {
                self.commit(stage, unit_key, &fingerprint, &output, &steps, None)?;
                Ok(Flow::Done(Committed {
                    stage,
                    output,
                    fingerprint,
                }))
            }
            Work::Skip => Ok(Flow::Skip),
            Work::Halt(outcome) => Ok(Flow::Halt(outcome)),
        }
    }

    /// MC-A7 reuse: in an `auto` or `follow_up` run, a unit whose fingerprint equals a committed
    /// unit's in the latest earlier run of the session is copied (no call, no step), provided
    /// every file its output references is still present. A `manual` run reuses nothing; Decide
    /// always runs, so its writes are applied against the rows of now.
    fn reuse(&self, stage: Stage, unit_key: &str, fingerprint: &str) -> Result<Option<Committed>> {
        if self.run.trigger == crate::domain::RunTrigger::Manual || stage == Stage::Decide {
            return Ok(None);
        }
        let Some(earlier) = self.earlier_run else {
            return Ok(None);
        };
        let found = self.svc.store.research_transaction(|tx| {
            Ok(store::outputs(tx.conn(), earlier)?
                .into_iter()
                .find(|o| o.stage == stage.as_str() && o.fingerprint == fingerprint))
        })?;
        let Some(found) = found else {
            return Ok(None);
        };
        let output: Json = serde_json::from_str(&found.output).unwrap_or(Json::Null);
        // E11: a search that could not be had is tried again, not copied as "no matches".
        if stage == Stage::Find && output["unavailable"].as_bool() == Some(true) {
            return Ok(None);
        }
        // EK1A: a photo look is copied only from a run of the same instructions version (the
        // Condition identity holds none); a snapshot that cannot be read counts as another.
        if matches!(stage, Stage::Observe | Stage::Condition)
            && !self.same_instructions_version(earlier)?
        {
            return Ok(None);
        }
        // W1 (WC1.5): a photo look committed before the note existed carries no `note`; it is
        // looked at again rather than copied, so the session gets its note.
        if matches!(stage, Stage::Observe | Stage::Condition) && output.get("note").is_none() {
            return Ok(None);
        }
        let complete = output["files"]
            .as_array()
            .map(|files| {
                files
                    .iter()
                    .all(|f| f.as_str().is_some_and(|sha| self.svc.files.exists(sha)))
            })
            .unwrap_or(true);
        if !complete {
            return Ok(None);
        }
        self.commit(stage, unit_key, fingerprint, &output, &[], Some(earlier))?;
        Ok(Some(Committed {
            stage,
            output,
            fingerprint: fingerprint.to_owned(),
        }))
    }

    /// EK1A: whether run `earlier`'s settings snapshot has this run's `instructions_version`.
    fn same_instructions_version(&self, earlier: i64) -> Result<bool> {
        let snapshot = self
            .svc
            .store
            .research_transaction(|tx| store::run(tx.conn(), earlier))?
            .and_then(|run| run.settings_snapshot);
        let version = snapshot
            .and_then(|text| serde_json::from_str::<Json>(&text).ok())
            .and_then(|json| json.get("instructions_version").and_then(Json::as_u64));
        Ok(version == Some(u64::from(self.config.instructions_version)))
    }

    /// One transaction: the unit's output, its steps and the stage reached.
    pub(crate) fn commit(
        &self,
        stage: Stage,
        unit_key: &str,
        fingerprint: &str,
        output: &Json,
        steps: &[NewStep],
        reused_from: Option<i64>,
    ) -> Result<()> {
        let now = self.svc.clock.now_ms();
        self.svc.store.research_transaction(|tx| {
            let conn = tx.conn();
            store::insert_output(
                conn,
                &OutputRow {
                    run_id: self.run.id,
                    stage: stage.as_str().to_owned(),
                    unit_key: unit_key.to_owned(),
                    fingerprint: fingerprint.to_owned(),
                    output: output.to_string(),
                    reused_from_run_id: reused_from,
                    committed_at: now,
                },
            )?;
            for step in steps {
                store::insert_step(conn, self.run.id, step, now)?;
            }
            store::set_stage_reached(conn, self.run.id, stage.as_str())
        })?;
        self.svc.changed(self.run.session_id);
        Ok(())
    }

    fn render(&self, photo_id: i64, stage: Stage) -> std::result::Result<ResearchImage, String> {
        self.svc
            .images
            .render(
                photo_id,
                self.run.id,
                self.config.stage(stage).image_long_edge,
            )
            .map_err(|e| match e {
                crate::images::NoSource::NotEligible => PHOTO_REMOVED.to_owned(),
                other => other.to_string(),
            })
    }
}

/// An eligible photo with a research source, as stage units see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UsablePhoto {
    pub id: i64,
    pub classification: Classification,
    pub position: Option<i64>,
    pub revision: i64,
}

/// The run's session photos that are eligible and have a source, main first by position.
pub(crate) fn usable_photos(
    svc: &ResearchService,
    run: &store::RunRow,
) -> Result<Vec<UsablePhoto>> {
    let mut photos = svc.store.research_transaction(|tx| {
        let mut out = Vec::new();
        for photo in tx.photos(run.session_id)? {
            if !eligible(tx, run, photo.id)? || source(tx, photo.id)?.is_none() {
                continue;
            }
            out.push(UsablePhoto {
                id: photo.id,
                classification: photo.classification,
                position: photo.position,
                revision: tx.composition(photo.id)?.revision,
            });
        }
        Ok(out)
    })?;
    photos.sort_by_key(|p| {
        (
            p.classification != Classification::Main,
            p.position.unwrap_or(i64::MAX),
            p.id,
        )
    });
    Ok(photos)
}

pub(crate) fn execute(svc: &ResearchService, run_id: i64) -> Result<ExecuteOutcome> {
    let Some(run) = svc
        .store
        .research_transaction(|tx| store::run(tx.conn(), run_id))?
    else {
        return Ok(ExecuteOutcome::NotRunning);
    };
    if run.state != RunState::Running {
        return Ok(ExecuteOutcome::NotRunning);
    }
    svc.gateway.close_open_calls(run.id)?;
    // ID2 (DI5.4): an illustrate run has its own units.
    if run.trigger == RunTrigger::Illustrate {
        return crate::illustrator::run::execute(svc, run);
    }
    // W2: a writer run has one call (two with a rewrite) and reuses nothing.
    let photo_labels = session_labels(svc, run.session_id)?;
    if run.trigger == RunTrigger::Write {
        let ctx = Ctx {
            earlier_run: None,
            labels: photo_labels,
            config: ResearchConfig::from_snapshot(run.settings_snapshot.as_deref())?,
            form: FormSnapshot::from_text(run.form_snapshot.as_deref())?,
            svc,
            run,
        };
        return crate::writer::run::execute(&ctx);
    }
    // MC-A7 reuse source: the latest earlier research run (WC1.9: look and writer runs left
    // out); a look run reuses from the latest earlier run that looks at photos (WC1.8).
    let look = run.trigger == RunTrigger::Look;
    let earlier_run = svc.store.research_transaction(|tx| {
        let runs = if look {
            store::all_runs(tx.conn(), Some(run.session_id))?
                .into_iter()
                .filter(|r| r.trigger.looks_at_photos())
                .collect()
        } else {
            store::runs(tx.conn(), Some(run.session_id))?
        };
        Ok(runs
            .into_iter()
            .filter(|r| r.id < run.id)
            .map(|r| r.id)
            .max())
    })?;
    let ctx = Ctx {
        earlier_run,
        labels: photo_labels,
        config: ResearchConfig::from_snapshot(run.settings_snapshot.as_deref())?,
        form: FormSnapshot::from_text(run.form_snapshot.as_deref())?,
        svc,
        run,
    };
    if look {
        return look_again(&ctx);
    }
    if let Some(done) = crate::decide::committed(&ctx)? {
        return crate::decide::finish(&ctx, done);
    }
    let photos = usable_photos(svc, &ctx.run)?;
    let mut stopped = false;
    let mut used: Vec<Committed> = Vec::new();
    macro_rules! flow {
        ($flow:expr) => {
            match $flow {
                Flow::Done(committed) => Some(committed),
                Flow::Skip => {
                    stopped = true;
                    None
                }
                Flow::Halt(outcome) => return Ok(outcome),
            }
        };
    }
    // Stage 1: one unit over the chosen photos (none: no unit).
    let plan = photo_plan(&photos, ctx.config.observe_max_photos);
    let mut observed: Option<Committed> = None;
    if !plan.chosen.is_empty() {
        observed = flow!(observe(&ctx, &plan)?);
    }
    used.extend(observed.iter().cloned());
    // Stage 2: the cover (main position 1).
    let cover = photos
        .iter()
        .find(|p| p.classification == Classification::Main)
        .cloned();
    // E12: with the web search off there is no search, so no page to read or compare.
    let mut found: Option<Committed> = None;
    if !stopped
        && ctx.config.web_search
        && let Some(cover) = &cover
    {
        found = flow!(find(&ctx, cover)?);
    }
    used.extend(found.iter().cloned());
    // Stage 3: pages in reading order until `max_pages` are obtained.
    let mut pages: Vec<Committed> = Vec::new();
    if !stopped && let Some(found) = &found {
        let candidates: Vec<Candidate> = found.output["candidates"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|c| {
                Some(Candidate {
                    url: c.get("url")?.as_str()?.to_owned(),
                    rank: u32::try_from(c.get("rank")?.as_u64()?).ok()?,
                })
            })
            .collect();
        let trusted = crate::rules::sites::TrustedSites::new(ctx.config.trusted_sites.clone());
        let order = reading_order(
            &candidates,
            &ctx.config.shop_hosts,
            &trusted,
            &ctx.config.own_listing(),
        );
        let mut obtained = 0;
        // A9: hosts that refused automated reading in this run; their later pages are skipped.
        let mut blocked = std::collections::HashSet::new();
        for page in &order.pages {
            if obtained >= ctx.config.max_pages {
                break;
            }
            match flow!(read(&ctx, &page.url, &page.identity, &blocked)?) {
                Some(c) => {
                    if c.output["obtained"].as_bool() == Some(true) {
                        obtained += 1;
                    }
                    if c.output["blocked"].as_bool() == Some(true)
                        && let Some(host) = crate::rules::sites::host(&page.url)
                    {
                        blocked.insert(host);
                    }
                    pages.push(c);
                }
                None => break,
            }
        }
    }
    used.extend(pages.iter().cloned());
    // Stage 4: one unit per obtained page with images whose read did not say it lists another
    // kind of piece (R12·U3; no answer counts as the same kind).
    if !stopped && let Some(cover) = &cover {
        for page in pages.iter().filter(|p| {
            p.output["obtained"].as_bool() == Some(true)
                && p.output["images"].as_array().is_some_and(|i| !i.is_empty())
                && !another_kind(&p.output)
        }) {
            match flow!(compare(&ctx, cover, page)?) {
                Some(c) => used.push(c),
                None => break,
            }
        }
    }
    // Stage 5: one unit per photo the observe output lists as showing a marking.
    if !stopped && let Some(observe) = &observed {
        let marked: Vec<i64> = observe.output["marking_photo_ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_i64)
            .collect();
        for id in marked {
            let Some(photo) = photos.iter().find(|p| p.id == id) else {
                continue;
            };
            match flow!(labels(&ctx, photo)?) {
                Some(c) => used.push(c),
                None => break,
            }
        }
    }
    // Stage 6: one unit over the condition photos (none: no call).
    let condition_photos: Vec<&UsablePhoto> = photos
        .iter()
        .filter(|p| p.classification == Classification::Condition)
        .collect();
    if !stopped
        && !condition_photos.is_empty()
        && !fields_of(&ctx, &[FieldClass::Condition]).is_empty()
        && let Some(c) = flow!(condition(&ctx, &condition_photos)?)
    {
        used.push(c);
    }
    // Stage 7.
    crate::decide::decide(&ctx, &used, stopped)
}

/// W1 (WC1.8): a look run: stage 1 over the current photo plan, and stage 6 when usable
/// Condition photos exist and a Condition field is chosen; nothing else (no stage 2–5 or 7, no
/// attribute write). Ends `finished` (`stopped_at_cap` when the cost stop rule ended it).
fn look_again(ctx: &Ctx<'_>) -> Result<ExecuteOutcome> {
    let photos = usable_photos(ctx.svc, &ctx.run)?;
    let mut stopped = false;
    let plan = photo_plan(&photos, ctx.config.observe_max_photos);
    if !plan.chosen.is_empty() {
        match observe(ctx, &plan)? {
            Flow::Done(_) => {}
            Flow::Skip => stopped = true,
            Flow::Halt(outcome) => return Ok(outcome),
        }
    }
    let condition_photos: Vec<&UsablePhoto> = photos
        .iter()
        .filter(|p| p.classification == Classification::Condition)
        .collect();
    if !stopped
        && !condition_photos.is_empty()
        && !fields_of(ctx, &[FieldClass::Condition]).is_empty()
    {
        match condition(ctx, &condition_photos)? {
            Flow::Done(_) => {}
            Flow::Skip => stopped = true,
            Flow::Halt(outcome) => return Ok(outcome),
        }
    }
    if stopped {
        crate::decide::end(ctx, RunState::StoppedAtCap)?;
        Ok(ExecuteOutcome::StoppedAtCap)
    } else {
        crate::decide::end(ctx, RunState::Finished)?;
        Ok(ExecuteOutcome::Finished)
    }
}

/// The photos stage 1 looks at (`rules::photo_plan::look_at`) out of the run's usable photos.
pub(crate) fn photo_plan(photos: &[UsablePhoto], limit: u32) -> PhotoPlan {
    let candidates: Vec<PhotoCandidate> = photos
        .iter()
        .map(|p| PhotoCandidate {
            id: p.id,
            classification: p.classification,
            position: p.position,
            revision: p.revision,
        })
        .collect();
    look_at(
        &candidates,
        usize::try_from(limit.max(1)).unwrap_or(usize::MAX),
    )
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// Stage 1: one call over the chosen photos, in order, each named by its PN1 label and role (EK1A).
/// Every photo number the reply returns (a read's `photos`, `marking_photos`) and every
/// `[photo <label>]` of its note is mapped through the table of the photos **sent** (MC-A5: a
/// photo removed since is left out of the call, so its label names nothing).
fn observe(ctx: &Ctx<'_>, plan: &PhotoPlan) -> Result<Flow> {
    let stage = Stage::Observe;
    let identity = observe_identity(&ctx.config, plan);
    let visible = fields_of(ctx, &[FieldClass::Visible]);
    let note_fields = note_fields(ctx, &[AttributeGroup::Details, AttributeGroup::Condition]);
    let note_keys = note_keys(&note_fields);
    ctx.unit(stage, OBSERVE_UNIT, identity, |ctx| {
        let mut rendered: Vec<(ResearchImage, Role)> = Vec::new();
        let mut not_rendered: Vec<String> = Vec::new();
        for chosen in &plan.chosen {
            match ctx.render(chosen.id, stage) {
                Ok(image) => rendered.push((image, chosen.role)),
                Err(why) => not_rendered.push(format!("{}: {why}", token(chosen.id))),
            }
        }
        let left_out = (plan.left_out > 0).then(|| {
            format!(
                "{} not looked at (the limit is {})",
                plural(plan.left_out, "photo was", "photos were"),
                ctx.config.observe_max_photos
            )
        });
        let not_determined = |text: String, photo_ids: Vec<i64>| {
            let mut looked = step(stage, StepKind::Looked, "Could not read the photos");
            looked.photo_ids = photo_ids;
            looked.detail = std::iter::once(text.clone())
                .chain(left_out.clone())
                .collect::<Vec<_>>()
                .join("\n");
            Work::Commit {
                output: json!({
                    "photos": [],
                    "reads": {},
                    "marking_photo_ids": [],
                    "note": [],
                    "not_determined": text,
                    "files": [],
                }),
                steps: vec![looked],
            }
        };
        if rendered.is_empty() {
            let ids = plan.chosen.iter().map(|c| c.id).collect();
            return Ok(not_determined(not_rendered.join("\n"), ids));
        }
        let input_photos: Vec<Json> = rendered
            .iter()
            .map(|(image, role)| {
                json!({
                    "role": role.as_str(),
                    "label": ctx.label_of(image.photo_id()),
                })
            })
            .collect();
        let request = ctx.model_request(
            stage,
            OBSERVE_UNIT,
            &with_mention_rule(OBSERVE),
            json!({
                "photos": input_photos,
                "fields": visible.iter().map(descriptor).collect::<Vec<_>>(),
                "note_fields": note_fields,
            }),
            rendered.iter().map(|(image, _)| image.clone()).collect(),
            Vec::new(),
        );
        let (asked, dropped) = ctx.ask(stage, OBSERVE_UNIT, request)?;
        let sent: Vec<&ResearchImage> = rendered
            .iter()
            .map(|(image, _)| image)
            .filter(|image| !dropped.contains(&image.photo_id()))
            .collect();
        let sent_ids: Vec<i64> = sent.iter().map(|i| i.photo_id()).collect();
        let table = ctx.table_of(&sent_ids);
        let output = match asked {
            Asked::Answer(Answer::Model(reply)) => reply.output,
            Asked::Answer(_) => Json::Null,
            Asked::NotDetermined(text) => return Ok(not_determined(text, sent_ids)),
            Asked::Work(work) => return Ok(work),
        };
        let reads = reads(&visible, &output, &table);
        let note = map_note(parse_note(&output, &note_keys, None), &table);
        let mut marking: Vec<i64> = Vec::new();
        let mut ignored: Vec<String> = Vec::new();
        for item in output["marking_photos"].as_array().into_iter().flatten() {
            match photo_of_label(item, &table) {
                Some(id) if !marking.contains(&id) => marking.push(id),
                Some(_) => {}
                None => ignored.push(match item.as_str() {
                    Some(label) => label.to_owned(),
                    None => item.to_string(),
                }),
            }
        }
        let mut looked = step(
            stage,
            StepKind::Looked,
            format!("Looked at {}", plural(sent_ids.len(), "photo", "photos")),
        );
        looked.photo_ids = sent_ids.clone();
        looked.field_keys = reads.keys().cloned().collect();
        let mut detail: Vec<String> = reads
            .iter()
            .map(|(k, v)| format!("{k}: {}", display(&v["value"])))
            .collect();
        detail.extend(left_out);
        detail.extend(not_rendered);
        detail.extend(
            dropped
                .iter()
                .map(|id| format!("{}: {PHOTO_REMOVED}", token(*id))),
        );
        if !ignored.is_empty() {
            detail.push(format!(
                "marking label {} ignored: not among the photos sent",
                ignored.join(", ")
            ));
        }
        looked.detail = detail.join("\n");
        let files: Vec<&str> = sent.iter().map(|i| i.sha256()).collect();
        Ok(Work::Commit {
            output: json!({
                "photos": sent_ids,
                "reads": reads,
                "marking_photo_ids": marking,
                "note": note,
                "files": files,
            }),
            steps: vec![looked],
        })
    })
}

fn find(ctx: &Ctx<'_>, cover: &UsablePhoto) -> Result<Flow> {
    let stage = Stage::Find;
    let provider = ctx
        .svc
        .providers
        .search
        .as_ref()
        .map(|p| p.id())
        .unwrap_or_default();
    let identity = json!({
        "cover_photo_id": cover.id,
        "composition_rev": cover.revision,
        "provider": provider,
    });
    ctx.unit(stage, "cover", identity, |ctx| {
        let mut searched = step(stage, StepKind::Searched, "Searched for matching pages");
        searched.photo_ids = vec![cover.id];
        let image = match ctx.render(cover.id, stage) {
            Ok(image) => image,
            Err(why) => {
                searched.detail = why;
                return Ok(Work::Commit {
                    output: json!({"cover": cover.id, "candidates": [], "files": []}),
                    steps: vec![searched],
                });
            }
        };
        let (asked, _) = ctx.ask(stage, "cover", CallRequest::Search(image.clone()))?;
        let mut unavailable = false;
        let candidates = match asked {
            Asked::Answer(Answer::Search(reply)) => reply.candidates,
            Asked::Answer(_) => Vec::new(),
            Asked::NotDetermined(text) => {
                unavailable = true;
                searched.detail = text;
                Vec::new()
            }
            Asked::Work(work) => return Ok(work),
        };
        searched.summary = if unavailable {
            SEARCH_UNAVAILABLE.to_owned()
        } else {
            format!("Found {} candidate pages", candidates.len())
        };
        let mut steps = vec![searched];
        let trusted = crate::rules::sites::TrustedSites::new(ctx.config.trusted_sites.clone());
        let order = reading_order(
            &candidates
                .iter()
                .map(|c| Candidate {
                    url: c.url.clone(),
                    rank: c.rank,
                })
                .collect::<Vec<_>>(),
            &ctx.config.shop_hosts,
            &trusted,
            &ctx.config.own_listing(),
        );
        for own in &order.own_listing {
            let mut own_step = step(Stage::Read, StepKind::Read, "this item's own listing");
            own_step.source_url = Some(own.url.clone());
            steps.push(own_step);
        }
        Ok(Work::Commit {
            output: json!({
                "cover": cover.id,
                "composition_rev": cover.revision,
                "image": image.sha256(),
                "candidates": candidates,
                "unavailable": unavailable,
                "files": [image.sha256()],
            }),
            steps,
        })
    })
}

/// E11: the find step's summary when the visual search could not be had; the run goes on.
pub const SEARCH_UNAVAILABLE: &str = "Search not available: went on with the photos only";

/// The Read output says the page lists another kind of piece (`same_kind` answered `false`).
fn another_kind(read: &Json) -> bool {
    read["same_kind"].as_bool() == Some(false)
}

/// The site a step names: the host without a leading `www.`.
fn site_name(url: &str) -> String {
    let host = crate::rules::sites::host(url).unwrap_or_else(|| url.to_owned());
    host.strip_prefix("www.").unwrap_or(&host).to_owned()
}

fn read(
    ctx: &Ctx<'_>,
    url: &str,
    identity_u: &str,
    blocked: &std::collections::HashSet<String>,
) -> Result<Flow> {
    let stage = Stage::Read;
    // A9: a site that refused automated reading earlier in this run is not asked again. The skip
    // is a unit of its own identity, so a later run never reuses it in place of a read.
    if crate::rules::sites::host(url).is_some_and(|host| blocked.contains(&host)) {
        let identity = json!({ "page": identity_u, "skipped": "blocked" });
        return ctx.unit(stage, identity_u, identity, |_| {
            let mut skipped = step(stage, StepKind::Read, UNREAD);
            skipped.source_url = Some(url.to_owned());
            skipped.detail = format!("Skipped: {} is blocking automated reading", site_name(url));
            Ok(Work::Commit {
                output: json!({
                    "url": url,
                    "unit": identity_u,
                    "obtained": false,
                    "skipped": "blocked",
                    "statements": {},
                    "images": [],
                    "files": [],
                }),
                steps: vec![skipped],
            })
        });
    }
    let settings = ctx.config.stage(stage);
    let researched = fields_of(
        ctx,
        &[
            FieldClass::Attribution,
            FieldClass::Measured,
            FieldClass::Visible,
        ],
    );
    let route = ctx
        .svc
        .providers
        .reader
        .as_ref()
        .map(|p| p.id())
        .unwrap_or_default();
    // A9: the shop's own product pages are read through its API; the route is part of the
    // identity, so a storefront read of an earlier run (a 429) is not reused in its place.
    let on_shop = ctx.config.shop_hosts.iter().any(|shop| {
        crate::rules::sites::overlaps(shop, &crate::rules::sites::host(url).unwrap_or_default())
    }) && crate::rules::sites::product_handle(url).is_some();
    let route = if on_shop {
        format!("{route}+shop_api")
    } else {
        route
    };
    let identity = json!({
        "page": identity_u,
        "route": route,
        "model": settings.model,
        "effort": settings.effort,
        "instructions_version": ctx.config.instructions_version,
        "keys": researched.iter().map(descriptor).collect::<Vec<_>>(),
        "item_type": ctx.form.item_type,
    });
    ctx.unit(stage, identity_u, identity, |ctx| {
        let mut read_step = step(stage, StepKind::Read, UNREAD);
        read_step.source_url = Some(url.to_owned());
        let unread = |read_step: NewStep| Work::Commit {
            output: json!({
                "url": url,
                "unit": identity_u,
                "obtained": false,
                "statements": {},
                "images": [],
                "files": [],
            }),
            steps: vec![read_step],
        };
        if ctx.svc.providers.reader.is_none() {
            return Ok(unread(read_step));
        }
        let (asked, _) = ctx.ask(
            stage,
            identity_u,
            CallRequest::Read {
                url: url.to_owned(),
            },
        )?;
        let (page, images) = match asked {
            Asked::Answer(Answer::Page {
                reply,
                image_sha256,
            }) => (reply, image_sha256),
            Asked::Answer(_) | Asked::NotDetermined(_) => return Ok(unread(read_step)),
            Asked::Work(work) => return Ok(work),
        };
        if !page.obtained {
            if page.blocked {
                let why = page
                    .note
                    .as_deref()
                    .map(|n| format!(" ({n})"))
                    .unwrap_or_default();
                read_step.detail = format!(
                    "{} is blocking automated reading{why}; its other pages are skipped",
                    site_name(url)
                );
            } else if let Some(note) = &page.note {
                read_step.detail = note.clone();
            }
            return Ok(Work::Commit {
                output: json!({
                    "url": url,
                    "unit": identity_u,
                    "obtained": false,
                    "blocked": page.blocked,
                    "statements": {},
                    "images": [],
                    "files": [],
                }),
                steps: vec![read_step],
            });
        }
        let read_url = page.final_url.clone().unwrap_or_else(|| url.to_owned());
        let trusted = crate::rules::sites::TrustedSites::new(ctx.config.trusted_sites.clone());
        let site = site_of(&read_url, &ctx.config.shop_hosts, &trusted);
        let page_u = page_identity(&read_url).unwrap_or_else(|| identity_u.to_owned());
        let mut input = json!({
            "page": {"url": read_url, "title": page.title, "text": page.text},
            "fields": researched.iter().map(descriptor).collect::<Vec<_>>(),
        });
        if !ctx.form.item_type.trim().is_empty() {
            input["piece"] = json!(ctx.form.item_type);
        }
        let request = ctx.model_request(stage, identity_u, READ, input, Vec::new(), Vec::new());
        let (asked, _) = ctx.ask(stage, identity_u, request)?;
        let (statements, not_determined, same_kind, page_kind) = match asked {
            Asked::Answer(Answer::Model(reply)) => (
                statements(&researched, &reply.output, "keys"),
                None,
                reply.output["same_kind"].as_bool(),
                reply.output["page_kind"]
                    .as_str()
                    .map(str::trim)
                    .filter(|k| !k.is_empty())
                    .map(str::to_owned),
            ),
            Asked::Answer(_) => (Map::new(), None, None, None),
            Asked::NotDetermined(text) => (Map::new(), Some(text), None, None),
            Asked::Work(work) => return Ok(work),
        };
        read_step.summary = if page.title.is_empty() {
            format!("Read {read_url}")
        } else {
            format!("Read {}", page.title)
        };
        read_step.source_url = Some(read_url.clone());
        read_step.source_title = Some(page.title.clone());
        read_step.field_keys = statements.keys().cloned().collect();
        if let Some(text) = &not_determined {
            read_step.detail = text.clone();
        } else if site
            .as_ref()
            .is_some_and(|s| s.class == crate::domain::SiteClass::Shop)
            && statements
                .keys()
                .any(|key| ctx.config.attribution_keys.contains(key))
        {
            read_step.detail =
                "another product of your shop: not used for designer and maker".into();
        }
        if same_kind == Some(false) {
            let kind = page_kind
                .as_deref()
                .map(|k| format!(" ({k})"))
                .unwrap_or_default();
            let line = format!("lists another kind of piece{kind}: not compared");
            read_step.detail = if read_step.detail.is_empty() {
                line
            } else {
                format!("{}\n{line}", read_step.detail)
            };
        }
        Ok(Work::Commit {
            output: json!({
                "url": url,
                "final_url": page.final_url,
                "unit": identity_u,
                "page": page_u,
                "title": page.title,
                "obtained": true,
                "site": site.map(|s| json!({"class": s.class, "identity": s.identity})),
                "statements": statements,
                "same_kind": same_kind,
                "page_kind": page_kind,
                "images": images,
                "not_determined": not_determined,
                "files": images,
            }),
            steps: vec![read_step],
        })
    })
}

fn compare(ctx: &Ctx<'_>, cover: &UsablePhoto, page: &Committed) -> Result<Flow> {
    let stage = Stage::Compare;
    let unit_key = page.output["unit"].as_str().unwrap_or_default().to_owned();
    let images: Vec<String> = page.output["images"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect();
    let identity = json!({
        "page": unit_key,
        "images": images,
        "cover": [cover.id, cover.revision],
    });
    ctx.unit(stage, &unit_key.clone(), identity, |ctx| {
        let title = page.output["title"].as_str().unwrap_or_default().to_owned();
        let mut compared = step(stage, StepKind::Compared, format!("Compared with {title}"));
        compared.photo_ids = vec![cover.id];
        compared.source_url = page.output["final_url"]
            .as_str()
            .or(page.output["url"].as_str())
            .map(str::to_owned);
        compared.source_title = Some(title.clone());
        let image = match ctx.render(cover.id, stage) {
            Ok(image) => image,
            Err(why) => {
                compared.detail = why;
                return Ok(Work::Commit {
                    output: json!({"page": page.output["page"], "unit": unit_key, "verdict": null, "files": []}),
                    steps: vec![compared],
                });
            }
        };
        let request = ctx.model_request(
            stage,
            &unit_key,
            COMPARE,
            json!({ "page": {"url": compared.source_url, "title": title} }),
            vec![image.clone()],
            images.clone(),
        );
        let (asked, _) = ctx.ask(stage, &unit_key, request)?;
        let verdict = match asked {
            Asked::Answer(Answer::Model(reply)) => reply.output["verdict"]
                .as_str()
                .filter(|v| matches!(*v, "match" | "similar" | "different"))
                .map(str::to_owned),
            Asked::Answer(_) => None,
            Asked::NotDetermined(text) => {
                compared.detail = text;
                None
            }
            Asked::Work(work) => return Ok(work),
        };
        compared.summary = match &verdict {
            Some(v) => format!("Compared with {title}: {v}"),
            None => format!("Compared with {title}: not determined"),
        };
        Ok(Work::Commit {
            output: json!({
                "page": page.output["page"],
                "unit": unit_key,
                "verdict": verdict,
                "files": [image.sha256()],
            }),
            steps: vec![compared],
        })
    })
}

fn labels(ctx: &Ctx<'_>, photo: &UsablePhoto) -> Result<Flow> {
    let stage = Stage::Labels;
    let settings = ctx.config.stage(stage);
    let unit_key = format!("photo:{}", photo.id);
    let identity = json!({
        "photo_id": photo.id,
        "composition_rev": photo.revision,
        "model": settings.model,
        "effort": settings.effort,
        "instructions_version": ctx.config.instructions_version,
    });
    let keys = fields_of(ctx, &[FieldClass::Attribution, FieldClass::Visible]);
    ctx.unit(stage, &unit_key, identity, |ctx| {
        let mut looked = step(
            stage,
            StepKind::Looked,
            format!("Read the marking on {}", token(photo.id)),
        );
        looked.photo_ids = vec![photo.id];
        let image = match ctx.render(photo.id, stage) {
            Ok(image) => image,
            Err(why) => {
                looked.detail = why;
                return Ok(Work::Commit {
                    output: json!({"photo_id": photo.id, "statements": {}, "files": []}),
                    steps: vec![looked],
                });
            }
        };
        let table = ctx.table_of(&[photo.id]);
        let request = ctx.model_request(
            stage,
            &unit_key,
            &with_mention_rule(LABELS),
            json!({
                "photos": [{ "label": ctx.label_of(photo.id) }],
                "fields": keys.iter().map(descriptor).collect::<Vec<_>>(),
            }),
            vec![image.clone()],
            Vec::new(),
        );
        let (asked, _) = ctx.ask(stage, &unit_key, request)?;
        let (statements, text) = match asked {
            Asked::Answer(Answer::Model(reply)) => (
                statements(&keys, &reply.output, "labels"),
                map_mentions(reply.output["text"].as_str().unwrap_or_default(), &table),
            ),
            Asked::Answer(_) => (Map::new(), String::new()),
            Asked::NotDetermined(text) => (Map::new(), text),
            Asked::Work(work) => return Ok(work),
        };
        looked.field_keys = statements.keys().cloned().collect();
        looked.detail = text.clone();
        Ok(Work::Commit {
            output: json!({
                "photo_id": photo.id,
                "statements": statements,
                "text": text,
                "files": [image.sha256()],
            }),
            steps: vec![looked],
        })
    })
}

fn condition(ctx: &Ctx<'_>, photos: &[&UsablePhoto]) -> Result<Flow> {
    let stage = Stage::Condition;
    let keys = fields_of(ctx, &[FieldClass::Condition]);
    let identities: Vec<(i64, i64)> = photos.iter().map(|p| (p.id, p.revision)).collect();
    let identity = condition_identity(&identities, &keys);
    let note_fields = note_fields(ctx, &[AttributeGroup::Condition]);
    let note_keys = note_keys(&note_fields);
    ctx.unit(stage, "condition", identity, |ctx| {
        let ids: Vec<i64> = photos.iter().map(|p| p.id).collect();
        let mut looked = step(stage, StepKind::Looked, "Looked at the condition photos");
        looked.photo_ids = ids.clone();
        let mut images = Vec::new();
        for photo in photos {
            if let Ok(image) = ctx.render(photo.id, stage) {
                images.push(image);
            }
        }
        let files: Vec<String> = images.iter().map(|i| i.sha256().to_owned()).collect();
        let attached: Vec<i64> = images.iter().map(ResearchImage::photo_id).collect();
        let input_photos: Vec<Json> = attached
            .iter()
            .map(|id| json!({ "label": ctx.label_of(*id) }))
            .collect();
        let request = ctx.model_request(
            stage,
            "condition",
            &with_mention_rule(CONDITION),
            json!({
                "photos": input_photos,
                "fields": keys.iter().map(descriptor).collect::<Vec<_>>(),
                "note_fields": note_fields,
            }),
            images,
            Vec::new(),
        );
        let (asked, dropped) = ctx.ask(stage, "condition", request)?;
        // EK1A: the call's table is the labels of the photos the model received.
        let sent: Vec<i64> = attached
            .into_iter()
            .filter(|id| !dropped.contains(id))
            .collect();
        let table = ctx.table_of(&sent);
        let (read, note) = match asked {
            Asked::Answer(Answer::Model(reply)) => (
                reads(&keys, &reply.output, &table),
                map_note(parse_note(&reply.output, &note_keys, Some(&table)), &table),
            ),
            Asked::Answer(_) => (Map::new(), json!([])),
            Asked::NotDetermined(text) => {
                looked.detail = text;
                (Map::new(), json!([]))
            }
            Asked::Work(work) => return Ok(work),
        };
        looked.field_keys = read.keys().cloned().collect();
        Ok(Work::Commit {
            output: json!({ "photos": ids, "reads": read, "note": note, "files": files }),
            steps: vec![looked],
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CR34·C26(b)–(c) (LC9 (b)): only a guide length's descriptor gains `length_cm`, and the
    /// request schema answers it as a measurement in mm, cm, m or in.
    #[test]
    fn cr34_c26bc_a_guide_length_is_asked_as_a_measurement() {
        use psm_core::domain::attribute::{AttributeGroup, CoreType};
        let decimal = |key: &str, validations: Json| Definition {
            integration: "shop".into(),
            key: key.into(),
            label: key.into(),
            core_type: CoreType::Decimal,
            choices: vec![],
            validations,
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        };
        let width = decimal("measurements.width", json!({"length_cm": true}));
        let plain = decimal("custom.fx", json!({}));
        let (w, p) = (descriptor(&width), descriptor(&plain));
        assert_eq!((&w["length_cm"], p.get("length_cm")), (&json!(true), None));
        assert_eq!(
            p,
            json!({"key": "custom.fx", "label": "custom.fx", "core_type": "decimal",
                   "choices": [], "description": null})
        );
        let schema = crate::adapters::openai::schema::schema_for(&crate::ports::ModelRequest {
            stage: Stage::Observe,
            unit_key: "observe".into(),
            model: "m".into(),
            effort: "low".into(),
            language: "English".into(),
            instructions: String::new(),
            input: json!({"fields": [w, p]}),
            images: Vec::new(),
            listing_images: Vec::new(),
            drawings: Vec::new(),
        });
        let value = |key: &str| {
            schema["properties"]["reads"]["properties"][key]["properties"]["value"]["anyOf"][0]
                .clone()
        };
        assert_eq!(
            value("measurements.width")["properties"]["unit"]["enum"],
            json!(["mm", "cm", "m", "in"])
        );
        assert_eq!(value("custom.fx"), json!({"type": "number"}));
    }

    /// The note parser's rules in one table (W1·C3(a)–(d), C4(b)–(c) at the function).
    #[test]
    fn w1_parse_note_rules() {
        let allowed = vec!["custom.wood".to_owned()];
        let long = format!("{}ø{}", "a".repeat(299), "b".repeat(50));
        let reply = json!({"note": [
            {"text": "  Frame in teak ", "keys": ["custom.wood", "custom.unknown", "custom.wood"]},
            {"text": "   ", "keys": []},
            {"text": long, "keys": []},
        ]});
        assert_eq!(
            parse_note(&reply, &allowed, None),
            json!([
                {"text": "Frame in teak", "keys": ["custom.wood"]},
                {"text": format!("{}ø", "a".repeat(299)), "keys": []},
            ])
        );
        let many: Vec<Json> = (1..=25)
            .map(|i| json!({"text": format!("o{i}"), "keys": []}))
            .collect();
        let parsed = parse_note(&json!({ "note": many }), &allowed, None);
        let texts: Vec<&str> = parsed
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["text"].as_str().unwrap())
            .collect();
        assert_eq!(texts, (1..=20).map(|i| format!("o{i}")).collect::<Vec<_>>());
        assert_eq!(parse_note(&json!({"reads": {}}), &allowed, None), json!([]));
        let condition = json!({"note": [
            {"photo": "C1", "text": "a", "keys": []},
            {"photo": "C2", "text": "b", "keys": []},
            {"photo": "C7", "text": "c", "keys": []},
            {"photo": 1, "text": "d", "keys": []},
        ]});
        let table = [("C1".to_owned(), 11), ("C2".to_owned(), 33)];
        assert_eq!(
            parse_note(&condition, &allowed, Some(&table)),
            json!([
                {"text": "a", "keys": [], "photo_id": 11},
                {"text": "b", "keys": [], "photo_id": 33},
                {"text": "c", "keys": [], "photo_id": null},
                {"text": "d", "keys": [], "photo_id": null},
            ])
        );
    }
}
