/**
 * CR6 PB (master_plan_corrections §5 PB): the phone's playout buffer. Frames arrive in clumps over
 * Wi-Fi although the camera took them evenly; the Mac stamps each one (`capturedAtMs`), so the phone
 * shows them at their capture spacing again, holding none longer than `PLAYOUT_DELAY_MS` after its
 * arrival. After a stall the newest due frame wins (the burst is not replayed); a new demand
 * generation empties the buffer and its first frame shows at once.
 */
import type { Frame } from './socket';

/** PB2: the most a frame is held after its arrival (a constant, never adapted). */
export const PLAYOUT_DELAY_MS = 150;
/** PB1: how long an arrival's transit sample counts towards the base. */
export const PLAYOUT_WINDOW_MS = 2_000;

type Held = { frame: Frame; due: number };

export class Playout {
  /** `(arrival, transit)` of the frames pushed in the last `PLAYOUT_WINDOW_MS`. */
  private samples: { arrival: number; transit: number }[] = [];
  /** Buffered frames in push (= `seq`) order, each with its due time fixed at push. */
  private held: Held[] = [];
  private gen: number | null = null;

  /** PB1: a frame the PH7 filter accepted, arriving at `now`. */
  push(frame: Frame, now: number): void {
    // PB4: a frame of another generation starts the buffer over (the caller also resets on demand).
    if (this.gen !== null && frame.gen !== this.gen) this.reset();
    this.gen = frame.gen;
    this.samples = this.samples.filter(sample => sample.arrival >= now - PLAYOUT_WINDOW_MS);
    const transit = now - frame.capturedAtMs;
    const first = this.samples.length === 0;
    this.samples.push({ arrival: now, transit });
    // PB2: `transit ≥ base`, so `due ≤ now + PLAYOUT_DELAY_MS`.
    const base = Math.min(...this.samples.map(sample => sample.transit));
    this.held.push({ frame, due: first ? now : frame.capturedAtMs + base + PLAYOUT_DELAY_MS });
  }

  /** PB3: the newest buffered frame that is due; it and every older buffered frame leave the buffer. */
  take(now: number): Frame | null {
    let newest = -1;
    this.held.forEach((held, index) => {
      if (held.due <= now) newest = index;
    });
    if (newest < 0) return null;
    const frame = this.held[newest].frame;
    this.held = this.held.slice(newest + 1);
    return frame;
  }

  /** When the next buffered frame is due, or `null` with nothing buffered. */
  nextDue(): number | null {
    return this.held.length === 0 ? null : Math.min(...this.held.map(held => held.due));
  }

  /** PB4: empties the buffer and the window. */
  reset(): void {
    this.samples = [];
    this.held = [];
    this.gen = null;
  }
}
