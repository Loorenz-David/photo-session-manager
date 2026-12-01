//! Property rules, the shared mechanism's types (10G §11 rules 1, 3, 7; corrections master plan §5
//! PR). Conditions on an item's properties; nothing here knows templates, sessions or the store.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::attribute::{CoreType, Definition};

/// PR1: the test a condition applies to its property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestKind {
    AnyOf,
    Yes,
    No,
    Is,
    AtLeast,
    AtMost,
    Between,
    /// NC1 (CR19): v > n.
    GreaterThan,
    /// NC1 (CR19): v < n.
    LessThan,
}

impl TestKind {
    pub const ALL: [TestKind; 9] = [
        Self::AnyOf,
        Self::Yes,
        Self::No,
        Self::Is,
        Self::AtLeast,
        Self::AtMost,
        Self::Between,
        Self::GreaterThan,
        Self::LessThan,
    ];

    /// The serde name (stored in `template_rule_conditions.test`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AnyOf => "any_of",
            Self::Yes => "yes",
            Self::No => "no",
            Self::Is => "is",
            Self::AtLeast => "at_least",
            Self::AtMost => "at_most",
            Self::Between => "between",
            Self::GreaterThan => "greater_than",
            Self::LessThan => "less_than",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == text)
    }
}

/// PR1: a condition on the property `key` of `integration`; `kind` is the definition's core type
/// when the condition was written. `values` are option names, typed texts or canonical decimal
/// strings; `unit` is a dimension/weight unit code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub integration: String,
    pub key: String,
    pub kind: CoreType,
    pub test: TestKind,
    pub values: Vec<String>,
    pub unit: Option<String>,
}

/// PR2: one field of the item type's form, with the item's value (canonical JSON) or `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub definition: Definition,
    pub value: Option<serde_json::Value>,
}

/// PR2: definition key → field.
pub type Properties = BTreeMap<String, Field>;

/// PR4: whether a condition can be evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionState {
    Ready,
    Incomplete,
    Unavailable,
}
