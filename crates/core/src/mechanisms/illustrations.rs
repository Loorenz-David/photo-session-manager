//! Which dimension drawings a publish sends (ID4, master plan §5 PB.1; 08D §10, HD2).
//!
//! `state` is the illustration's stored state, `None` for a view without a row yet (`waiting`).
//! "A WebP exists" is the caller's part of PB.1: a row without a WebP is never sent.
use crate::domain::illustration::IllustrationState;

/// PA1: both delivered states are sent when their WebP exists. `waiting` (MC-DI12): the view is
/// not set up or lacks a measurement, so its drawing is kept but not sent.
pub fn sendable(state: Option<IllustrationState>, has_webp: bool, waiting: bool) -> bool {
    has_webp
        && !waiting
        && matches!(
            state,
            Some(IllustrationState::ToCheck | IllustrationState::NeedsCheck)
        )
}

/// PA1: any existing drawing that cannot be sent is not ready; removed and views without a
/// drawing count as none.
pub fn not_ready(state: Option<IllustrationState>, has_webp: bool, waiting: bool) -> bool {
    !sendable(state, has_webp, waiting) && !matches!(state, None | Some(IllustrationState::Removed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use IllustrationState as S;

    /// CR42·C1 and re-derived ID4·C6(a): every state with and without a WebP; re-derived again by
    /// DS6 (MC-DI12): a delivered drawing whose view waits is not ready instead of sent.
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
            for (has_webp, waiting) in [(false, false), (false, true), (true, false), (true, true)]
            {
                let ready =
                    has_webp && !waiting && matches!(state, Some(S::ToCheck | S::NeedsCheck));
                let pending = !ready && !matches!(state, None | Some(S::Removed));
                assert_eq!(
                    sendable(state, has_webp, waiting),
                    ready,
                    "{state:?} webp={has_webp} waiting={waiting}"
                );
                assert_eq!(
                    not_ready(state, has_webp, waiting),
                    pending,
                    "{state:?} webp={has_webp} waiting={waiting}"
                );
            }
        }
    }
}
