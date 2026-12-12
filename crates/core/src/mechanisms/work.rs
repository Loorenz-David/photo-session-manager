//! Pure work-tracking rules.
use crate::domain::work::{Desired, ItemRef, OffReason};

fn clean(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= 128)
        .map(str::to_owned)
}
pub fn item_ref(sku: &str, barcode: Option<&str>, supplier_id: Option<&str>) -> ItemRef {
    ItemRef {
        supplier_id: clean(supplier_id),
        barcode: clean(barcode),
        sku: clean(Some(sku)),
    }
}
pub fn search_text(text: &str) -> Option<&str> {
    let value = text.trim();
    (3..=128).contains(&value.chars().count()).then_some(value)
}
/// MC-MG14 §3 (09D §5): the item type proposed for a supplier hit: the known shop type whose name
/// equals the hit's category, ignoring case and surrounding spaces; otherwise none.
pub fn proposed_type(category: Option<&str>, types: &[String]) -> Option<String> {
    let wanted = category.map(str::trim).filter(|c| !c.is_empty())?;
    let wanted = wanted.to_lowercase();
    types
        .iter()
        .find(|t| t.trim().to_lowercase() == wanted)
        .cloned()
}
pub fn set_retry_delay_s(attempt: u32) -> u32 {
    1u32.checked_shl(attempt.saturating_sub(1).min(5))
        .unwrap_or(32)
        .min(30)
}
pub fn outbox_backoff_ms(attempt: u32) -> i64 {
    (1000i64 << attempt.saturating_sub(1).min(10)).min(600_000)
}
pub fn unlinked_description(barcode: Option<&str>, sku: &str) -> String {
    format!(
        "photographing {}",
        barcode
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(sku)
    )
}

/// MC-MG10: whether the tracked session's item counts as published.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Published {
    Yes,
    No,
    /// An adopted item whose first-open read has not succeeded yet and is still queued or running:
    /// nothing is reported meanwhile (R-MG3).
    Pending,
}

/// MC-MG10's local facts about one item (never an answer from the work tracker).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublishedFacts {
    /// (a) The session's `published_at` is set.
    pub published_at: bool,
    /// (b) `item_retention.cleared_at` is set.
    pub cleared: bool,
    /// (b) `item_retention.restored_at` is set.
    pub restored: bool,
    /// (c) The write-once shop-pictures fact is set.
    pub shop_pictures: bool,
    /// The item's remote state is `Unknown` (an adopted item whose first-open read has not
    /// succeeded).
    pub unknown: bool,
    /// That first-open read failed.
    pub read_failed: bool,
}

/// MC-MG10 (R-MG3): (a), (b) or (c) → `Yes`; otherwise an `Unknown` item is `Pending` while its
/// read is queued or running and `Yes` once it failed; anything else is `No`.
pub fn published(facts: &PublishedFacts) -> Published {
    if facts.published_at || facts.cleared || facts.restored || facts.shop_pictures {
        return Published::Yes;
    }
    match (facts.unknown, facts.read_failed) {
        (true, false) => Published::Pending,
        (true, true) => Published::Yes,
        (false, _) => Published::No,
    }
}

/// MC-MG11 §1: what an earlier answer taught about one item and its item reference (kept in
/// memory; forgotten when the reference changes and at relaunch).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallback {
    /// Task work was refused because the item has no task (or is unknown): published-item work.
    NoTask,
    /// The identifiers named more than one item: published-item work without an item.
    CannotTell,
    /// The work on the item was completed (`ended · completed`): published-item work.
    Completed,
}

/// The tracked session's item as D needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedItem {
    pub session_id: i64,
    pub sku: String,
    pub barcode: Option<String>,
    pub item: ItemRef,
    pub published: Published,
    pub fallback: Option<Fallback>,
}

/// MC-MG11 §1's inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesiredInputs {
    /// Why tracking is off (the switch, missing configuration, a refusal), if it is.
    pub off: Option<OffReason>,
    pub idle: bool,
    /// `None`: no tracked session, Unassigned, or a session without an item.
    pub tracked: Option<TrackedItem>,
}

/// MC-MG11 §1, the desired value D: Off; Nothing (no tracked item, idle, or a `Pending` item);
/// else task work while unpublished and published-item work once published, the remembered
/// fallbacks applied.
pub fn desired(inputs: &DesiredInputs) -> Desired {
    if let Some(reason) = inputs.off {
        return Desired::Off(reason);
    }
    let Some(t) = inputs.tracked.as_ref() else {
        return Desired::Nothing;
    };
    if inputs.idle || t.published == Published::Pending {
        return Desired::Nothing;
    }
    let published = Desired::Published {
        session_id: t.session_id,
        item: t.item.clone(),
    };
    match (t.fallback, t.published) {
        (Some(Fallback::CannotTell), _) => Desired::PublishedUnlinked {
            session_id: t.session_id,
            description: unlinked_description(t.barcode.as_deref(), &t.sku),
        },
        (Some(Fallback::NoTask | Fallback::Completed), _) | (None, Published::Yes) => published,
        (None, _) => Desired::Task {
            session_id: t.session_id,
            item: t.item.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mg1_c1a_trimmed() {
        assert_eq!(
            item_ref("  T3-201126 ", Some(" A-104233"), Some("itm_1")),
            ItemRef {
                supplier_id: Some("itm_1".into()),
                barcode: Some("A-104233".into()),
                sku: Some("T3-201126".into())
            }
        );
    }
    #[test]
    fn mg1_c1b_empty() {
        let expected = ItemRef {
            supplier_id: None,
            barcode: None,
            sku: Some("X-1".into()),
        };
        assert_eq!(item_ref("X-1", Some("   "), None), expected);
        assert_eq!(item_ref("X-1", None, Some("")), expected);
    }
    #[test]
    fn mg1_c1c_length() {
        let r = item_ref(
            &format!("  {}  ", "S".repeat(128)),
            Some(&"A".repeat(129)),
            None,
        );
        assert_eq!(r.barcode, None);
        assert_eq!(r.sku, Some("S".repeat(128)));
    }
    #[test]
    fn mg1_c2a_search() {
        assert_eq!(search_text("ab"), None);
        assert_eq!(search_text("  abc "), Some("abc"));
        assert_eq!(search_text(&"a".repeat(128)).map(str::len), Some(128));
        assert_eq!(search_text(&"a".repeat(129)), None);
    }
    #[test]
    fn mg1_c3a_retry() {
        assert_eq!(
            (1..=8).map(set_retry_delay_s).collect::<Vec<_>>(),
            [1, 2, 4, 8, 16, 30, 30, 30]
        );
    }
    #[test]
    fn mg1_c3b_outbox() {
        assert_eq!(
            (1..=11).map(outbox_backoff_ms).collect::<Vec<_>>(),
            [
                1000, 2000, 4000, 8000, 16000, 32000, 64000, 128000, 256000, 512000, 600000
            ]
        );
        assert_eq!(outbox_backoff_ms(12), 600000);
    }
    #[test]
    fn mg1_c4a_barcode() {
        assert_eq!(
            unlinked_description(Some("PSMA-01"), "PSMT-01"),
            "photographing PSMA-01"
        );
    }
    #[test]
    fn mg1_c4b_sku() {
        assert_eq!(
            unlinked_description(None, "PSMT-01"),
            "photographing PSMT-01"
        );
        assert_eq!(
            unlinked_description(Some("  "), "PSMT-01"),
            "photographing PSMT-01"
        );
    }
    #[test]
    fn mg1_c4c_no_wire_words() {
        let source = [
            include_str!("../domain/work.rs"),
            include_str!("../ports/work.rs"),
            include_str!("work.rs"),
        ]
        .join("\n");
        for (a, b) in [
            ("item", "Id"),
            ("article", "Number"),
            ("X-", "Beyo"),
            ("X-API-", "KEY"),
            ("photography_", "task"),
            ("non_", "task"),
            ("PHOTOGRAPHY", "_"),
            ("INSTANCE_", "SUPERSEDED"),
            ("beyoworkaround", "theclock"),
        ] {
            let word = format!("{a}{b}");
            assert!(!source.contains(&word), "{word}");
        }
    }
    #[test]
    fn mg6_c5a_type_proposed() {
        let types = ["Armchair".to_owned(), "Sofa".to_owned()];
        assert_eq!(
            proposed_type(Some(" armchair "), &types),
            Some("Armchair".into())
        );
        assert_eq!(proposed_type(Some("Dining table"), &types), None);
        assert_eq!(proposed_type(None, &types), None);
        assert_eq!(proposed_type(Some("  "), &types), None);
    }
    #[test]
    fn mg3_c3a_published_rule() {
        let none = PublishedFacts::default();
        let cases = [
            PublishedFacts {
                published_at: true,
                ..none
            },
            PublishedFacts {
                cleared: true,
                ..none
            },
            PublishedFacts {
                restored: true,
                ..none
            },
            PublishedFacts {
                shop_pictures: true,
                ..none
            },
            none,
            PublishedFacts {
                unknown: true,
                ..none
            },
            PublishedFacts {
                unknown: true,
                read_failed: true,
                ..none
            },
        ];
        assert_eq!(
            cases.iter().map(published).collect::<Vec<_>>(),
            [
                Published::Yes,
                Published::Yes,
                Published::Yes,
                Published::Yes,
                Published::No,
                Published::Pending,
                Published::Yes
            ]
        );
    }
}
