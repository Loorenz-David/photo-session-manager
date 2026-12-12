import { describe, expect, it } from 'vitest';
import { measuringChanged, tapeCandidatesChanged, tapeChanged } from '../bridge';
import { qk } from '../keys';
import { windowClient } from '../client';
import type { MeasuringSnapshot, TapeCandidate, TapeState } from '@/services/measuring';

describe('MT1 window bridge', () => {
  it('mt1_c18c_keeps_the_highest_measuring_revision_and_whole_tape_state', () => {
    const snapshot = (rev: number): MeasuringSnapshot => ({ rev, run: null, closed: { run_id: rev, why: 'done' } });
    const client = windowClient();
    measuringChanged(snapshot(5));
    expect(client.getQueryData(qk.measuring())).toEqual(snapshot(5));
    measuringChanged(snapshot(4));
    expect(client.getQueryData(qk.measuring())).toEqual(snapshot(5));
    measuringChanged(snapshot(6));
    expect(client.getQueryData(qk.measuring())).toEqual(snapshot(6));

    const first: TapeState = { status: 'connected', battery: 82, name: 'T1M', device_id: 'a1b2c3d4e5f60708', note: null, text: 'Connected' };
    tapeChanged(first);
    expect(client.getQueryData(qk.tape())).toEqual(first);
    const second: TapeState = { status: 'needs_action', reason: 'bluetooth_off', battery: null, name: 'T1M', device_id: 'a1b2c3d4e5f60708', note: null, text: 'Turn Bluetooth on' };
    tapeChanged(second);
    expect(client.getQueryData(qk.tape())).toEqual(second);

    const candidates: TapeCandidate[] = [{ device_id: '00000000000000d1', name: 'Development tape', model: 'T1M 16 ft', battery: 100, keyboard_mode: false }];
    tapeCandidatesChanged(candidates);
    expect(client.getQueryData(qk.tapeCandidates())).toEqual(candidates);
  });
});
