/**
 * CR5 LM7 (master_plan_corrections §5 LM): the phone's own view of the live picture, sent to the Mac
 * every `REPORT_MS` as a `client_stats` text over the open socket (the Mac validates it, LM6, and logs
 * one `phone.client_stats` line). Counters only: nothing is sent per frame.
 */

/** One report per 10 s while the socket is open. */
export const REPORT_MS = 10_000;

/** LM6: the shape the Mac accepts (every key present). */
export type ClientStatsMessage = {
  type: 'client_stats';
  v: 1;
  window_ms: number;
  frames_rx: number;
  frames_drawn: number;
  gap_ms_avg: number | null;
  gap_ms_max: number | null;
  draw_ms_avg: number | null;
  draw_ms_max: number | null;
  hidden_ms: number;
  reconnects: { code: number; reason: string; down_ms: number }[];
  net: { type: string | null; downlink_mbps: number | null } | null;
  /** CR6 LM6a: how old the drawn frames were (Mac clock, through the `clock` offset); `null` without values. */
  age_ms_avg: number | null;
  age_ms_max: number | null;
  /**
   * CR12 DF4 (optional for the Mac, always sent here): the longest gap between frames received
   * (before the generation and sequence filter), how many of those gaps were ≥ 400 ms, and how many
   * draw gaps were (`gap_ms_max` is the longest draw gap).
   */
  rx_gap_ms_max?: number | null;
  rx_gaps_400?: number;
  gaps_400?: number;
};

/** `navigator.connection` where the browser offers it (Chrome on Android; nothing on Safari). */
export type Connection = { type?: unknown; downlink?: unknown } | null | undefined;

/** LM6 R11: the connection types the Mac accepts. */
const NET_TYPES = ['bluetooth', 'cellular', 'ethernet', 'mixed', 'none', 'other', 'unknown', 'wifi', 'wimax'];
/** LM6 R7/R8: the Mac's limits; a longer span is reported at the limit rather than rejected. */
const MAX_WINDOW_MS = 600_000;
const MAX_DOWN_MS = 86_400_000;
const MAX_FRAMES = 100_000;
const MAX_RECONNECTS = 8;
/** CK2: a frame's age is clamped to 0…600 000 ms. */
const MAX_AGE_MS = 600_000;
/** DF4: a gap this long or longer is a possible freeze. */
export const FREEZE_GAP_MS = 400;

/** One decimal, rounded half away from zero (LM0). */
function dec1(value: number): number {
  return (Math.sign(value) * Math.round(Math.abs(value) * 10)) / 10;
}
function ms(value: number): number {
  return Math.min(MAX_WINDOW_MS, Math.max(0, dec1(value)));
}
/** LM7: each character outside `[A-Za-z0-9_.-]` becomes `_`, cut to 32. */
function cleanReason(reason: string): string {
  return reason.replace(/[^A-Za-z0-9_.-]/g, '_').slice(0, 32);
}

export class ClientStatsCollector {
  /** Start of the window: the last report sent, or the socket's first open. */
  private windowStart: number | null = null;
  private framesRx = 0;
  private framesDrawn = 0;
  private drawSum = 0;
  private drawMax = 0;
  private gapCount = 0;
  private gapSum = 0;
  private gapMax = 0;
  private ageCount = 0;
  private ageSum = 0;
  private ageMax = 0;
  /** The last draw ever (the first draw after a report pairs with it). */
  private lastDrawAt: number | null = null;
  /** DF4: draw gaps ≥ 400 ms in the window. */
  private gaps400 = 0;
  /** DF4: the last frame received ever, and the window's receive gaps (as the draws'). */
  private lastRxAt: number | null = null;
  private rxGapCount = 0;
  private rxGapMax = 0;
  private rxGaps400 = 0;
  private hiddenMs = 0;
  private hiddenSince: number | null = null;
  private reconnects: { code: number; reason: string; down_ms: number }[] = [];
  private pendingClose: { code: number; reason: string; at: number } | null = null;

  /** A binary message that decodes as a frame at `at` (before the generation and sequence filter). */
  received(at: number): void {
    this.framesRx += 1;
    if (this.lastRxAt !== null) {
      const gap = at - this.lastRxAt;
      this.rxGapCount += 1;
      this.rxGapMax = Math.max(this.rxGapMax, gap);
      if (gap >= FREEZE_GAP_MS) this.rxGaps400 += 1;
    }
    this.lastRxAt = at;
  }

  /**
   * A frame reached the canvas at `at`; `drawMs` from decoding started to drawn; `ageMs` how old it
   * was (CK2), `null` while no clock offset is known.
   */
  drawn(drawMs: number, at: number, ageMs: number | null = null): void {
    this.framesDrawn += 1;
    if (ageMs !== null && Number.isFinite(ageMs)) {
      const age = Math.min(MAX_AGE_MS, Math.max(0, ageMs));
      this.ageCount += 1;
      this.ageSum += age;
      this.ageMax = Math.max(this.ageMax, age);
    }
    this.drawSum += drawMs;
    this.drawMax = Math.max(this.drawMax, drawMs);
    if (this.lastDrawAt !== null) {
      const gap = at - this.lastDrawAt;
      this.gapCount += 1;
      this.gapSum += gap;
      this.gapMax = Math.max(this.gapMax, gap);
      if (gap >= FREEZE_GAP_MS) this.gaps400 += 1;
    }
    this.lastDrawAt = at;
  }

  hidden(at: number): void {
    if (this.hiddenSince === null) this.hiddenSince = at;
  }

  visible(at: number): void {
    if (this.hiddenSince === null) return;
    this.hiddenMs += at - this.hiddenSince;
    this.hiddenSince = null;
  }

  /** The socket closed (not by `stop()` nor a revoke): reported once the next socket opens. */
  closed(code: number, reason: string, at: number): void {
    this.pendingClose = { code, reason: cleanReason(reason), at };
  }

  opened(at: number): void {
    if (this.windowStart === null) this.windowStart = at;
    if (this.pendingClose) {
      const { code, reason, at: closedAt } = this.pendingClose;
      this.pendingClose = null;
      this.reconnects.push({ code, reason, down_ms: Math.min(MAX_DOWN_MS, Math.max(0, Math.round(at - closedAt))) });
      if (this.reconnects.length > MAX_RECONNECTS) this.reconnects.splice(0, this.reconnects.length - MAX_RECONNECTS);
    }
  }

  /** The report for the window ending at `at`; the counters restart. */
  report(at: number, connection: Connection): ClientStatsMessage {
    const start = this.windowStart ?? at;
    if (this.hiddenSince !== null) {
      this.hiddenMs += at - this.hiddenSince;
      this.hiddenSince = at;
    }
    const type = typeof connection?.type === 'string' && NET_TYPES.includes(connection.type) ? connection.type : null;
    const downlink = typeof connection?.downlink === 'number' && Number.isFinite(connection.downlink)
      ? Math.min(10_000, Math.max(0, dec1(connection.downlink))) : null;
    const message: ClientStatsMessage = {
      type: 'client_stats',
      v: 1,
      window_ms: Math.min(MAX_WINDOW_MS, Math.max(0, Math.round(at - start))),
      frames_rx: Math.min(MAX_FRAMES, this.framesRx),
      frames_drawn: Math.min(MAX_FRAMES, this.framesDrawn),
      gap_ms_avg: this.gapCount ? ms(this.gapSum / this.gapCount) : null,
      gap_ms_max: this.gapCount ? ms(this.gapMax) : null,
      draw_ms_avg: this.framesDrawn ? ms(this.drawSum / this.framesDrawn) : null,
      draw_ms_max: this.framesDrawn ? ms(this.drawMax) : null,
      hidden_ms: Math.min(MAX_WINDOW_MS, Math.max(0, Math.round(this.hiddenMs))),
      reconnects: this.reconnects,
      net: connection ? { type, downlink_mbps: downlink } : null,
      age_ms_avg: this.ageCount ? ms(this.ageSum / this.ageCount) : null,
      age_ms_max: this.ageCount ? ms(this.ageMax) : null,
      rx_gap_ms_max: this.rxGapCount ? ms(this.rxGapMax) : null,
      rx_gaps_400: Math.min(MAX_FRAMES, this.rxGaps400),
      gaps_400: Math.min(MAX_FRAMES, this.gaps400),
    };
    this.windowStart = at;
    this.framesRx = 0;
    this.framesDrawn = 0;
    this.drawSum = 0;
    this.drawMax = 0;
    this.gapCount = 0;
    this.gapSum = 0;
    this.gapMax = 0;
    this.ageCount = 0;
    this.ageSum = 0;
    this.ageMax = 0;
    this.gaps400 = 0;
    this.rxGapCount = 0;
    this.rxGapMax = 0;
    this.rxGaps400 = 0;
    this.hiddenMs = 0;
    this.reconnects = [];
    return message;
  }
}
