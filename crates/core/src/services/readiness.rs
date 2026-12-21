//! The photographer's native development readiness report (10K ND12; master plan PC-9).
//! It observes work and the owner's comparison mark; it never changes the development source.
use crate::{
    Result,
    domain::develop::{
        CalibrationReadiness, CameraBaseline, DevelopCoverage, DevelopMeasure, LookApproval,
        Readiness, TimingReadiness,
    },
    events::AppEvent,
    ports::{clock::Clock, develop::DevelopStore, events::EventSink},
};
use chrono::{DateTime, Local, Utc};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

/// Nearest-rank 95th percentile; no interpolation between observed renders.
pub fn p95(values: &[i64]) -> Option<i64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    Some(sorted[(sorted.len() * 95).div_ceil(100) - 1])
}

pub fn summarise(
    measures: &[DevelopMeasure],
    baseline: Option<&CameraBaseline>,
    camera_key: Option<String>,
    mark: Option<i64>,
    now: i64,
) -> Readiness {
    let developed = measures
        .iter()
        .filter(|m| m.kind == "arrival_preview")
        .count();
    let failed = measures
        .iter()
        .filter(|m| m.kind == "develop_failed")
        .count();
    let today =
        DateTime::<Utc>::from_timestamp_millis(now).map(|d| d.with_timezone(&Local).date_naive());
    let days: HashSet<_> = measures
        .iter()
        .filter(|m| m.kind == "arrival_preview")
        .filter_map(|m| DateTime::<Utc>::from_timestamp_millis(m.at))
        .map(|d| d.with_timezone(&Local).date_naive())
        .filter(|day| today.is_none_or(|today| *day <= today))
        .collect();
    let nd1 = DevelopCoverage {
        developed,
        failed,
        days_covered: days.len(),
        passed: developed >= 500 && days.len() >= 14 && failed == 0,
    };
    let mean = baseline.and_then(|b| b.delta_e_mean);
    let max = baseline.and_then(|b| b.delta_e_max);
    let nd2 = CalibrationReadiness {
        camera_key,
        delta_e_mean: mean,
        delta_e_max: max,
        passed: mean.is_some_and(|v| v <= 2.0) && max.is_some_and(|v| v <= 4.0),
        message: baseline.is_none().then(|| "not calibrated yet".into()),
    };
    let nd3 = LookApproval {
        approved: mark.is_some(),
        approved_at: mark,
    };
    let sample = |kind: &str| -> Vec<i64> {
        measures
            .iter()
            .rev()
            .filter(|m| m.kind == kind)
            .take(200)
            .map(|m| m.ms)
            .collect()
    };
    let arrival = sample("arrival_preview");
    let interactive = sample("interactive");
    let output = sample("output");
    let a = p95(&arrival);
    let i = p95(&interactive);
    let o = p95(&output);
    let nd4 = TimingReadiness {
        arrival_p95_ms: a,
        interactive_p95_ms: i,
        output_p95_ms: o,
        samples: [arrival.len(), interactive.len(), output.len()],
        passed: [arrival.len(), interactive.len(), output.len()]
            .iter()
            .all(|n| *n >= 20)
            && a.is_some_and(|v| v <= 2000)
            && i.is_some_and(|v| v <= 150)
            && o.is_some_and(|v| v <= 3000),
    };
    let ready = nd1.passed && nd2.passed && nd3.approved && nd4.passed;
    Readiness {
        ready,
        nd1,
        nd2,
        nd3,
        nd4,
        cleanup_p95_ms: p95(&sample("studio_cleanup")),
    }
}

pub struct ReadinessService {
    store: Arc<dyn DevelopStore>,
    events: Arc<dyn EventSink>,
    clock: Arc<dyn Clock>,
    change: Mutex<()>,
}

impl ReadinessService {
    pub fn new(
        store: Arc<dyn DevelopStore>,
        events: Arc<dyn EventSink>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            events,
            clock,
            change: Mutex::new(()),
        }
    }

    pub fn get(&self) -> Result<Readiness> {
        let camera = self.store.newest_native_camera()?;
        let baseline = match &camera {
            Some(key) => self.store.baseline(key, None)?,
            None => None,
        };
        Ok(summarise(
            &self.store.develop_measures()?,
            baseline.as_ref(),
            camera,
            self.store.look_approval()?,
            self.clock.now_ms(),
        ))
    }

    pub fn record(&self, kind: &str, ms: i64) -> Result<()> {
        let _guard = self.change.lock().unwrap();
        let before = self.get()?;
        self.store.record_develop_measure(&DevelopMeasure {
            kind: kind.into(),
            ms: ms.max(0),
            at: self.clock.now_ms(),
        })?;
        self.announce(&before)
    }

    pub fn mark_look_approved(&self, on: bool) -> Result<Readiness> {
        let _guard = self.change.lock().unwrap();
        let before = self.get()?;
        self.store
            .set_look_approval(on.then(|| self.clock.now_ms()))?;
        self.announce(&before)?;
        self.get()
    }

    fn announce(&self, before: &Readiness) -> Result<()> {
        let after = self.get()?;
        if before.ready != after.ready
            || before.nd1.passed != after.nd1.passed
            || before.nd2.passed != after.nd2.passed
            || before.nd3.approved != after.nd3.approved
            || before.nd4.passed != after.nd4.passed
        {
            self.events.emit(AppEvent::ReadinessChanged);
        }
        Ok(())
    }

    /// A baseline write is owned by DevelopService; it supplies the report from before its
    /// transaction so the readiness event still marks the pass transition exactly once.
    pub fn announce_from(&self, before: &Readiness) -> Result<()> {
        self.announce(before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::develop::{Calibration, CameraBaseline};
    use chrono::{Duration, TimeZone};

    fn stamp(day: i64) -> i64 {
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0)
            .unwrap()
            .timestamp_millis()
            + Duration::days(day).num_milliseconds()
    }
    fn measures(kind: &str, count: usize, day: i64, ms: i64) -> Vec<DevelopMeasure> {
        (0..count)
            .map(|_| DevelopMeasure {
                kind: kind.into(),
                ms,
                at: stamp(day),
            })
            .collect()
    }
    fn baseline(mean: Option<f64>, max: Option<f64>) -> CameraBaseline {
        CameraBaseline {
            camera_key: "Sony/A7R V".into(),
            rev: 1,
            calibration: Calibration {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                lut_digest: None,
            },
            tone_curve: vec![],
            chart_edition: "test".into(),
            delta_e_mean: mean,
            delta_e_max: max,
            created_at: None,
        }
    }
    fn report(measures: &[DevelopMeasure], baseline: Option<&CameraBaseline>) -> Readiness {
        summarise(
            measures,
            baseline,
            Some("Sony/A7R V".into()),
            Some(stamp(1)),
            stamp(14),
        )
    }

    #[test]
    fn c2a_coverage_needs_files_days_and_no_failure() {
        let all: Vec<_> = (0..500)
            .map(|i| DevelopMeasure {
                kind: "arrival_preview".into(),
                ms: 1,
                at: stamp(i % 14),
            })
            .collect();
        assert!(!report(&all[..499], None).nd1.passed);
        assert!(
            !report(
                &all.iter()
                    .map(|m| DevelopMeasure {
                        at: stamp((m.at - stamp(0)) / 86_400_000 % 13),
                        ..m.clone()
                    })
                    .collect::<Vec<_>>(),
                None
            )
            .nd1
            .passed
        );
        let mut failed = all.clone();
        failed.push(DevelopMeasure {
            kind: "develop_failed".into(),
            ms: 0,
            at: stamp(14),
        });
        assert!(!report(&failed, None).nd1.passed);
        assert!(report(&all, None).nd1.passed);
    }

    #[test]
    fn c2b_calibration_thresholds_and_missing() {
        assert!(
            report(&[], Some(&baseline(Some(2.0), Some(4.0))))
                .nd2
                .passed
        );
        assert!(
            !report(&[], Some(&baseline(Some(2.1), Some(3.0))))
                .nd2
                .passed
        );
        assert!(
            !report(&[], Some(&baseline(Some(1.0), Some(4.1))))
                .nd2
                .passed
        );
        assert!(!report(&[], None).nd2.passed);
        assert_eq!(
            report(&[], None).nd2.message.as_deref(),
            Some("not calibrated yet")
        );
    }

    #[test]
    fn c2c_p95_threshold_and_sample_floor() {
        let mut all = measures("arrival_preview", 200, 1, 2000);
        all.extend(measures("interactive", 20, 1, 150));
        all.extend(measures("output", 20, 1, 3000));
        assert!(report(&all, None).nd4.passed);
        all[189].ms = 2001;
        all[190].ms = 2001;
        all[191].ms = 2001;
        all[192].ms = 2001;
        all[193].ms = 2001;
        all[194].ms = 2001;
        all[195].ms = 2001;
        all[196].ms = 2001;
        all[197].ms = 2001;
        all[198].ms = 2001;
        all[199].ms = 2001;
        assert!(!report(&all, None).nd4.passed);
        // Every p95 passes; only the arrival samples fall one short of the floor.
        let mut floor = measures("arrival_preview", 20, 1, 1000);
        floor.extend(measures("interactive", 20, 1, 150));
        floor.extend(measures("output", 20, 1, 3000));
        assert!(report(&floor, None).nd4.passed);
        floor.remove(0);
        assert!(!report(&floor, None).nd4.passed);
    }

    #[test]
    fn c2d_nearest_rank_p95() {
        assert_eq!(p95(&(1..=100).collect::<Vec<_>>()), Some(95));
    }
}
