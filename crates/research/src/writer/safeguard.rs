//! W2·U5: the safeguard (`master_plan_writer.md` §5 WC6; book 08C §6; HW3). [`filter`] decides,
//! before anything is stored, which findings and questions of a writer run survive: never one
//! about a key the photographer reviewed, never one already answered or dismissed, never a
//! question about a field the owner already answered about (WR4), never more asks than
//! `max_questions`. UCh (NA): never a question about no field, the item type, a measurement, a
//! research value or a condition field at its shop default.

use std::collections::BTreeMap;

use psm_core::mechanisms::name_key::name_key;
use serde::{Deserialize, Serialize};

use crate::writer::{config::SafeguardModes, note::Decision};

/// The five finding types, in the order of 08C §6's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingType {
    FieldVsPhotos,
    FieldVsField,
    FieldVsListings,
    MissingInText,
    TextVsFacts,
}

impl FindingType {
    pub const ALL: [FindingType; 5] = [
        Self::FieldVsPhotos,
        Self::FieldVsField,
        Self::FieldVsListings,
        Self::MissingInText,
        Self::TextVsFacts,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::FieldVsPhotos => "field_vs_photos",
            Self::FieldVsField => "field_vs_field",
            Self::FieldVsListings => "field_vs_listings",
            Self::MissingInText => "missing_in_text",
            Self::TextVsFacts => "text_vs_facts",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == text)
    }

    /// `field_vs_*`: about fields (the subject is `K`).
    pub fn about_fields(self) -> bool {
        matches!(
            self,
            Self::FieldVsPhotos | Self::FieldVsField | Self::FieldVsListings
        )
    }
}

/// What a finding type does when it fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Off,
    Note,
    Ask,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Note => "note",
            Self::Ask => "ask",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Off, Self::Note, Self::Ask]
            .into_iter()
            .find(|m| m.as_str() == text)
    }

    /// The mode of a type under the settings (a value that is not a mode: the type's default).
    pub fn of(modes: &SafeguardModes, finding_type: FindingType) -> Self {
        modes
            .of(finding_type.as_str())
            .and_then(Self::parse)
            .or_else(|| {
                SafeguardModes::default()
                    .of(finding_type.as_str())
                    .and_then(Self::parse)
            })
            .unwrap_or(Self::Note)
    }
}

/// The life of a stored finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingState {
    Open,
    Answered,
    Dismissed,
    Superseded,
}

impl FindingState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Dismissed => "dismissed",
            Self::Superseded => "superseded",
        }
    }
}

/// A finding (`Some(type)`) or a question (`None`) the run produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub finding_type: Option<FindingType>,
    pub keys: Vec<String>,
    /// The text key a `missing_in_text` or `text_vs_facts` finding is about (`""` otherwise).
    pub text_field: String,
    pub text: String,
}

/// What the filter knows of one key, read in the run's commit transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyState {
    /// WC2 `reviewed` (HW3).
    pub reviewed: bool,
    pub decision: Decision,
}

/// Everything [`filter`] reads besides the candidates.
#[derive(Debug, Clone)]
pub struct FilterInput<'a> {
    pub modes: &'a SafeguardModes,
    /// The item's layout keys.
    pub layout: &'a [String],
    pub states: &'a BTreeMap<String, KeyState>,
    /// The identities of the item's `answered` and `dismissed` findings.
    pub resolved: &'a [String],
    /// WR4 (CR17): the union of the `keys` and `text_field` of the item's `answered` findings and
    /// questions.
    pub answered_keys: &'a [String],
    pub max_questions: u32,
    /// The text keys this run wrote or found unchanged (write outcome `written` / `unchanged`).
    pub written: &'a [String],
    /// NA (UCh): the field keys of the item type's Dimension guide dimensions (empty when the
    /// type has no guide).
    pub measurement_keys: &'a [String],
    /// NA (UCh): the layout keys of the form's Condition step.
    pub condition_keys: &'a [String],
}

/// A finding or question to store, state `open`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Survivor {
    /// `finding` or `question`.
    pub kind: String,
    /// A [`FindingType`] name, or `question`.
    #[serde(rename = "type")]
    pub finding_type: String,
    /// Sorted, deduplicated, layout keys only.
    pub keys: Vec<String>,
    pub text_field: String,
    pub identity: String,
    pub text: String,
    pub mode: Mode,
}

/// The filter's outcome: what to store, and the questions beyond the cap.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filtered {
    pub stored: Vec<Survivor>,
    pub dropped_questions: Vec<String>,
}

/// WC6 identity: `type|<K sorted, comma-joined>|tf`; a question's `question|<K>||<N(text)>`.
pub fn identity(candidate: &Candidate, keys: &[String]) -> String {
    match candidate.finding_type {
        Some(t) => format!("{}|{}|{}", t.as_str(), keys.join(","), candidate.text_field),
        None => format!("question|{}||{}", keys.join(","), name_key(&candidate.text)),
    }
}

/// WC6 items 1–6: deterministic, before storing.
pub fn filter(candidates: &[Candidate], input: &FilterInput<'_>) -> Filtered {
    let state = |key: &str| input.states.get(key).copied();
    let mut seen: Vec<String> = Vec::new();
    let mut kept: Vec<(Option<FindingType>, Mode, Survivor)> = Vec::new();
    for candidate in candidates {
        let mut keys: Vec<String> = candidate
            .keys
            .iter()
            .filter(|k| input.layout.contains(k))
            .cloned()
            .collect();
        keys.sort();
        keys.dedup();
        // 1. A type that is off.
        let mode = match candidate.finding_type {
            Some(t) => Mode::of(input.modes, t),
            None => Mode::Ask,
        };
        if mode == Mode::Off {
            continue;
        }
        // 2. A subject key the photographer reviewed (HW3).
        let subject: Vec<String> = match candidate.finding_type {
            Some(t) if !t.about_fields() => {
                if candidate.text_field.is_empty() {
                    Vec::new()
                } else {
                    vec![candidate.text_field.clone()]
                }
            }
            _ => keys.clone(),
        };
        if subject.iter().any(|k| state(k).is_some_and(|s| s.reviewed)) {
            continue;
        }
        // 2 (amended 2026-11-19, W5·U4). A text finding about a text this run did not write
        // (e.g. the owner's own text) is not raised.
        if candidate.finding_type.is_some_and(|t| !t.about_fields())
            && !candidate.text_field.is_empty()
            && !input.written.contains(&candidate.text_field)
        {
            continue;
        }
        if let Some(t) = candidate.finding_type {
            // 4. A finding about fields names at least one.
            if t.about_fields() && keys.is_empty() {
                continue;
            }
            // 3. Photos are compared only with undecided values.
            if t == FindingType::FieldVsPhotos
                && !keys
                    .iter()
                    .all(|k| state(k).is_some_and(|s| s.decision.is_undecided()))
            {
                continue;
            }
        }
        // 5. Never again once answered or dismissed; once per run.
        let id = identity(candidate, &keys);
        if input.resolved.contains(&id) || seen.contains(&id) {
            continue;
        }
        // 5a (WR4, CR17, 08C §6 (3)). One question per thing: nothing is asked again about a
        // field the owner already answered about.
        if mode == Mode::Ask
            && (keys.iter().any(|k| input.answered_keys.contains(k))
                || (!candidate.text_field.is_empty()
                    && input.answered_keys.contains(&candidate.text_field)))
        {
            continue;
        }
        // NA (UCh, 08C §7A.3): what is never asked. A dropped candidate is not stored and not
        // counted against `max_questions`.
        let question = candidate.finding_type.is_none();
        // N1. A plain question about no field.
        if question && keys.is_empty() && candidate.text_field.is_empty() {
            continue;
        }
        if mode == Mode::Ask {
            // N2. Never ask about measurements.
            if keys.iter().any(|k| input.measurement_keys.contains(k)) {
                continue;
            }
            // N3. Never ask to confirm a research value (a text this run wrote is the writer's
            // own suggestion, not a research value).
            if keys.iter().any(|k| {
                !input.written.contains(k)
                    && state(k).is_some_and(|s| {
                        matches!(s.decision, Decision::Unchecked(_) | Decision::Accepted)
                    })
            }) {
                continue;
            }
        }
        // N4. A condition field at its shop default is the owner's assessment.
        if question
            && keys.iter().any(|k| {
                input.condition_keys.contains(k)
                    && state(k).is_some_and(|s| s.decision == Decision::ShopDefault)
            })
        {
            continue;
        }
        seen.push(id.clone());
        kept.push((
            candidate.finding_type,
            mode,
            Survivor {
                kind: if candidate.finding_type.is_some() {
                    "finding"
                } else {
                    "question"
                }
                .to_owned(),
                finding_type: candidate
                    .finding_type
                    .map_or("question", FindingType::as_str)
                    .to_owned(),
                keys,
                text_field: candidate.text_field.clone(),
                identity: id,
                text: candidate.text.clone(),
                mode,
            },
        ));
    }
    // 6. The cap: asks in type order, then identity, then the questions in reply order.
    let mut asks: Vec<usize> = (0..kept.len())
        .filter(|i| kept[*i].0.is_some() && kept[*i].1 == Mode::Ask)
        .collect();
    asks.sort_by(|a, b| {
        (kept[*a].0, &kept[*a].2.identity).cmp(&(kept[*b].0, &kept[*b].2.identity))
    });
    asks.extend((0..kept.len()).filter(|i| kept[*i].0.is_none()));
    let limit = usize::try_from(input.max_questions).unwrap_or(usize::MAX);
    let mut dropped: Vec<usize> = Vec::new();
    for (n, i) in asks.into_iter().enumerate() {
        if n < limit {
            continue;
        }
        if kept[i].0.is_some() {
            kept[i].2.mode = Mode::Note;
        } else {
            dropped.push(i);
        }
    }
    let mut out = Filtered::default();
    for (i, (_, _, survivor)) in kept.into_iter().enumerate() {
        if dropped.contains(&i) {
            out.dropped_questions.push(survivor.text);
        } else {
            out.stored.push(survivor);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::domain::attribute::AiConfidence;

    const WOOD: &str = "custom.wood";
    const ERA: &str = "custom.era";
    const DESIGNER: &str = "custom.designer";
    const REPORT: &str = "custom.condition_report_description";

    fn layout() -> Vec<String> {
        [WOOD, ERA, DESIGNER, REPORT]
            .iter()
            .map(|k| (*k).to_owned())
            .collect()
    }

    fn finding(t: FindingType, keys: &[&str], text_field: &str) -> Candidate {
        Candidate {
            finding_type: Some(t),
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            text_field: text_field.into(),
            text: format!("{} on {}", t.as_str(), keys.join(",")),
        }
    }

    fn question(keys: &[&str], text: &str) -> Candidate {
        Candidate {
            finding_type: None,
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            text_field: String::new(),
            text: text.into(),
        }
    }

    fn state(reviewed: bool, decision: Decision) -> KeyState {
        KeyState { reviewed, decision }
    }

    fn run(
        candidates: &[Candidate],
        modes: &SafeguardModes,
        states: &[(&str, KeyState)],
        resolved: &[&str],
        max_questions: u32,
    ) -> Filtered {
        let states: BTreeMap<String, KeyState> =
            states.iter().map(|(k, s)| ((*k).to_owned(), *s)).collect();
        let resolved: Vec<String> = resolved.iter().map(|r| (*r).to_owned()).collect();
        filter(
            candidates,
            &FilterInput {
                modes,
                layout: &layout(),
                states: &states,
                resolved: &resolved,
                answered_keys: &[],
                max_questions,
                written: &written(),
                measurement_keys: &[],
                condition_keys: &[],
            },
        )
    }

    /// Every text key these tests' findings name, as written by the run.
    fn written() -> Vec<String> {
        [REPORT, "product.title", "product.description"]
            .iter()
            .map(|k| (*k).to_owned())
            .collect()
    }

    fn kept(filtered: &Filtered) -> Vec<(String, Mode)> {
        filtered
            .stored
            .iter()
            .map(|s| (s.finding_type.clone(), s.mode))
            .collect()
    }

    #[test]
    fn w2_c21a_a_type_that_is_off_is_dropped() {
        let modes = SafeguardModes {
            field_vs_field: "off".into(),
            ..SafeguardModes::default()
        };
        let out = run(
            &[finding(FindingType::FieldVsField, &[ERA, DESIGNER], "")],
            &modes,
            &[],
            &[],
            3,
        );
        assert_eq!(out, Filtered::default());
    }

    #[test]
    fn w5_rule2_a_text_finding_about_a_text_not_written_this_run_is_dropped() {
        let states: BTreeMap<String, KeyState> = BTreeMap::new();
        let candidates = [
            finding(FindingType::TextVsFacts, &[], "product.description"),
            finding(FindingType::TextVsFacts, &[], "product.title"),
        ];
        let written = vec!["product.title".to_owned()];
        let out = filter(
            &candidates,
            &FilterInput {
                modes: &SafeguardModes::default(),
                layout: &layout(),
                states: &states,
                resolved: &[],
                answered_keys: &[],
                max_questions: 3,
                written: &written,
                measurement_keys: &[],
                condition_keys: &[],
            },
        );
        assert_eq!(
            out.stored
                .iter()
                .map(|s| s.text_field.as_str())
                .collect::<Vec<_>>(),
            ["product.title"]
        );
    }

    #[test]
    fn w2_c21b_photos_are_never_set_against_a_decided_value() {
        let candidates = [finding(FindingType::FieldVsPhotos, &[WOOD], "")];
        let modes = SafeguardModes::default();
        let accepted = run(
            &candidates,
            &modes,
            &[(WOOD, state(true, Decision::Accepted))],
            &[],
            3,
        );
        assert_eq!(kept(&accepted), []);
        let typed = run(
            &candidates,
            &modes,
            &[(WOOD, state(false, Decision::Typed))],
            &[],
            3,
        );
        assert_eq!(kept(&typed), [("field_vs_photos".to_owned(), Mode::Ask)]);
        assert_eq!(typed.stored[0].identity, "field_vs_photos|custom.wood|");
    }

    /// The modes with Missing in text set to Ask (the owner's choice; the default is a note
    /// since CR17 WR3), for the rules below that concern asks.
    fn asking() -> SafeguardModes {
        SafeguardModes {
            missing_in_text: "ask".into(),
            ..SafeguardModes::default()
        }
    }

    #[test]
    fn w2_c21c_a_text_the_photographer_accepted_is_not_questioned() {
        let candidates = [finding(FindingType::MissingInText, &[ERA], REPORT)];
        let modes = asking();
        let accepted = run(
            &candidates,
            &modes,
            &[(REPORT, state(true, Decision::Accepted))],
            &[],
            3,
        );
        assert_eq!(kept(&accepted), []);
        let suggested = run(
            &candidates,
            &modes,
            &[(REPORT, state(false, Decision::Unchecked(None)))],
            &[],
            3,
        );
        assert_eq!(
            kept(&suggested),
            [("missing_in_text".to_owned(), Mode::Ask)]
        );
    }

    #[test]
    fn w2_c21d_an_answered_or_dismissed_finding_is_never_raised_again() {
        // `resolved` holds the identities of the item's answered and dismissed rows alike (the
        // query reads both states); here one equal to the candidate's, then the candidate again
        // beside another resolved identity.
        let candidates = [finding(FindingType::FieldVsListings, &[DESIGNER], "")];
        let modes = SafeguardModes::default();
        let answered = run(
            &candidates,
            &modes,
            &[],
            &["field_vs_listings|custom.designer|"],
            3,
        );
        assert_eq!(kept(&answered), []);
        let dismissed = run(
            &candidates,
            &modes,
            &[],
            &[
                "field_vs_field|custom.era|",
                "field_vs_listings|custom.designer|",
            ],
            3,
        );
        assert_eq!(kept(&dismissed), []);
        assert_eq!(run(&candidates, &modes, &[], &[], 3).stored.len(), 1);
    }

    #[test]
    fn w2_c21e_at_most_max_questions_asks_and_questions() {
        let modes = asking();
        let candidates = [
            finding(FindingType::TextVsFacts, &[], "product.title"),
            finding(FindingType::MissingInText, &[WOOD], REPORT),
            finding(FindingType::TextVsFacts, &[], "product.description"),
            finding(FindingType::MissingInText, &[ERA], REPORT),
            question(&[DESIGNER], "Who designed it?"),
            // UCh N1: a question names a field to be asked at all (was `&[]`).
            question(&[WOOD], "Is it a set?"),
        ];
        let out = run(&candidates, &modes, &[], &[], 3);
        let modes_of: Vec<(String, String, Mode)> = out
            .stored
            .iter()
            .map(|s| (s.finding_type.clone(), s.identity.clone(), s.mode))
            .collect();
        assert_eq!(
            modes_of,
            [
                (
                    "text_vs_facts".to_owned(),
                    "text_vs_facts||product.title".to_owned(),
                    Mode::Note
                ),
                (
                    "missing_in_text".to_owned(),
                    format!("missing_in_text|custom.wood|{REPORT}"),
                    Mode::Ask
                ),
                (
                    "text_vs_facts".to_owned(),
                    "text_vs_facts||product.description".to_owned(),
                    Mode::Ask
                ),
                (
                    "missing_in_text".to_owned(),
                    format!("missing_in_text|custom.era|{REPORT}"),
                    Mode::Ask
                ),
            ]
        );
        assert_eq!(out.dropped_questions, ["Who designed it?", "Is it a set?"]);
    }

    #[test]
    fn w2_c21f_a_finding_about_no_layout_field_is_dropped() {
        let out = run(
            &[finding(FindingType::FieldVsField, &["custom.gone"], "")],
            &SafeguardModes::default(),
            &[],
            &[],
            3,
        );
        assert_eq!(out, Filtered::default());
    }

    #[test]
    fn wc6_5_a_questions_identity_holds_its_words() {
        let a = question(&[], "Is it a set?");
        let b = question(&[], "Who made it?");
        assert_eq!(identity(&a, &[]), "question|||is it a set");
        assert_ne!(identity(&a, &[]), identity(&b, &[]));
    }

    #[test]
    fn cr17_c13a_one_question_per_thing() {
        // CR17·C13(a) (WR4): an answered finding on Condition.Upholstery; a new question naming it
        // (with Damage details) is not asked; one about Era is.
        const UPHOLSTERY: &str = "custom.condition_upholstery";
        const DAMAGE_DETAILS: &str = "custom.damage_details";
        let layout: Vec<String> = [UPHOLSTERY, DAMAGE_DETAILS, ERA]
            .iter()
            .map(|k| (*k).to_owned())
            .collect();
        let answered = vec![UPHOLSTERY.to_owned()];
        let states: BTreeMap<String, KeyState> = BTreeMap::new();
        let out = filter(
            &[
                question(&[UPHOLSTERY, DAMAGE_DETAILS], "Is the fabric marked?"),
                question(&[ERA], "Which decade is it from?"),
            ],
            &FilterInput {
                modes: &SafeguardModes::default(),
                layout: &layout,
                states: &states,
                resolved: &[],
                answered_keys: &answered,
                max_questions: 3,
                written: &written(),
                measurement_keys: &[],
                condition_keys: &[],
            },
        );
        assert_eq!(
            out.stored
                .iter()
                .map(|s| (s.kind.as_str(), s.keys.clone()))
                .collect::<Vec<_>>(),
            [("question", vec![ERA.to_owned()])]
        );
        assert!(out.dropped_questions.is_empty());
    }
    // UCh·C7 (NA, 08C §7A.3): what is never asked.
    const WIDTH: &str = "dims.width";
    const COUNTRY: &str = "custom.country";
    const STAINS: &str = "condition.stains";
    const QUANTITY: &str = "product.quantity";

    /// The filter over a layout of `WOOD`, `DESIGNER`, `WIDTH`, `COUNTRY`, `STAINS`, `QUANTITY`.
    fn never_ask(
        candidates: &[Candidate],
        modes: &SafeguardModes,
        states: &[(&str, KeyState)],
        measurement: &[&str],
        condition: &[&str],
        max_questions: u32,
    ) -> Filtered {
        let layout: Vec<String> = [WOOD, DESIGNER, WIDTH, COUNTRY, STAINS, QUANTITY]
            .iter()
            .map(|k| (*k).to_owned())
            .collect();
        let states: BTreeMap<String, KeyState> =
            states.iter().map(|(k, s)| ((*k).to_owned(), *s)).collect();
        let owned = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>();
        filter(
            candidates,
            &FilterInput {
                modes,
                layout: &layout,
                states: &states,
                resolved: &[],
                answered_keys: &[],
                max_questions,
                written: &written(),
                measurement_keys: &owned(measurement),
                condition_keys: &owned(condition),
            },
        )
    }

    fn texts(filtered: &Filtered) -> Vec<&str> {
        filtered.stored.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn uch_c7a_a_question_about_no_field_is_dropped() {
        let out = never_ask(
            &[question(&["custom.not_in_layout"], "Is this a side table?")],
            &SafeguardModes::default(),
            &[],
            &[],
            &[],
            3,
        );
        assert_eq!(texts(&out), Vec::<&str>::new());
        assert!(out.dropped_questions.is_empty());
    }

    #[test]
    fn uch_c7b_never_ask_about_measurements_a_note_stays() {
        let photos = |text: &str| Candidate {
            text: text.into(),
            ..finding(FindingType::FieldVsPhotos, &[WIDTH], "")
        };
        let candidates = [
            question(&[WIDTH], "Is the width right?"),
            photos("The photos show a wider top"),
        ];
        let typed = [(WIDTH, state(false, Decision::Typed))];
        let asked = never_ask(
            &candidates,
            &SafeguardModes::default(),
            &typed,
            &[WIDTH],
            &[],
            3,
        );
        assert_eq!(texts(&asked), Vec::<&str>::new());
        let noted = never_ask(
            &[photos("The photos show a wider top")],
            &SafeguardModes {
                field_vs_photos: "note".into(),
                ..SafeguardModes::default()
            },
            &typed,
            &[WIDTH],
            &[],
            3,
        );
        assert_eq!(kept(&noted), [("field_vs_photos".to_owned(), Mode::Note)]);
    }

    #[test]
    fn uch_c7c_never_ask_to_confirm_a_research_value() {
        let out = never_ask(
            &[
                question(&[COUNTRY], "Is it Danish?"),
                question(&[WOOD], "Is it teak?"),
                question(&[DESIGNER], "Is it Hans Olsen or Hans Ohlsen?"),
            ],
            &SafeguardModes::default(),
            &[
                (
                    COUNTRY,
                    state(false, Decision::Unchecked(Some(AiConfidence::Low))),
                ),
                (WOOD, state(false, Decision::Accepted)),
                (DESIGNER, state(false, Decision::Typed)),
            ],
            &[],
            &[],
            3,
        );
        assert_eq!(texts(&out), ["Is it Hans Olsen or Hans Ohlsen?"]);
    }

    #[test]
    fn uch_c7d_a_condition_field_at_its_shop_default_is_decided() {
        let ask = |decision: Decision| {
            never_ask(
                &[question(&[STAINS], "Are these stains?")],
                &SafeguardModes::default(),
                &[(STAINS, state(false, decision))],
                &[],
                &[STAINS],
                3,
            )
        };
        assert_eq!(texts(&ask(Decision::ShopDefault)), Vec::<&str>::new());
        assert_eq!(texts(&ask(Decision::Typed)), ["Are these stains?"]);
    }

    #[test]
    fn uch_c7e_the_quantity_question_is_kept() {
        let out = never_ask(
            &[question(&[QUANTITY], "How many chairs are sold?")],
            &SafeguardModes::default(),
            &[(QUANTITY, state(false, Decision::Empty))],
            &[WIDTH],
            &[STAINS],
            3,
        );
        assert_eq!(texts(&out), ["How many chairs are sold?"]);
    }

    #[test]
    fn uch_c7f_a_dropped_question_is_not_counted_against_the_cap() {
        let out = never_ask(
            &[
                question(&[], "Is this a side table?"),
                question(&[QUANTITY], "How many chairs are sold?"),
            ],
            &SafeguardModes::default(),
            &[(QUANTITY, state(false, Decision::Empty))],
            &[],
            &[],
            1,
        );
        assert_eq!(texts(&out), ["How many chairs are sold?"]);
        assert!(out.dropped_questions.is_empty());
    }
}
