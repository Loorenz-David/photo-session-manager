//! The source address a person explicitly keeps from a browser page.
use crate::domain::attribute::{CoreType, Definition};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Added,
    Replaced,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    Write { value: Value, outcome: Outcome },
    Already,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotEligible;

pub fn eligible(definition: &Definition) -> bool {
    definition.integration != "core"
        && definition.writable
        && matches!(
            definition.core_type,
            CoreType::Text | CoreType::Url | CoreType::Tags
        )
}

pub fn page_address(url: &str) -> String {
    url.split('#').next().unwrap_or(url).to_owned()
}

pub fn keep_link(
    core_type: CoreType,
    current: Option<&Value>,
    url: &str,
) -> Result<Kept, NotEligible> {
    let address = page_address(url);
    match core_type {
        CoreType::Tags => {
            let mut list = current
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if list
                .iter()
                .filter_map(Value::as_str)
                .any(|s| page_address(s) == address)
            {
                return Ok(Kept::Already);
            }
            list.push(json!(address));
            Ok(Kept::Write {
                value: Value::Array(list),
                outcome: Outcome::Added,
            })
        }
        CoreType::Text | CoreType::Url => {
            let old = current.and_then(Value::as_str);
            if old.is_some_and(|s| page_address(s) == address) {
                return Ok(Kept::Already);
            }
            Ok(Kept::Write {
                value: json!(address),
                outcome: if old.is_some() {
                    Outcome::Replaced
                } else {
                    Outcome::Added
                },
            })
        }
        _ => Err(NotEligible),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cr2_source_link_eligibility_requires_writable_shop_single_or_list_field() {
        use crate::domain::attribute::AttributeGroup;
        let mut definition = Definition {
            integration: "shopify".into(),
            key: "custom.sources".into(),
            label: "Sources".into(),
            core_type: CoreType::Tags,
            choices: vec![],
            validations: json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        };
        assert!(eligible(&definition));
        definition.writable = false;
        assert!(!eligible(&definition));
        definition.writable = true;
        definition.integration = "core".into();
        assert!(!eligible(&definition));
        definition.integration = "shopify".into();
        definition.core_type = CoreType::Choice;
        assert!(!eligible(&definition));
    }
    #[test]
    fn cr2_page_address_removes_only_fragment() {
        assert_eq!(page_address("https://a.se/p?q=1#top"), "https://a.se/p?q=1");
    }
    #[test]
    fn cr2_c7a_empty_list_adds_without_fragment() {
        assert_eq!(
            keep_link(CoreType::Tags, None, "https://a.se/p#top"),
            Ok(Kept::Write {
                value: json!(["https://a.se/p"]),
                outcome: Outcome::Added
            })
        );
    }
    #[test]
    fn cr2_c7b_list_appends_in_order() {
        assert_eq!(
            keep_link(
                CoreType::Tags,
                Some(&json!(["https://b.se/q"])),
                "https://a.se/p"
            ),
            Ok(Kept::Write {
                value: json!(["https://b.se/q", "https://a.se/p"]),
                outcome: Outcome::Added
            })
        );
    }
    #[test]
    fn cr2_c7c_list_deduplicates_without_fragment() {
        assert_eq!(
            keep_link(
                CoreType::Tags,
                Some(&json!(["https://a.se/p#x"])),
                "https://a.se/p"
            ),
            Ok(Kept::Already)
        );
    }
    #[test]
    fn cr2_c7d_empty_single_adds() {
        for kind in [CoreType::Text, CoreType::Url] {
            assert_eq!(
                keep_link(kind, None, "https://a.se/p"),
                Ok(Kept::Write {
                    value: json!("https://a.se/p"),
                    outcome: Outcome::Added
                })
            );
        }
    }
    #[test]
    fn cr2_c7e_single_replaces() {
        for (kind, old) in [
            (CoreType::Text, "Bukowskis"),
            (CoreType::Url, "https://b.se/q"),
        ] {
            assert_eq!(
                keep_link(kind, Some(&json!(old)), "https://a.se/p"),
                Ok(Kept::Write {
                    value: json!("https://a.se/p"),
                    outcome: Outcome::Replaced
                })
            );
        }
    }
    #[test]
    fn cr2_c7f_single_deduplicates() {
        assert_eq!(
            keep_link(
                CoreType::Url,
                Some(&json!("https://a.se/p")),
                "https://a.se/p#y"
            ),
            Ok(Kept::Already)
        );
    }
    #[test]
    fn cr2_c7g_other_kinds_refused() {
        for kind in [
            CoreType::Choice,
            CoreType::Textarea,
            CoreType::MultiChoice,
            CoreType::Reference,
        ] {
            assert_eq!(keep_link(kind, None, "https://a.se/p"), Err(NotEligible));
        }
    }
}
