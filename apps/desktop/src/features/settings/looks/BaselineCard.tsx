import { useState } from 'react';
import { QuietButton } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import type { Baseline } from '@/services/looks';
import { ChartDialog } from './ChartDialog';

/** The card's words (book `10K` NS3, §Design 4; NE19 task 1). */
export const BASELINE_TEXTS = {
  title: 'Camera baseline',
  none: "No camera baseline yet. Photos are developed with the camera's own neutral colour.",
  notCalibrated: 'Not calibrated',
  calibrate: 'Calibrate from chart…',
  note: "The camera's colour is set here, never inside a look.",
};

/** A camera key ("SONY|ILCE-7RM5") as its name ("SONY ILCE-7RM5"). */
export function cameraName(key: string): string {
  return key.split('|').join(' ');
}

/** The day a baseline was saved, in the Mac's own date style ("21 Dec 2026"). */
export function calibratedDate(ms: number): string {
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(ms);
}

/**
 * "Calibrated <date> · ΔE mean 1.4 · max 3.2" ("ΔE mean 1.4 · max 3.2" when the revision has no date), or
 * "Not calibrated" when the baseline carries no chart measurement.
 */
export function baselineLine(baseline: Baseline): string {
  if (baseline.delta_e_mean === null || baseline.delta_e_max === null) return BASELINE_TEXTS.notCalibrated;
  const figures = `ΔE mean ${baseline.delta_e_mean.toFixed(1)} · max ${baseline.delta_e_max.toFixed(1)}`;
  return baseline.created_at === null ? figures : `Calibrated ${calibratedDate(baseline.created_at)} · ${figures}`;
}

/**
 * NE11 Task 6, NE19 Task 1 (10K §Design 4 "the Camera baseline card (per camera, Calibrate from chart; never inside a
 * look)", NS3): one row per camera in `baselinesList` (its name and "Calibrated <date> · ΔE mean … · max …" or "Not
 * calibrated") and **Calibrate from chart…**, which opens the chart dialog (the camera comes from the chart photo).
 */
export function BaselineCard() {
  const baselines = useWindowQuery(reads.baselines()).data;
  const [calibrating, setCalibrating] = useState(false);
  return <section className="sk-card" aria-label={BASELINE_TEXTS.title}>
    <span className="sk-item-list-title">{BASELINE_TEXTS.title}</span>
    {baselines !== undefined && baselines.length === 0 && <p className="sk-page-lead">{BASELINE_TEXTS.none}</p>}
    {baselines !== undefined && baselines.length > 0 && <ul className="sk-item-rows" aria-label="Cameras">
      {baselines.map(baseline => <li key={baseline.camera_key} className="sk-item" aria-label={cameraName(baseline.camera_key)}>
        <span className="sk-item-text">
          <span className="sk-item-title">{cameraName(baseline.camera_key)}</span>
          <span className="sk-item-sub">{baselineLine(baseline)}</span>
        </span>
      </li>)}
    </ul>}
    <QuietButton style={{ alignSelf: 'flex-start' }} onClick={() => setCalibrating(true)}>{BASELINE_TEXTS.calibrate}</QuietButton>
    <span className="sk-dialog-note">{BASELINE_TEXTS.note}</span>
    <ChartDialog open={calibrating} onOpenChange={setCalibrating} />
  </section>;
}
