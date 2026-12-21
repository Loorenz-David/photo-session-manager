import { reads, useWindowQuery } from '@/lib/query';
import type { Baseline } from '@/services/looks';

/** The card's words (book `10K` NS3, §Design 4). */
export const BASELINE_TEXTS = {
  title: 'Camera baseline',
  none: "No camera baseline yet. Photos are developed with the camera's own neutral colour.",
  notCalibrated: 'Not calibrated',
  perCamera: 'Per camera, never inside a look.',
};

/** A camera key ("SONY|ILCE-7RM5") as its name ("SONY ILCE-7RM5"). */
export function cameraName(key: string): string {
  return key.split('|').join(' ');
}

/** "ΔE mean 1.4 · max 3.2", or "Not calibrated" when the baseline carries no chart measurement. */
export function baselineLine(baseline: Baseline): string {
  if (baseline.delta_e_mean === null || baseline.delta_e_max === null) return BASELINE_TEXTS.notCalibrated;
  return `ΔE mean ${baseline.delta_e_mean.toFixed(1)} · max ${baseline.delta_e_max.toFixed(1)}`;
}

/**
 * NE11 Task 6 (10K §Design 4 "the Camera baseline card (per camera …; never inside a look)"): read-only here, one row per
 * camera in `baselinesList` (its name, revision, ΔE or "Not calibrated"). Calibrate from chart comes with NE19.
 */
export function BaselineCard() {
  const baselines = useWindowQuery(reads.baselines()).data;
  return <section className="sk-card" aria-label={BASELINE_TEXTS.title}>
    <span className="sk-item-list-title">{BASELINE_TEXTS.title}</span>
    {baselines !== undefined && baselines.length === 0 && <p className="sk-page-lead">{BASELINE_TEXTS.none}</p>}
    {baselines !== undefined && baselines.length > 0 && <ul className="sk-item-rows" aria-label="Cameras">
      {baselines.map(baseline => <li key={baseline.camera_key} className="sk-item">
        <span className="sk-item-text">
          <span className="sk-item-title">{cameraName(baseline.camera_key)}</span>
          <span className="sk-item-sub">{`Revision ${baseline.rev} · ${baselineLine(baseline)}`}</span>
        </span>
      </li>)}
    </ul>}
    <span className="sk-dialog-note">{BASELINE_TEXTS.perCamera}</span>
  </section>;
}
