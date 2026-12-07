/**
 * CR6 CK2 (master_plan_corrections §5 CK): the phone's view of the Mac's clock. The phone sends
 * `{"type":"clock","t":<Date.now()>}`; the Mac answers with its own time (`mac_ms`). The offset of the
 * sample with the smallest round trip (error at most half of it) turns a frame's `capturedAtMs`
 * (Mac clock) into its age when drawn on this phone.
 */

/** A reply later than this is ignored (its round trip says too little). */
const MAX_RTT_MS = 5_000;
/** The answered samples kept. */
const SAMPLES = 4;
/** Requests remembered while unanswered. */
const PENDING = 16;

export class ClockSync {
  private pending: number[] = [];
  private samples: { rtt: number; offset: number }[] = [];

  /** The request to send at `now`. */
  request(now: number): { type: 'clock'; t: number } {
    const t = Math.round(now);
    this.pending.push(t);
    if (this.pending.length > PENDING) this.pending.shift();
    return { type: 'clock', t };
  }

  /** The Mac's answer to request `t`, read at `now`. */
  reply(t: number, macMs: number, now: number): void {
    const index = this.pending.indexOf(t);
    if (index < 0 || !Number.isFinite(macMs)) return;
    this.pending.splice(index, 1);
    const rtt = now - t;
    if (rtt < 0 || rtt > MAX_RTT_MS) return;
    this.samples.push({ rtt, offset: macMs - (t + rtt / 2) });
    if (this.samples.length > SAMPLES) this.samples.shift();
  }

  /** Mac clock − phone clock, from the sample with the smallest round trip; `null` before any. */
  offset(): number | null {
    if (this.samples.length === 0) return null;
    return this.samples.reduce((best, sample) => (sample.rtt < best.rtt ? sample : best)).offset;
  }
}
