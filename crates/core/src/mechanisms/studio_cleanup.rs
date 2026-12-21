//! Book `10L`'s studio clean-up in code (`studio_cleanup`; master plan §3 "Two words": never the
//! storage clearing of `mechanisms/cleanup.rs`). SC1: MC-SR7 §1 (`arm_state`) and §5
//! (`current_plate`).
use crate::domain::studio::{ArmEnd, Plate, PlateArm, PlateId, PlateKind};

/// MC-SR7 §1: an arm ends 10 minutes after it was written.
pub const PLATE_ARM_MS: i64 = 600_000;

/// An arm at a moment: still armed, or ended and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmState {
    Armed,
    Ended(ArmEnd),
}

/// MC-SR7 §1 at `now`, with `active_session` the session active then: an arm ends at the first of
/// "an exposure consumed it", "10 minutes passed", Cancel and "the active session changed". A
/// recorded end wins; otherwise 10 minutes (`now − armed_at ≥ PLATE_ARM_MS`), then a different
/// active session (the store also writes that end at the switch; this is the second guard).
pub fn arm_state(arm: &PlateArm, now: i64, active_session: Option<i64>) -> ArmState {
    if let Some(reason) = arm.ended_by {
        return ArmState::Ended(reason);
    }
    if now - arm.armed_at >= PLATE_ARM_MS {
        return ArmState::Ended(ArmEnd::Expired);
    }
    if active_session != Some(arm.session_id) {
        return ArmState::Ended(ArmEnd::Session);
    }
    ArmState::Armed
}

/// MC-SR7 §5 (N14): the set's current wide plate among `plates` (one set's rows): the newest
/// non-superseded row of kind `wide`, by capture time, then id.
pub fn current_plate(plates: &[Plate]) -> Option<PlateId> {
    plates
        .iter()
        .filter(|p| p.kind == PlateKind::Wide && p.superseded_by.is_none())
        .max_by_key(|p| (p.captured_at, p.id))
        .map(|p| p.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm(ended_by: Option<ArmEnd>) -> PlateArm {
        PlateArm {
            id: 1,
            set_id: 1,
            session_id: 7,
            armed_at: 1_000,
            ended_at: ended_by.map(|_| 2_000),
            ended_by,
        }
    }

    fn plate(id: PlateId, kind: PlateKind, captured_at: i64, superseded_by: Option<i64>) -> Plate {
        Plate {
            id,
            set_id: 1,
            shot_key: None,
            kind,
            file: format!("plates/1/{id}.arw"),
            raw_hash: "h".into(),
            camera_key: None,
            focal_mm: None,
            captured_at,
            superseded_by,
        }
    }

    /// SC1·C1(c): 9 min 59 s after arming → armed; 10 min → ended `expired`.
    #[test]
    fn mc_sr7_arm_expires_at_ten_minutes() {
        let a = arm(None);
        assert_eq!(arm_state(&a, 1_000 + 599_000, Some(7)), ArmState::Armed);
        assert_eq!(
            arm_state(&a, 1_000 + 600_000, Some(7)),
            ArmState::Ended(ArmEnd::Expired)
        );
    }

    /// SC1·C1(c): Cancel → ended `cancel`; another session active → ended `session`; an arm consumed
    /// by an exposure → ended `exposure` (a recorded end wins over the clock and the session).
    #[test]
    fn mc_sr7_arm_ends_by_cancel_session_and_exposure() {
        assert_eq!(
            arm_state(&arm(Some(ArmEnd::Cancel)), 1_500, Some(7)),
            ArmState::Ended(ArmEnd::Cancel)
        );
        assert_eq!(
            arm_state(&arm(None), 1_500, Some(8)),
            ArmState::Ended(ArmEnd::Session)
        );
        assert_eq!(
            arm_state(&arm(None), 1_500, None),
            ArmState::Ended(ArmEnd::Session)
        );
        assert_eq!(
            arm_state(&arm(Some(ArmEnd::Exposure)), 700_000, Some(8)),
            ArmState::Ended(ArmEnd::Exposure)
        );
    }

    /// SC1·C5(a): two wide plates, the second newer and the first superseded by it → the second.
    #[test]
    fn mc_sr7_current_plate_is_the_newest_non_superseded_wide() {
        let plates = [
            plate(1, PlateKind::Wide, 100, Some(2)),
            plate(2, PlateKind::Wide, 200, None),
        ];
        assert_eq!(current_plate(&plates), Some(2));
    }

    /// MC-SR7 §5: kind `shot` is never the wide plate; equal capture times → the higher id; none →
    /// `None`.
    #[test]
    fn mc_sr7_current_plate_ignores_shot_kind_and_breaks_ties_by_id() {
        let plates = [
            plate(3, PlateKind::Shot, 900, None),
            plate(4, PlateKind::Wide, 100, None),
            plate(5, PlateKind::Wide, 100, None),
        ];
        assert_eq!(current_plate(&plates), Some(5));
        assert_eq!(current_plate(&plates[..1]), None);
        assert_eq!(current_plate(&[]), None);
    }
}
