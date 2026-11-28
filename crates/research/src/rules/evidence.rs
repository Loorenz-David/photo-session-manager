//! EK2 (corrections master plan §5 EK, changelog A35 (6)): the kind of evidence a written research
//! value rests on. Total over the field classes; the value and its confidence are MC-A4's and never
//! change here. The Ask AI "Fill fields" suggestion (`selected_page`) is written by `browse.rs`.

use psm_core::domain::attribute::{AiEvidence, Definition, EvidenceKind};
use serde_json::Value as Json;

use crate::domain::{FieldClass, LabelItem, PhotoRead};
use crate::rules::value_map::{Stated, same_statement};

/// `ids` without repeats, first appearance kept.
fn distinct(ids: impl IntoIterator<Item = i64>) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    for id in ids {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// A photo read's evidence: `label_photo` for a read taken from a label statement, else `photos`,
/// each with the read's photo ids.
pub fn of_read(read: &PhotoRead) -> AiEvidence {
    let kind = if read.from_label {
        EvidenceKind::LabelPhoto
    } else {
        EvidenceKind::Photos
    };
    AiEvidence::new(kind, distinct(read.photo_ids.iter().copied()))
}

/// EK2's table. `written` is the decided value (`None`: not determined → no evidence); `read` the
/// photo read the decision used (visible: stage 1 read or label fallback; condition: stage 6
/// read); `labels` the label items of an attribution field, in label order.
pub fn evidence_of(
    class: FieldClass,
    definition: &Definition,
    written: Option<&Json>,
    read: Option<&PhotoRead>,
    labels: &[LabelItem],
) -> Option<AiEvidence> {
    let value = written?;
    match class {
        FieldClass::Visible => Some(match read {
            Some(read) => of_read(read),
            None => AiEvidence::new(EvidenceKind::Listings, Vec::new()),
        }),
        FieldClass::Attribution => {
            let stated = Stated::Mapped(value.clone());
            let photos = distinct(
                labels
                    .iter()
                    .filter(|l| same_statement(definition, &l.stated, &stated))
                    .map(|l| l.photo_id),
            );
            Some(if photos.is_empty() {
                AiEvidence::new(EvidenceKind::Listings, Vec::new())
            } else {
                AiEvidence::new(EvidenceKind::LabelPhoto, photos)
            })
        }
        FieldClass::Measured => Some(AiEvidence::new(EvidenceKind::Listings, Vec::new())),
        FieldClass::Condition => read.map(of_read),
        FieldClass::Derived | FieldClass::NeverWritten => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ListingItem, SiteClass, Verdict};
    use crate::rules::confidence::{
        decide_attribution_without_shop, decide_condition, decide_measured, decide_visible,
    };
    use crate::rules::sites::Site;
    use psm_core::domain::attribute::{AiConfidence, AttributeGroup, CoreType};
    use serde_json::json;

    fn def(core_type: CoreType) -> Definition {
        Definition {
            integration: "shop".into(),
            key: "custom.k".into(),
            label: "K".into(),
            core_type,
            choices: Vec::new(),
            validations: json!({"units": ["CENTIMETERS"], "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        }
    }

    fn read(value: &str, sure: bool, photo_ids: &[i64]) -> PhotoRead {
        PhotoRead {
            value: json!(value),
            sure,
            photo_ids: photo_ids.to_vec(),
            from_label: false,
        }
    }

    fn mapped(value: &str) -> Stated {
        Stated::Mapped(json!(value))
    }

    fn listing(page: &str, class: SiteClass, verdict: Verdict, stated: Stated) -> ListingItem {
        ListingItem {
            page: page.into(),
            site: Site {
                class,
                identity: page.into(),
            },
            verdict: Some(verdict),
            stated,
        }
    }

    fn label(photo_id: i64, stated: Stated) -> LabelItem {
        LabelItem { photo_id, stated }
    }

    fn evidence(kind: EvidenceKind, ids: &[i64]) -> Option<AiEvidence> {
        Some(AiEvidence::new(kind, ids.to_vec()))
    }

    /// The decision's own evidence and `evidence_of` over the same inputs agree.
    fn check(
        class: FieldClass,
        definition: &Definition,
        decision: &crate::rules::confidence::Decision,
        read: Option<&PhotoRead>,
        labels: &[LabelItem],
        expected: Option<AiEvidence>,
    ) {
        assert_eq!(
            evidence_of(class, definition, decision.value(), read, labels),
            expected
        );
        assert_eq!(decision.evidence, expected);
    }

    #[test]
    fn cr3_c8a_visible_stage_1_read_is_photos() {
        let d = def(CoreType::Text);
        let r = read("2", true, &[10, 11]);
        let decision = decide_visible(&d, Some(&r), &[]);
        check(
            FieldClass::Visible,
            &d,
            &decision,
            Some(&r),
            &[],
            evidence(EvidenceKind::Photos, &[10, 11]),
        );
    }

    #[test]
    fn cr3_c8b_visible_read_with_agreeing_listings_stays_photos() {
        let d = def(CoreType::Text);
        let r = read("2", true, &[10]);
        let listings = [listing(
            "shop/p",
            SiteClass::Shop,
            Verdict::Match,
            mapped("2"),
        )];
        let decision = decide_visible(&d, Some(&r), &listings);
        assert_eq!(decision.confidence(), Some(AiConfidence::High));
        assert_eq!(decision.sources, vec!["shop/p".to_owned()]);
        check(
            FieldClass::Visible,
            &d,
            &decision,
            Some(&r),
            &[],
            evidence(EvidenceKind::Photos, &[10]),
        );
    }

    #[test]
    fn cr3_c8c_visible_read_from_a_label_is_label_photo() {
        let d = def(CoreType::Text);
        let r = PhotoRead {
            from_label: true,
            ..read("Teak", true, &[21])
        };
        let decision = decide_visible(&d, Some(&r), &[]);
        check(
            FieldClass::Visible,
            &d,
            &decision,
            Some(&r),
            &[],
            evidence(EvidenceKind::LabelPhoto, &[21]),
        );
    }

    #[test]
    fn cr3_c8d_visible_from_listings_only_is_listings() {
        let d = def(CoreType::Text);
        let listings = [listing(
            "e1/p",
            SiteClass::Untrusted,
            Verdict::Similar,
            mapped("A"),
        )];
        let decision = decide_visible(&d, None, &listings);
        assert_eq!(decision.confidence(), Some(AiConfidence::Low));
        check(
            FieldClass::Visible,
            &d,
            &decision,
            None,
            &[],
            evidence(EvidenceKind::Listings, &[]),
        );
    }

    #[test]
    fn cr3_c8e_attribution_from_labels_names_their_photos_in_order() {
        let d = def(CoreType::Text);
        let labels = [
            label(21, mapped("A")),
            label(20, mapped("A")),
            label(21, mapped("A")),
        ];
        let listings = [listing(
            "e1/p",
            SiteClass::Trusted,
            Verdict::Match,
            mapped("B"),
        )];
        let decision = decide_attribution_without_shop(&d, &labels, &listings);
        assert_eq!(decision.value(), Some(&json!("A")));
        check(
            FieldClass::Attribution,
            &d,
            &decision,
            None,
            &labels,
            evidence(EvidenceKind::LabelPhoto, &[21, 20]),
        );
    }

    #[test]
    fn cr3_c8f_attribution_from_listings_only_is_listings() {
        let d = def(CoreType::Text);
        // The linked shop's own match counts only once the shop is not excluded: decide on a
        // trusted pair instead, the outcome EK2 line 5 names (listing items only).
        let listings = [
            listing("e1/p", SiteClass::Trusted, Verdict::Match, mapped("A")),
            listing("e2/p", SiteClass::Trusted, Verdict::Match, mapped("A")),
        ];
        let decision = decide_attribution_without_shop(&d, &[], &listings);
        assert_eq!(decision.value(), Some(&json!("A")));
        check(
            FieldClass::Attribution,
            &d,
            &decision,
            None,
            &[],
            evidence(EvidenceKind::Listings, &[]),
        );
        let shop = crate::rules::confidence::decide_attribution(
            &d,
            &[],
            &[listing(
                "shop/p",
                SiteClass::Shop,
                Verdict::Match,
                mapped("A"),
            )],
        );
        assert_eq!(shop.value(), Some(&json!("A")));
        check(
            FieldClass::Attribution,
            &d,
            &shop,
            None,
            &[],
            evidence(EvidenceKind::Listings, &[]),
        );
    }

    #[test]
    fn cr3_c8g_measured_is_listings() {
        let d = def(CoreType::Dimension);
        let width = Stated::Mapped(json!({"value": "120.0", "unit": "CENTIMETERS"}));
        let listings = [
            listing("e1/p", SiteClass::Trusted, Verdict::Match, width.clone()),
            listing("e2/p", SiteClass::Trusted, Verdict::Match, width),
        ];
        let decision = decide_measured(&d, &listings);
        assert!(decision.value().is_some());
        check(
            FieldClass::Measured,
            &d,
            &decision,
            None,
            &[],
            evidence(EvidenceKind::Listings, &[]),
        );
    }

    #[test]
    fn cr3_c8h_condition_stage_6_read_is_photos() {
        let d = def(CoreType::Choice);
        let r = read("Minor", true, &[31]);
        let decision = decide_condition(Some(&r), true);
        check(
            FieldClass::Condition,
            &d,
            &decision,
            Some(&r),
            &[],
            evidence(EvidenceKind::Photos, &[31]),
        );
    }

    #[test]
    fn cr3_c8i_not_determined_has_no_evidence() {
        let d = def(CoreType::Text);
        // MC-A4 row 8: two values tied at the same level and support.
        let listings = [
            listing("e1/p", SiteClass::Trusted, Verdict::Match, mapped("A")),
            listing("e2/p", SiteClass::Trusted, Verdict::Match, mapped("B")),
        ];
        let decision = decide_attribution_without_shop(&d, &[], &listings);
        assert_eq!(decision.value(), None);
        check(FieldClass::Attribution, &d, &decision, None, &[], None);
        for class in [
            FieldClass::Visible,
            FieldClass::Measured,
            FieldClass::Condition,
        ] {
            assert_eq!(
                evidence_of(class, &d, None, Some(&read("x", true, &[1])), &[]),
                None
            );
        }
    }
}
