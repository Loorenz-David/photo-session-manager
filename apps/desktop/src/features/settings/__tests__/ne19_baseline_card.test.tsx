/**
 * NE19·C1 (`plans/NE19_chart_card.md`; book `10K` §Design 4, NS3): the Camera baseline card — per camera "Not
 * calibrated" or "Calibrated <date> · ΔE mean … · max …", and **Calibrate from chart…**. The looks service is mocked;
 * the card reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/looks', () => ({ baselinesList: vi.fn(), chartMeasure: vi.fn(), chartConfirm: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { baselinesList, type Baseline } from '@/services/looks';
import { BaselineCard } from '../looks/BaselineCard';

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const IDENTITY: Baseline['matrix'] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
/** 21 December 2026, 10:00 UTC. */
const SAVED_AT = Date.UTC(2026, 11, 21, 10, 0, 0);

describe('NE19·C1 the Camera baseline card', () => {
  it('ne19_c1a_a_camera_without_a_measurement_reads_not_calibrated_and_one_with_reads_its_date_and_delta_e', async () => {
    vi.mocked(baselinesList).mockResolvedValue([
      { camera_key: 'SONY|ILCE-7RM5', rev: 2, matrix: IDENTITY, chart_edition: '2014', delta_e_mean: 1.4, delta_e_max: 3.2, created_at: SAVED_AT },
      { camera_key: 'SONY|ZV-E10', rev: 1, matrix: IDENTITY, chart_edition: '2014', delta_e_mean: null, delta_e_max: null, created_at: SAVED_AT },
    ]);
    render(<BaselineCard />);
    const calibrated = await screen.findByRole('listitem', { name: 'SONY ILCE-7RM5' });
    const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(SAVED_AT);
    expect(within(calibrated).getByText(`Calibrated ${date} · ΔE mean 1.4 · max 3.2`)).toBeInTheDocument();
    const notCalibrated = screen.getByRole('listitem', { name: 'SONY ZV-E10' });
    expect(within(notCalibrated).getByText('Not calibrated')).toBeInTheDocument();
    expect(within(notCalibrated).queryByText(/ΔE/)).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Calibrate from chart…' })).toBeEnabled();
    expect(screen.getByText("The camera's colour is set here, never inside a look.")).toBeInTheDocument();
  });

  it('ne19_c1a_no_baseline_at_all_still_offers_calibrate_from_chart', async () => {
    vi.mocked(baselinesList).mockResolvedValue([]);
    render(<BaselineCard />);
    expect(await screen.findByText("No camera baseline yet. Photos are developed with the camera's own neutral colour.")).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Calibrate from chart…' })).toBeEnabled();
    expect(screen.queryByRole('listitem')).not.toBeInTheDocument();
  });
});
