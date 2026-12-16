//! WR (master_plan_uc_review §5; book 08A §7B, 08B MC-A10 amended, 08C §7A.5): the one predicate
//! that decides whether an AI suggestion waits for the owner's review. Every count and list uses
//! it: the research status `to_review`, publishing's withheld list, Accept all and the window's
//! `AttributeValueDto.waits_for_review`.

use std::collections::BTreeSet;

use crate::domain::attribute::{AiConfidence, AiStatus, Definition, Provenance, Value};
use crate::mechanisms::publish_partition::is_conflict;

/// The fields and texts the owner marked "Doesn't need my approval": `research` holds research
/// field keys (`research.trusted_keys ∩ fill_keys`), `writer` the writer's text field keys
/// (`writer.trusted_keys ∩` the writer's text keys). `Default` = nothing trusted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustedKeys {
    pub research: BTreeSet<String>,
    pub writer: BTreeSet<String>,
}

/// WR: a research key is trusted at any confidence; a writer text is trusted unless it is `low`
/// (a text still carrying a "Check:" note is always listed, 08C §7A.5).
pub fn is_trusted(row: &Value, trusted: &TrustedKeys) -> bool {
    trusted.research.contains(&row.key)
        || (trusted.writer.contains(&row.key) && row.ai_confidence != Some(AiConfidence::Low))
}

/// WR: only a live `ai` + `suggested` row waits, and only when it is not trusted or it is a
/// conflict (MC-A1; a conflict is always listed, 08A §7B.4). Without its definition a conflict
/// cannot be decided, so a trusted row then does not wait.
pub fn waits_for_review(
    row: &Value,
    definition: Option<&Definition>,
    trusted: &TrustedKeys,
) -> bool {
    row.is_live()
        && row.provenance == Provenance::Ai
        && row.ai_status == Some(AiStatus::Suggested)
        && (!is_trusted(row, trusted) || definition.is_some_and(|d| is_conflict(d, row)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::attribute::{AiPrior, AttributeGroup, CoreType};
    use serde_json::Value as Json;

    fn def(key: &str) -> Definition {
        Definition {
            integration: "shop".into(),
            key: key.into(),
            label: key.into(),
            core_type: CoreType::Text,
            choices: vec![],
            validations: serde_json::json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        }
    }
    fn row(key: &str, value: &str, provenance: Provenance) -> Value {
        Value {
            item_id: 1,
            key: key.into(),
            value: Json::String(value.into()).to_string(),
            valid: true,
            provenance,
            ai_confidence: None,
            ai_status: None,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            ai_evidence: None,
            updated_at: 0,
        }
    }
    fn ai(key: &str, value: &str, confidence: AiConfidence, prior: Option<&str>) -> Value {
        Value {
            ai_confidence: Some(confidence),
            ai_status: Some(AiStatus::Suggested),
            ai_prior: prior.map(|p| AiPrior {
                value: Json::String(p.into()).to_string(),
                valid: true,
                provenance: Provenance::Default,
                review: None,
            }),
            ..row(key, value, Provenance::Ai)
        }
    }
    fn research(keys: &[&str]) -> TrustedKeys {
        TrustedKeys {
            research: keys.iter().map(|k| k.to_string()).collect(),
            writer: BTreeSet::new(),
        }
    }
    fn writer(keys: &[&str]) -> TrustedKeys {
        TrustedKeys {
            research: BTreeSet::new(),
            writer: keys.iter().map(|k| k.to_string()).collect(),
        }
    }

    #[test]
    fn uci_c1a_a_trusted_low_suggestion_does_not_wait() {
        let r = ai("country", "Denmark", AiConfidence::Low, None);
        assert!(!waits_for_review(
            &r,
            Some(&def("country")),
            &research(&["country"])
        ));
    }

    #[test]
    fn uci_c1b_an_untrusted_low_suggestion_waits() {
        let r = ai("country", "Denmark", AiConfidence::Low, None);
        assert!(waits_for_review(
            &r,
            Some(&def("country")),
            &TrustedKeys::default()
        ));
    }

    #[test]
    fn uci_c1c_a_trusted_text_with_a_check_note_waits_until_it_is_not_low() {
        let t = writer(&["product.description"]);
        let d = def("product.description");
        let low = ai("product.description", "A stool.", AiConfidence::Low, None);
        let medium = ai(
            "product.description",
            "A stool.",
            AiConfidence::Medium,
            None,
        );
        assert!(waits_for_review(&low, Some(&d), &t));
        assert!(!waits_for_review(&medium, Some(&d), &t));
    }

    #[test]
    fn uci_c1d_a_trusted_conflict_waits() {
        let r = ai("country", "Denmark", AiConfidence::High, Some("Sweden"));
        assert!(waits_for_review(
            &r,
            Some(&def("country")),
            &research(&["country"])
        ));
    }

    #[test]
    fn uci_c1e_only_live_ai_suggestions_wait() {
        let d = def("country");
        let accepted = Value {
            ai_status: Some(AiStatus::Accepted),
            ..ai("country", "Denmark", AiConfidence::Low, None)
        };
        let typed = row("country", "Denmark", Provenance::Human);
        let cleared = Value {
            ai_status: Some(AiStatus::Cleared),
            ..ai("country", "Denmark", AiConfidence::Low, None)
        };
        for trusted in [research(&["country"]), TrustedKeys::default()] {
            for r in [&accepted, &typed, &cleared] {
                assert!(
                    !waits_for_review(r, Some(&d), &trusted),
                    "{r:?} {trusted:?}"
                );
            }
        }
    }
}
