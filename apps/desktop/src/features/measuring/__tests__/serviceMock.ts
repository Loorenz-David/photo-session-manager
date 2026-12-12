import { vi } from 'vitest';
import type { MeasuringSnapshot, TapeCandidate, TapeState } from '@/services/measuring';

/** The handlers the window bridge registered on the mocked `on…Changed` exports (as `bridge.ts` tests drive them). */
export const measuringEvents = {
  measuring: [] as ((snapshot: MeasuringSnapshot) => void)[],
  tape: [] as ((state: TapeState) => void)[],
  candidates: [] as ((candidates: TapeCandidate[]) => void)[],
};

/** `vi.mock('@/services/measuring', async () => (await import('…/serviceMock')).measuringMock())`. */
export function measuringMock() {
  return {
    measuringGet: vi.fn(() => new Promise(() => undefined)),
    measuringOpen: vi.fn(), measuringClose: vi.fn(), measuringWindowLoaded: vi.fn(async () => undefined),
    measuringContinue: vi.fn(), measuringBack: vi.fn(), measuringChoose: vi.fn(), measuringType: vi.fn(), measuringCount: vi.fn(), measuringDone: vi.fn(),
    measuringProperties: vi.fn(() => new Promise(() => undefined)), measuringFieldSet: vi.fn(), measuringItemTypeSet: vi.fn(),
    tapeGet: vi.fn(() => new Promise(() => undefined)), tapeCandidates: vi.fn(() => new Promise(() => undefined)),
    tapeScan: vi.fn(async () => undefined), tapeReconnect: vi.fn(async () => undefined), tapeChoose: vi.fn(), tapeForget: vi.fn(), tapeDevPress: vi.fn(async () => undefined),
    measuringDrawingsGet: vi.fn(async () => ({ views: [] })), measuringStartOver: vi.fn(),
    onMeasuringChanged: vi.fn(async (handler: (snapshot: MeasuringSnapshot) => void) => { measuringEvents.measuring.push(handler); return () => undefined; }),
    onTapeChanged: vi.fn(async (handler: (state: TapeState) => void) => { measuringEvents.tape.push(handler); return () => undefined; }),
    onTapeCandidatesChanged: vi.fn(async (handler: (candidates: TapeCandidate[]) => void) => { measuringEvents.candidates.push(handler); return () => undefined; }),
  };
}

/** Sends a `measuring_changed` message to every registered handler. */
export function emitMeasuring(snapshot: MeasuringSnapshot): void {
  for (const handler of measuringEvents.measuring) handler(snapshot);
}

export function resetMeasuringEvents(): void {
  measuringEvents.measuring.length = 0;
  measuringEvents.tape.length = 0;
  measuringEvents.candidates.length = 0;
}
