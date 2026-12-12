//! Pure work-tracking rules.
use crate::domain::work::{
    ActivityState, Desired, ItemRef, ItemStatus, OffReason, StepState, StepStatus, SupplierHit,
    WorkSettings,
};

/// A launch may claim only a running activity left by this database's previous launch.
pub fn launch_take_over(state: &ActivityState, previous: Option<&str>) -> bool {
    state.current.is_some()
        && previous
            .is_some_and(|id| !id.is_empty() && state.owner_instance_id.as_deref() == Some(id))
}

/// A sole listed photographer shoots automatically; a valid explicit choice wins.
pub fn shooting(settings: &WorkSettings) -> Option<String> {
    if let Some(chosen) = settings
        .current
        .as_ref()
        .filter(|id| settings.photographers.iter().any(|p| p.worker_id == **id))
    {
        return Some(chosen.clone());
    }
    (settings.photographers.len() == 1).then(|| settings.photographers[0].worker_id.clone())
}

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
/// A row of the New session search a supplier hit may fold into (a Mac item or a shop product).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRow {
    pub sku: Option<String>,
    pub barcode: Option<String>,
}

/// The row a hit folded into: an index into the Mac rows or into the shop rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldTarget {
    Mac(usize),
    Shop(usize),
}

/// [`fold`]'s answer: (row, hit index) for each fold; the hits left, in the supplier's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldResult {
    pub folded: Vec<(FoldTarget, usize)>,
    pub left: Vec<usize>,
}

fn set(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|v| !v.is_empty())
}

/// MC-MG14 §2: a hit folds into a row when its SKU equals the row's SKU or its barcode equals
/// the row's barcode, byte for byte, and no identifier contradicts (both set and different).
fn folds_into(hit: &SupplierHit, row: &FoldRow) -> bool {
    let (hit_sku, hit_code) = (set(hit.sku.as_ref()), set(hit.barcode.as_ref()));
    let (row_sku, row_code) = (set(row.sku.as_ref()), set(row.barcode.as_ref()));
    let differ = |a: Option<&str>, b: Option<&str>| matches!((a, b), (Some(a), Some(b)) if a != b);
    let equal = |a: Option<&str>, b: Option<&str>| matches!((a, b), (Some(a), Some(b)) if a == b);
    (equal(hit_sku, row_sku) || equal(hit_code, row_code))
        && !differ(hit_sku, row_sku)
        && !differ(hit_code, row_code)
}

/// MC-MG14 §2, the fold: each hit goes to the first Mac row it folds into, else the first shop
/// row; a row takes at most one hit, and when two hits want the same row neither folds. The hits
/// that do not fold stay in the supplier's order.
pub fn fold(hits: &[SupplierHit], mac: &[FoldRow], shop: &[FoldRow]) -> FoldResult {
    let wants: Vec<Option<FoldTarget>> = hits
        .iter()
        .map(|hit| {
            mac.iter()
                .position(|row| folds_into(hit, row))
                .map(FoldTarget::Mac)
                .or_else(|| {
                    shop.iter()
                        .position(|row| folds_into(hit, row))
                        .map(FoldTarget::Shop)
                })
        })
        .collect();
    let mut result = FoldResult {
        folded: vec![],
        left: vec![],
    };
    for (index, want) in wants.iter().enumerate() {
        match want {
            Some(target) if wants.iter().filter(|w| *w == want).count() == 1 => {
                result.folded.push((*target, index));
            }
            _ => result.left.push(index),
        }
    }
    result
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 with padding (RFC 4648 §4).
fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(BASE64[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// MC-MG14 §4: image bytes as a `data:` URL for the window (never an address it could keep in
/// its disk cache). The type is read from the bytes (JPEG, PNG, GIF, WebP), else JPEG.
pub fn data_url(bytes: &[u8]) -> String {
    let kind = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        "jpeg"
    };
    format!("data:image/{kind};base64,{}", base64(bytes))
}

pub fn set_retry_delay_s(attempt: u32) -> u32 {
    1u32.checked_shl(attempt.saturating_sub(1).min(5))
        .unwrap_or(32)
        .min(30)
}
pub fn outbox_backoff_ms(attempt: u32) -> i64 {
    (1000i64 << attempt.saturating_sub(1).min(10)).min(600_000)
}
/// MC-MG13 §3 (card I1 = b): a completion marks the time inaccurate only when the status read at
/// delivery shows an open Photography step that nobody ever worked on (`pending`) and no task
/// work on the item was accepted from this Mac.
pub fn mark_wanted(status: &ItemStatus, untracked: bool) -> bool {
    status.status == StepStatus::Open && status.step_state == Some(StepState::Pending) && untracked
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
    fn mgcb_c8_shooting_value_table() {
        use crate::domain::work::Photographer;
        let a = Photographer {
            worker_id: "wrk-a".into(),
            username: "A".into(),
        };
        let b = Photographer {
            worker_id: "wrk-b".into(),
            username: "B".into(),
        };
        let base = WorkSettings {
            enabled: false,
            server: String::new(),
            wake_server: String::new(),
            photographers: vec![],
            current: None,
            pause_reason: None,
            idle_minutes: 10,
        };
        for (listed, current, expected) in [
            (vec![], None, None),
            (vec![a.clone()], None, Some("wrk-a")),
            (vec![a.clone(), b.clone()], None, None),
            (vec![a.clone(), b.clone()], Some("wrk-b"), Some("wrk-b")),
            (vec![a.clone()], Some("wrk-b"), Some("wrk-a")),
            (vec![a.clone(), b.clone()], Some("unknown"), None),
        ] {
            let settings = WorkSettings {
                photographers: listed,
                current: current.map(str::to_owned),
                ..base.clone()
            };
            assert_eq!(shooting(&settings).as_deref(), expected, "{current:?}");
        }
    }
    #[test]
    fn mgcb_c2_launch_take_over_value_table() {
        use crate::domain::work::{CurrentActivity, WorkKind};
        let current = CurrentActivity {
            kind: WorkKind::Task,
            supplier_id: None,
            work_ref: None,
            session_ref: None,
        };
        for (owner, running, previous, expected) in [
            (Some("psm-i1"), true, Some("psm-i1"), true),
            (Some("psm-i1"), true, Some("psm-other"), false),
            (Some("psm-i1"), true, Some(""), false),
            (Some("psm-i1"), true, None, false),
            (Some("psm-i1"), false, Some("psm-i1"), false),
            (None, true, Some("psm-i1"), false),
        ] {
            let state = ActivityState {
                owner_instance_id: owner.map(str::to_owned),
                current: running.then_some(current.clone()),
                ended: None,
            };
            assert_eq!(
                launch_take_over(&state, previous),
                expected,
                "{owner:?} {running} {previous:?}"
            );
        }
    }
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
    fn status(status: StepStatus, step_state: Option<StepState>) -> ItemStatus {
        ItemStatus {
            status,
            step_state,
            work_ref: Some("tsp_9".into()),
            completed_before: false,
        }
    }
    #[test]
    fn mg7_c8_mark_wanted() {
        use StepState::*;
        use StepStatus::*;
        // C8(a): an open step never worked on, never tracked here.
        assert!(mark_wanted(&status(Open, Some(Pending)), true));
        // C8(b): worked steps are never marked.
        assert!(!mark_wanted(&status(Open, Some(Working)), true));
        assert!(!mark_wanted(&status(Open, Some(Paused)), true));
        // C8(c): tracked here.
        assert!(!mark_wanted(&status(Open, Some(Pending)), false));
        // C8(d): not open.
        assert!(!mark_wanted(&status(Addable, None), true));
        assert!(!mark_wanted(&status(Unavailable, None), true));
        assert!(!mark_wanted(&status(Open, None), true));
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
    fn hit(sku: Option<&str>, code: Option<&str>) -> SupplierHit {
        SupplierHit {
            supplier_id: "h".into(),
            sku: sku.map(Into::into),
            barcode: code.map(Into::into),
            category: None,
            preview: None,
        }
    }
    fn row(sku: Option<&str>, code: Option<&str>) -> FoldRow {
        FoldRow {
            sku: sku.map(Into::into),
            barcode: code.map(Into::into),
        }
    }
    #[test]
    fn mg6_c6a_folds_by_sku_or_barcode() {
        let r = fold(
            &[
                hit(Some("PSMT-01"), Some("PSMA-01")),
                hit(None, Some("PSMA-02")),
            ],
            &[row(Some("PSMT-01"), None)],
            &[row(Some("X"), Some("PSMA-02"))],
        );
        assert_eq!(
            r,
            FoldResult {
                folded: vec![(FoldTarget::Mac(0), 0), (FoldTarget::Shop(0), 1)],
                left: vec![]
            }
        );
    }
    #[test]
    fn mg6_c6b_byte_for_byte() {
        let r = fold(
            &[hit(Some("PSMT-01"), None)],
            &[row(Some("psmt-01"), None)],
            &[],
        );
        assert_eq!(r.folded, vec![]);
        assert_eq!(r.left, vec![0]);
    }
    #[test]
    fn mg6_c6c_a_contradiction() {
        let r = fold(
            &[hit(Some("PSMT-01"), Some("PSMA-01"))],
            &[row(Some("PSMT-01"), Some("PSMA-09"))],
            &[],
        );
        assert_eq!(r.folded, vec![]);
        assert_eq!(r.left, vec![0]);
    }
    #[test]
    fn mg6_c6d_mac_first_one_per_row() {
        let both = fold(
            &[hit(Some("PSMT-01"), None)],
            &[row(Some("PSMT-01"), None)],
            &[row(Some("PSMT-01"), None)],
        );
        assert_eq!(both.folded, vec![(FoldTarget::Mac(0), 0)]);
        let two = fold(
            &[
                hit(Some("PSMT-01"), None),
                hit(Some("PSMT-07"), None),
                hit(None, Some("PSMA-01")),
            ],
            &[row(Some("PSMT-01"), Some("PSMA-01"))],
            &[],
        );
        assert_eq!(two.folded, vec![]);
        assert_eq!(two.left, vec![0, 1, 2], "neither folds; Manager's order");
    }
    #[test]
    fn mg6_c10a_data_url() {
        assert_eq!(
            data_url(b"\xff\xd8\xffab"),
            "data:image/jpeg;base64,/9j/YWI="
        );
        assert_eq!(
            data_url(&[0x89, b'P', b'N', b'G', 1]),
            "data:image/png;base64,iVBORwE="
        );
        assert_eq!(data_url(b"Ma"), "data:image/jpeg;base64,TWE=");
        assert_eq!(data_url(b"Man"), "data:image/jpeg;base64,TWFu");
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
