//! The generic attribute model (ch08): core-typed definitions, values in canonical form with
//! provenance (05A MC-9), presets per item type and step. Nothing platform-specific (H7).

use serde::{Deserialize, Serialize};

/// The 19 core types of ch08 §Schema (CR34 LC1: `decimal_list` appended). Integrations translate
/// their own types into these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreType {
    Text,
    Textarea,
    RichText,
    Integer,
    Decimal,
    Money,
    Dimension,
    Weight,
    Boolean,
    Date,
    Color,
    Rating,
    Url,
    Tags,
    Choice,
    MultiChoice,
    MediaList,
    Reference,
    /// LC1 (CR34): a list of decimals, one canonical decimal string per entry, order and
    /// duplicates kept (Shopify `list.number_decimal`).
    DecimalList,
}

impl CoreType {
    pub const ALL: [CoreType; 19] = [
        Self::Text,
        Self::Textarea,
        Self::RichText,
        Self::Integer,
        Self::Decimal,
        Self::Money,
        Self::Dimension,
        Self::Weight,
        Self::Boolean,
        Self::Date,
        Self::Color,
        Self::Rating,
        Self::Url,
        Self::Tags,
        Self::Choice,
        Self::MultiChoice,
        Self::MediaList,
        Self::Reference,
        Self::DecimalList,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Textarea => "textarea",
            Self::RichText => "rich_text",
            Self::Integer => "integer",
            Self::Decimal => "decimal",
            Self::Money => "money",
            Self::Dimension => "dimension",
            Self::Weight => "weight",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Color => "color",
            Self::Rating => "rating",
            Self::Url => "url",
            Self::Tags => "tags",
            Self::Choice => "choice",
            Self::MultiChoice => "multi_choice",
            Self::MediaList => "media_list",
            Self::Reference => "reference",
            Self::DecimalList => "decimal_list",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == text)
    }
}

/// The three form steps (ch08 §Groups and presets), and the dimension drawings' group (08D §10,
/// ID4): the drawings field is no step of the product form; the session's Dimensions strip is
/// its editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttributeGroup {
    Details,
    Condition,
    Product,
    Dimensions,
}

impl AttributeGroup {
    /// The form's steps, in order. `Dimensions` is not one (its field is never in a layout).
    pub const ALL: [AttributeGroup; 3] = [Self::Details, Self::Condition, Self::Product];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Details => "details",
            Self::Condition => "condition",
            Self::Product => "product",
            Self::Dimensions => "dimensions",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .chain([Self::Dimensions])
            .find(|g| g.as_str() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    Human,
    Ai,
    Default,
    /// P67 (changelog 46 (3)): read from the item's linked integration product and not edited
    /// here since (the form labels it "from Shopify"; a local edit replaces it).
    Integration,
}

impl Provenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Ai => "ai",
            Self::Default => "default",
            Self::Integration => "integration",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Human, Self::Ai, Self::Default, Self::Integration]
            .into_iter()
            .find(|p| p.as_str() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiConfidence {
    High,
    Medium,
    Low,
}

impl AiConfidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::High, Self::Medium, Self::Low]
            .into_iter()
            .find(|c| c.as_str() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiStatus {
    Suggested,
    Accepted,
    Cleared,
}

impl AiStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Accepted => "accepted",
            Self::Cleared => "cleared",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Suggested, Self::Accepted, Self::Cleared]
            .into_iter()
            .find(|s| s.as_str() == text)
    }
}

/// One attribute definition (ch08 §Schema; table `attribute_definitions`). `validations` is a JSON
/// object; the core reads `units` (dimension, weight: the adapter's unit codes) from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    pub integration: String,
    pub key: String,
    pub label: String,
    pub core_type: CoreType,
    pub choices: Vec<String>,
    pub validations: serde_json::Value,
    pub group: AttributeGroup,
    pub description: Option<String>,
    pub writable: bool,
}

impl Definition {
    /// The unit codes listed in `validations.units`, if any.
    pub fn units(&self) -> Option<Vec<&str>> {
        self.validations
            .get("units")
            .and_then(|u| u.as_array())
            .map(|units| units.iter().filter_map(|u| u.as_str()).collect())
    }

    /// LC3 (c): a guide length (a decimal or decimal-list field some Dimensions guide uses), as
    /// `form_get` marks it in `validations["length_cm"]` (never stored).
    pub fn is_length_cm(&self) -> bool {
        self.validations.get("length_cm") == Some(&serde_json::Value::Bool(true))
    }
}

/// One stored value (table `attribute_values`). `value` is canonical JSON text (MC-9) when `valid`,
/// else the value as received, verbatim. A row with `ai_status = cleared` is not a value of the item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Value {
    pub item_id: i64,
    pub key: String,
    pub value: String,
    pub valid: bool,
    pub provenance: Provenance,
    pub ai_confidence: Option<AiConfidence>,
    pub ai_status: Option<AiStatus>,
    pub ai_reason: Option<String>,
    pub ai_sources: Option<Vec<String>>,
    pub ai_prior: Option<AiPrior>,
    /// EK2 (changelog A35 (6)): the kind of evidence an AI value rests on, written and cleared
    /// exactly where `ai_reason` is. `None` on rows written before it and on every non-AI row.
    #[serde(default)]
    pub ai_evidence: Option<AiEvidence>,
    pub updated_at: i64,
}

/// EK2: where a research value came from (corrections master plan §5 EK). Stored as the JSON
/// `{"kind": "...", "photo_ids": [...]}` in `attribute_values.ai_evidence`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiEvidence {
    pub kind: EvidenceKind,
    pub photo_ids: Vec<i64>,
}

impl AiEvidence {
    pub fn new(kind: EvidenceKind, photo_ids: Vec<i64>) -> Self {
        Self { kind, photo_ids }
    }

    /// The stored JSON text.
    pub fn to_json_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The stored JSON text read back; anything unreadable is no evidence.
    pub fn from_json_text(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }
}

/// EK2's kinds of evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// Read from the photos (which ones in `photo_ids`).
    Photos,
    /// Read from a label, stamp or marking in a photo.
    LabelPhoto,
    /// From shop listings.
    Listings,
    /// From a page the person selected text from (Ask AI "Fill fields").
    SelectedPage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPrior {
    pub value: String,
    pub valid: bool,
    pub provenance: Provenance,
    /// A24: the reviewed state the prior had (an accepted suggestion, or a typed value), kept so
    /// **Keep previous** restores the row exactly. Absent on every prior written before A24 and
    /// on the priors MC-A1's table keeps (a default or shop value has no review).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<PriorReview>,
}

/// A24: the AI columns of a reviewed row that became a prior (see [`AiPrior::review`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorReview {
    pub ai_confidence: Option<AiConfidence>,
    pub ai_status: Option<AiStatus>,
    pub ai_reason: Option<String>,
    pub ai_sources: Option<Vec<String>>,
    /// EK2: restored with the rest by **Keep previous** (absent on priors written before it).
    #[serde(default)]
    pub ai_evidence: Option<AiEvidence>,
}

impl AiPrior {
    /// A24: the whole row as a prior (value, validity, provenance and its AI columns), so that
    /// restoring it gives back exactly that row.
    pub fn of(row: &Value) -> Self {
        Self {
            value: row.value.clone(),
            valid: row.valid,
            provenance: row.provenance,
            review: Some(PriorReview {
                ai_confidence: row.ai_confidence,
                ai_status: row.ai_status,
                ai_reason: row.ai_reason.clone(),
                ai_sources: row.ai_sources.clone(),
                ai_evidence: row.ai_evidence.clone(),
            }),
        }
    }
}

impl Value {
    /// False once the value was cleared (ch08: cleared values are no longer the item's values).
    pub fn is_live(&self) -> bool {
        self.ai_status != Some(AiStatus::Cleared)
    }

    /// The stored JSON, parsed.
    pub fn json(&self) -> Option<serde_json::Value> {
        serde_json::from_str(&self.value).ok()
    }
}

/// One field of a preset layout: a definition key and an optional default (canonical JSON value).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetField {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
}

/// Customize fields for one item type and one step (table `attribute_presets`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub item_type: String,
    pub group: AttributeGroup,
    pub layout: Vec<PresetField>,
}

/// One field of the form (`form_get`): its definition, the item's live value if any, and for a
/// `media_list` field the selected condition photo ids (07A MC-14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub definition: Definition,
    pub value: Option<Value>,
    /// The value is a preset default nobody has touched (provenance `default`).
    pub is_default: bool,
    /// The definition is a `choice` over the severity set (05A MC-9 field kind).
    pub is_severity: bool,
    pub selected: Option<Vec<i64>>,
    /// P67 (changelog 46 (4)): the field's default for the item's type (canonical JSON), if any.
    pub default: Option<serde_json::Value>,
    /// P67: the field's saved values for the item's type, most recently saved first.
    pub saved: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormGroup {
    pub group: AttributeGroup,
    pub fields: Vec<FormField>,
    /// Fields holding a valid value.
    pub filled: usize,
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub item_id: i64,
    pub groups: Vec<FormGroup>,
    /// P67 (changelog 46 (3)): the item's type equals the type last read from its linked
    /// integration product (the picker shows it "from Shopify").
    pub item_type_from_integration: bool,
}
