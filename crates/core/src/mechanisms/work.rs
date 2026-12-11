//! Pure work-tracking rules.
use crate::domain::work::ItemRef;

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
}
