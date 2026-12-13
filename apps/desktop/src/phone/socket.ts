/**
 * The phone's WebSocket (master_plan_live §5 PH5, PH7): text messages in, demand out, live frames
 * accepted by generation and sequence, reconnect by the PH7 delays and by visibility.
 *
 * CR6 (master_plan_corrections §5 PB, CK, RV): accepted frames pass through a `Playout` before
 * `onFrame` (even spacing, at most 150 ms added); `clock` texts measure the Mac's clock so each drawn
 * frame's age is reported; a socket kept open while the screen was off is probed when it is shown
 * again and replaced at once if nothing answers within `PROBE_MS`.
 */
import { type MeasuringSnapshot, socketUrl, type TapeState } from './api';
import { ClockSync } from './clock';
import { Playout } from './playout';
import { ClientStatsCollector, type Connection, REPORT_MS } from './stats';

/** RV1: a socket shown again must hear from the Mac within this long, or it is replaced. */
export const PROBE_MS = 3_000;
/** RV1: the close the phone records for a socket it abandoned (a page may use 3000–4999). */
const STALE = { code: 4000, reason: 'stale' };

/** PH5 server → phone text messages. */
export type CameraMessage = {
  type: 'camera';
  status: string;
  live: 'live' | 'unavailable' | 'off';
  reason: string | null;
  exposure: { shutter: string; aperture: string; iso: string } | null;
};
export type FocusMessage = {
  type: 'focus';
  focus_id: string;
  outcome: 'focused' | 'not_focused' | 'no_report' | 'superseded' | 'refused' | 'failed';
  reason: string | null;
};
/** SY2: `rev` is the Mac's session revision when the report was written (absent from an older Mac). */
export type CaptureMessage = { type: 'capture'; capture_id: string; state: 'acknowledged' | 'exposed' | 'failed'; rev?: number };
export type ServerMessage =
  | { type: 'hello'; viewer_id: number }
  /** SY1: `rev` is the session revision this change was announced with (SY3 reads by it). */
  | { type: 'session'; session_id: number | null; rev: number }
  | CameraMessage
  | FocusMessage
  | CaptureMessage
  | { type: 'focus_frames'; frames: unknown[] }
  | { type: 'demand_ack'; gen: number }
  | { type: 'clock'; t: number; mac_ms: number }
  /** MT4 (MC-MT11): the whole run snapshot, at every change (never a delta). */
  | ({ type: 'measuring' } & MeasuringSnapshot)
  /** MT4 (MC-MT5): the tape's whole state. */
  | ({ type: 'tape' } & TapeState);

/** One live frame as the Mac sent it (PH5 binary message). */
export type Frame = { seq: number; gen: number; width: number; height: number; capturedAtMs: number; jpeg: Uint8Array };

const HEADER = 32;

/**
 * PH5: the 32-byte little-endian header (`PSMF`, version 1, flags, 2 reserved, `seq` u64, `gen` u32,
 * width u16, height u16, `captured_at_ms` i64), then the JPEG bytes. Anything else is not a frame.
 */
export function decodeFrame(buffer: ArrayBuffer): Frame | null {
  if (buffer.byteLength < HEADER) return null;
  const view = new DataView(buffer);
  const magic = String.fromCharCode(view.getUint8(0), view.getUint8(1), view.getUint8(2), view.getUint8(3));
  if (magic !== 'PSMF' || view.getUint8(4) !== 1) return null;
  return {
    seq: Number(view.getBigUint64(8, true)),
    gen: view.getUint32(16, true),
    width: view.getUint16(20, true),
    height: view.getUint16(22, true),
    capturedAtMs: Number(view.getBigInt64(24, true)),
    jpeg: new Uint8Array(buffer, HEADER),
  };
}

/** PH7: the wait before reconnect attempt `attempt` (0-based): 500, 1000, 2000, 4000, then every 4000 ms. */
export function reconnectDelay(attempt: number): number {
  return Math.min(4000, 500 * 2 ** Math.max(0, attempt));
}

export type SocketHandlers = {
  onMessage: (message: ServerMessage) => void;
  /** A frame of the current demand generation, newer than every frame accepted before it, when the playout releases it (PB). */
  onFrame: (frame: Frame) => void;
  /** PH7: the demand generation changed (hold, lock, unlock, release, visibility, reconnect). */
  onDemand: (gen: number) => void;
  /** The socket opened (first time and after every reconnect). */
  onOpen: () => void;
  /** The Mac closed the socket because this phone's pairing was removed (4401). */
  onRevoked: () => void;
};

/** PH1: the close code of a removed pairing. */
const REVOKED = 4401;

export class PhoneSocket {
  private socket: WebSocket | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private attempt = 0;
  private stopped = false;
  private live = false;
  private visible = document.visibilityState !== 'hidden';
  /** PH7: the demand generation, in memory only; 0 = no demand sent yet (the Mac's own start value). */
  private generation = 0;
  private lastSeq = -1;
  /** CR5 LM7: what this phone received and drew, reported every `REPORT_MS` while open. */
  private readonly stats = new ClientStatsCollector();
  private reportTimer: ReturnType<typeof setInterval> | null = null;
  /** CR6 PB: accepted frames wait here for their due time; one timer for the next one. */
  private readonly playout = new Playout();
  private playoutTimer: ReturnType<typeof setTimeout> | null = null;
  /** CR6 CK2: the Mac's clock as this phone sees it. */
  private readonly clock = new ClockSync();
  /** CR6 RV1: the probe of a socket shown again, until any message arrives on it. */
  private probe: { socket: WebSocket; timer: ReturnType<typeof setTimeout> } | null = null;
  private readonly onVisibility = () => this.visibility(document.visibilityState !== 'hidden');

  constructor(
    private readonly token: string,
    private readonly handlers: SocketHandlers,
  ) {}

  /** The current demand generation: a frame of any other generation is never accepted. */
  get gen(): number {
    return this.generation;
  }

  /** CR15 SF5: Mac clock − phone clock (CK2), `null` before the first `clock` answer. */
  clockOffset(): number | null {
    return this.clock.offset();
  }

  /** CR13 PL5 (c): the socket is open now (an action without an HTTP answer is sent again only then). */
  get open(): boolean {
    return this.socket !== null && this.socket.readyState === WebSocket.OPEN;
  }

  start(): void {
    document.addEventListener('visibilitychange', this.onVisibility);
    if (!this.visible) this.stats.hidden(Date.now());
    this.connect();
  }

  /** LM7: a frame reached the canvas; `drawMs` from decoding started to drawn; CK2: its age by the Mac's clock. */
  frameDrawn(drawMs: number, capturedAtMs?: number): void {
    const now = Date.now();
    const offset = this.clock.offset();
    const age = offset !== null && capturedAtMs !== undefined ? now + offset - capturedAtMs : null;
    this.stats.drawn(drawMs, now, age);
  }

  /** PB3: shows the newest due frame now; one timer for the next due one. */
  private release(): void {
    if (this.playoutTimer) clearTimeout(this.playoutTimer);
    this.playoutTimer = null;
    const now = Date.now();
    const frame = this.playout.take(now);
    if (frame) this.handlers.onFrame(frame);
    const next = this.playout.nextDue();
    if (next === null) return;
    this.playoutTimer = setTimeout(() => {
      this.playoutTimer = null;
      this.release();
    }, Math.max(0, next - now));
  }

  /** PB4: nothing buffered is shown any more. */
  private resetPlayout(): void {
    this.playout.reset();
    if (this.playoutTimer) clearTimeout(this.playoutTimer);
    this.playoutTimer = null;
  }

  private sendClock(socket: WebSocket): void {
    if (socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(this.clock.request(Date.now())));
  }

  private clearProbe(): void {
    if (this.probe) clearTimeout(this.probe.timer);
    this.probe = null;
  }

  private stopReports(): void {
    if (this.reportTimer) clearInterval(this.reportTimer);
    this.reportTimer = null;
  }

  stop(): void {
    this.stopped = true;
    document.removeEventListener('visibilitychange', this.onVisibility);
    this.stopReports();
    this.resetPlayout();
    this.clearProbe();
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    const socket = this.socket;
    this.socket = null;
    socket?.close();
  }

  /** PH7: showing Live changed (hold, lock, unlock, release): a new generation, sent when it differs. */
  setLive(live: boolean): void {
    if (live === this.live) return;
    this.live = live;
    this.demand();
  }

  private visibility(visible: boolean): void {
    if (visible === this.visible) return;
    this.visible = visible;
    if (visible) this.stats.visible(Date.now());
    else this.stats.hidden(Date.now());
    this.demand();
    if (!visible) {
      // PH7: no attempt while the screen is off.
      if (this.timer) clearTimeout(this.timer);
      this.timer = null;
    } else if (!this.socket && !this.stopped) {
      // PH7: back on screen with a closed socket: reconnect at once.
      this.attempt = 0;
      this.connect();
    } else if (this.socket?.readyState === WebSocket.OPEN && !this.stopped) {
      // RV1: an open socket may be dead after the screen was off: it must answer a probe in time.
      this.probeSocket(this.socket);
    }
  }

  /** RV1: a `clock` probe; no message on `socket` within `PROBE_MS` → abandon it and connect now. */
  private probeSocket(socket: WebSocket): void {
    this.clearProbe();
    this.sendClock(socket);
    const timer = setTimeout(() => {
      this.probe = null;
      if (this.socket !== socket || this.stopped) return;
      this.socket = null;
      this.stopReports();
      this.resetPlayout();
      socket.close(STALE.code, STALE.reason);
      this.stats.closed(STALE.code, STALE.reason, Date.now());
      if (this.timer) clearTimeout(this.timer);
      this.timer = null;
      this.attempt = 0;
      this.connect();
    }, PROBE_MS);
    this.probe = { socket, timer };
  }

  /** A new generation for the demand as it is now; sent if the socket is open (else on open). */
  private demand(): void {
    this.generation += 1;
    this.resetPlayout();
    this.handlers.onDemand(this.generation);
    this.send();
  }

  private send(): void {
    if (this.socket?.readyState !== WebSocket.OPEN) return;
    // Live is never demanded for a screen that is off (MC-LV2: live and visible).
    this.socket.send(JSON.stringify({ type: 'demand', gen: this.generation, live: this.live && this.visible, visible: this.visible }));
  }

  private connect(): void {
    if (this.stopped || this.socket) return;
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    const socket = new WebSocket(socketUrl(this.token));
    socket.binaryType = 'arraybuffer';
    this.socket = socket;
    /** LM7: only a socket that opened has a close worth reporting; a failed attempt keeps the drop's. */
    let opened = false;
    socket.onopen = () => {
      if (this.socket !== socket) return;
      opened = true;
      this.attempt = 0;
      // A new connection is a new viewer on the Mac: its frame numbers start over for this phone.
      this.lastSeq = -1;
      this.resetPlayout();
      // LM7: one report per REPORT_MS while this socket is open.
      this.stats.opened(Date.now());
      this.stopReports();
      this.reportTimer = setInterval(() => {
        if (this.socket !== socket || socket.readyState !== WebSocket.OPEN) return;
        const connection = (navigator as Navigator & { connection?: Connection }).connection;
        socket.send(JSON.stringify(this.stats.report(Date.now(), connection)));
        // CK2: a clock sample at each report tick.
        this.sendClock(socket);
      }, REPORT_MS);
      // PH7: on open the current demand goes out under a new generation. Before any demand was
      // made there is nothing to say: the Mac's viewer starts as "not showing Live".
      if (this.generation > 0) this.demand();
      // CK2: a clock sample on each open.
      this.sendClock(socket);
      this.handlers.onOpen();
    };
    socket.onmessage = event => {
      if (this.socket !== socket) return;
      // RV1: any message keeps a probed socket.
      if (this.probe?.socket === socket) this.clearProbe();
      if (typeof event.data === 'string') {
        let message: ServerMessage;
        try {
          message = JSON.parse(event.data) as ServerMessage;
        } catch {
          return;
        }
        if (message.type === 'clock') {
          this.clock.reply(message.t, message.mac_ms, Date.now());
          return;
        }
        this.handlers.onMessage(message);
        return;
      }
      const frame = decodeFrame(event.data as ArrayBuffer);
      if (frame) this.stats.received(Date.now());
      // PH7 (MC-LV1): only the current generation, and only newer than the last accepted.
      if (!frame || frame.gen !== this.generation || frame.seq <= this.lastSeq) return;
      this.lastSeq = frame.seq;
      // PB1: through the playout buffer; shown now if already due, else by its one timer.
      this.playout.push(frame, Date.now());
      this.release();
    };
    socket.onclose = event => {
      if (this.socket !== socket) return;
      this.socket = null;
      this.stopReports();
      this.resetPlayout();
      if (this.probe?.socket === socket) this.clearProbe();
      if (this.stopped) return;
      if (event.code === REVOKED) {
        this.stopped = true;
        this.handlers.onRevoked();
        return;
      }
      // LM7: a close followed by an open is a reconnect (not a stop, not a revoke). A retry that
      // never opened neither replaces the pending drop nor adds an entry.
      if (opened) this.stats.closed(event.code, event.reason ?? '', Date.now());
      // PH7: closed while visible → retry after 500, 1000, 2000, 4000, 4000… ms; hidden → wait for the screen.
      if (!this.visible) return;
      this.timer = setTimeout(() => {
        this.timer = null;
        this.connect();
      }, reconnectDelay(this.attempt));
      this.attempt += 1;
    };
    // An error is always followed by a close; the close does the work.
    socket.onerror = () => undefined;
  }
}
