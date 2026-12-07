//! Which dimension drawings a publish sends (ID4, master plan §5 PB.1; 08D §10, HD2).
//!
//! `state` is the illustration's stored state, `None` for a view without a row yet (`waiting`).
//! "A WebP exists" is the caller's part of PB.1: a row without a WebP is never sent.
use crate::domain::illustration::IllustrationState;

/// PB.1: state ∈ {`to_check`, `needs_check`} and (`approved` or (`!needs_approval` and state =
/// `to_check`)). A `needs_check` drawing is sent only once approved, whatever the setting.
pub fn sendable(state: Option<IllustrationState>, approved: bool, needs_approval: bool) -> bool {
    match state {
        Some(IllustrationState::ToCheck) => approved || !needs_approval,
        Some(IllustrationState::NeedsCheck) => approved,
        _ => false,
    }
}

/// PB.1: state ∈ {`to_check`, `needs_check`, `needs_points`} and not sendable (a drawing with a
/// missing line is never sent). `drawing`, `out_of_date`, `failed`, `removed`, waiting: neither.
pub fn not_checked(state: Option<IllustrationState>, approved: bool, needs_approval: bool) -> bool {
    matches!(
        state,
        Some(
            IllustrationState::ToCheck
                | IllustrationState::NeedsCheck
                | IllustrationState::NeedsPoints
        )
    ) && !sendable(state, approved, needs_approval)
}

#[cfg(test)]
mod tests {
    use super::*;
    use IllustrationState as S;

    /// ID4·C6(a): every state (the seven stored ones and waiting) × approved × needs_approval.
    #[test]
    fn id4_c6a_partition_of_every_state() {
        let states = [
            None,
            Some(S::Drawing),
            Some(S::NeedsPoints),
            Some(S::NeedsCheck),
            Some(S::ToCheck),
            Some(S::OutOfDate),
            Some(S::Failed),
            Some(S::Removed),
        ];
        for state in states {
            for approved in [false, true] {
                for needs_approval in [false, true] {
                    // PB.1 as written in the master plan.
                    let in_checkable = matches!(state, Some(S::ToCheck) | Some(S::NeedsCheck));
                    let expected_sendable = in_checkable
                        && (approved || (!needs_approval && state == Some(S::ToCheck)));
                    let expected_not_checked =
                        (in_checkable || state == Some(S::NeedsPoints)) && !expected_sendable;
                    let case = format!("{state:?} approved={approved} needs={needs_approval}");
                    assert_eq!(
                        sendable(state, approved, needs_approval),
                        expected_sendable,
                        "sendable {case}"
                    );
                    assert_eq!(
                        not_checked(state, approved, needs_approval),
                        expected_not_checked,
                        "not_checked {case}"
                    );
                    assert!(
                        !(sendable(state, approved, needs_approval)
                            && not_checked(state, approved, needs_approval)),
                        "{case}"
                    );
                }
            }
        }
        // The rows' named cases.
        assert!(!sendable(Some(S::NeedsPoints), true, false));
        assert!(!sendable(Some(S::NeedsCheck), false, false));
        assert!(sendable(Some(S::NeedsCheck), true, true));
        assert!(sendable(Some(S::ToCheck), false, false));
        assert!(!sendable(Some(S::ToCheck), false, true));
    }
}
