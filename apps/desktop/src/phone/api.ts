/**
 * The phone's wire client (master_plan_live §5 PH3, PH4, PH6, PH7). Only relative URLs, so the same
 * code runs on `http://` now and `https://` later (card LV3); no secure-context API. The token is
 * sent as `Authorization: Bearer` on every request and as `?pair=` where a header cannot be set
 * (images, the WebSocket, the manifest). It is never logged and never shown.
 */

const TOKEN_KEY = 'psm.phone.token';
const API = '/api/phone/v1';

/** PH7: `?pair=` on `/phone/` is kept in localStorage and removed from the URL; the manifest link carries it. */
export function takeToken(): string | null {
  const url = new URL(window.location.href);
  const given = url.searchParams.get('pair');
  if (given) {
    window.localStorage.setItem(TOKEN_KEY, given);
    url.searchParams.delete('pair');
    window.history.replaceState(null, '', url.pathname + url.search + url.hash);
  }
  const token = window.localStorage.getItem(TOKEN_KEY);
  if (token) setManifest(token);
  return token;
}

/** PH7: an installed iPhone app starts from the manifest's `start_url`, which carries its token. */
function setManifest(token: string): void {
  let link = document.querySelector<HTMLLinkElement>('link[rel="manifest"]');
  if (!link) {
    link = document.createElement('link');
    link.rel = 'manifest';
    document.head.appendChild(link);
  }
  link.setAttribute('href', `/phone/manifest.webmanifest?pair=${encodeURIComponent(token)}`);
}

export function forgetToken(): void {
  window.localStorage.removeItem(TOKEN_KEY);
}

/** A request the Mac refused because the phone is not (or no longer) paired (401). */
export class Unpaired extends Error {}

/** A request the Mac answered with `{error: {code, message}}`; `code` is the wire's (PH4). */
export class ApiError extends Error {
  constructor(public status: number, public code: string) {
    super(code);
  }
}

/** RQ4: `boot` names the server's start (a different one: the Mac relaunched and forgot its request ids); absent from an older Mac. */
export type Hello = { api: number; pairing: { id: number; name: string }; mac_name: string; features: string[]; boot?: string };
/**
 * PH6 `Image`. `ratio` null = the photo keeps the camera's own shape. PH6a: `preview` is null while
 * the Mac has no preview file to serve, otherwise a token that changes whenever that file does.
 */
export type PhoneImage = {
  photo_id: number;
  revision: number;
  ratio: number | null;
  preview: string | null;
  /**
   * PH6c: the photo's composition (10D MC-27), given only while the preview the Mac serves is
   * Capture One's full-frame preview; `null` (or absent) = the picture is shown as it is and cannot
   * be reframed yet.
   */
  composition?: PhoneComposition | null;
  /**
   * CR14 QP4: the picture served is the photo's quick picture (the live frame at the exposure): it shows under the
   * loading sweep until Capture One's preview replaces it. Absent from an older Mac.
   */
  quick?: boolean;
  /** CR16 QF3: the exposure of the photo's delivery (`null`: none, e.g. an import; absent from an older Mac). */
  exposure_id?: number | null;
};
/**
 * CR14 QP3: a shot's quick picture on the Mac (`/exposures/<exposure_id>/quick?v=<v>`). CR16 QF3: the framing on it
 * (its saved values, else the framing its photo would get at arrival) on the quick frame, and its revision (0 before
 * any save); absent from an older Mac.
 */
export type QuickRef = { exposure_id: number; v: string; revision?: number; composition?: PhoneComposition | null };
/** CR14 QP7: the phone's own last drawn frame (an object URL), shown on the shot its shutter fired until the Mac's picture has loaded. */
export type LocalPicture = { local: string };
/** What a shot on its way shows: the Mac's quick picture or the phone's own frame. */
export type WaitingPicture = QuickRef | LocalPicture;
/**
 * PH6c: a composition as the Mac stores it, in its own spellings (`normal`/`split`; `original`,
 * `1:1`, `4:5`, `3:2`, `2:3`, `16:9`, `free`; `named`/`turned`; `none`/`horizontal`), so the values go
 * to the Mac's composition geometry and back to its save route unchanged. `rect` is in fractions of
 * the turned frame; `frame` is the full frame's size in px.
 */
export type PhoneComposition = {
  kind: string;
  shape: string;
  orientation: string;
  quarter_turns: number;
  flip: string;
  straighten: number;
  rect: { x: number; y: number; w: number; h: number };
  frame: { w: number; h: number };
  state: 'ok' | 'needs_review';
  /** SC11: the photo's room beyond each side of the turned frame; absent when it has none (read as zero). */
  allowance?: { left: number; right: number; top: number; bottom: number };
  /**
   * NE17 (book `10M` MC-ND13 §2, §4): a natively developed photo's four points (fractions of the source frame, top-left,
   * top-right, bottom-right, bottom-left) and fine tune; `frame` is then the perspective frame. Absent without one (and
   * from a Mac that does not send it).
   */
  perspective?: { points: [[number, number], [number, number], [number, number], [number, number]]; aspect: number } | null;
};
export type PhoneShot = {
  container_id: number;
  final_no: number;
  shoot_no: number;
  name: string;
  ratio: number | null;
  split: boolean;
  zoom: number;
  /** CR7 FP4: where the zoomed crop sits, % of the room the zoom leaves (50/50 = centred). */
  frame_position: { x: number; y: number };
  example: boolean;
  /** SY4: the example file's version (`&v=` of its URL); `null` or absent without one, or from an older Mac. */
  example_version?: string | null;
  photo: PhoneImage | null;
  /** PH6b: no photo yet, and a reported shutter whose photo is on its way is bound to this shot. */
  incoming: boolean;
  /** CR14 QP3: that shutter's quick picture (non-null only while `incoming`); QP7: or the phone's own frame. */
  quick?: WaitingPicture | null;
  /**
   * CR19 AX2 (phone-only, never on the wire): a capture of the phone names this shot and the camera has not reported
   * its exposure yet. Shown as waiting; never counted in `taken`.
   */
  taking?: true;
};
export type PhoneCurrent = { kind: 'shot'; container_id: number } | { kind: 'free' };
export type PhoneSession = {
  id: number;
  /** CR8 RU7: `item_type` is the item's type (`""` for Unassigned). */
  item: { name: string; sku: string; article_number: string | null; item_type: string };
  templated: boolean;
  /** `null` for an untemplated session. */
  current: PhoneCurrent | null;
  /** In shooting order. */
  shots: PhoneShot[];
  /** Main photos without a container, in Main order. */
  extras: PhoneImage[];
  condition: PhoneImage[];
  counts: { main: number; condition: number };
  /**
   * PH6b: the reported shutters whose photo is on its way to a group: the end of Main in a session
   * without a template (`extras`), the Condition images in a templated one (`condition`).
   */
  incoming: { extras: number; condition: number };
  /** CR14 QP3: each of those waiting tiles' quick picture, in exposure order (QP7: or the phone's own frame). */
  incoming_quick?: { extras: (WaitingPicture | null)[]; condition: (WaitingPicture | null)[] };
  /** PH6c: the Mac's `default_shape` setting (what Reset frames with); absent = `1:1`. */
  default_shape?: string;
  /** CR8 RU7: the property rule in use (its name); `null` = the type's template, or untemplated. */
  rule: string | null;
  /**
   * SC1 (MC-SR7 §5): the active set's wide plate (`missing` | `present`, `taken_at` its capture time) and whether Retake
   * wide plate is armed in this session. Absent from an older Mac and, since SC10 (C4(b)), for a session that does
   * not develop natively (a Capture One session): absent = no wide-plate row.
   */
  wide_plate?: { state: 'missing' | 'present'; taken_at: number | null; armed: boolean };
  /** DS12 (10I MC-MT20): the names of the required dimensions still missing. Absent from an older Mac. */
  dimensions_to_take?: string[];
};
/** SY2: `rev` is the Mac's session revision the view holds (absent from an older Mac). */
export type PhoneSessionView = { session: PhoneSession | null; rev?: number };
/** SY2: what an action answers besides its own fields: the revision and the session after it (absent from an older Mac). */
export type ActionAnswer = { rev?: number; session?: PhoneSession | null };
/** PH4 `POST /photos/<id>/move` targets. */
export type MoveTarget =
  | { kind: 'container'; container_id: number }
  | { kind: 'main_position'; position: number }
  | { kind: 'extra_end' }
  | { kind: 'condition'; position: number }
  | { kind: 'condition_end' }
  /** PH4a: put an extra at place `index` among the extras (1-based), the others keep their order. */
  | { kind: 'extra_insert'; index: number }
  /** PH4a: the same among the Condition images. */
  | { kind: 'condition_insert'; index: number };

/** RQ1: the header an action's request id travels in (the bodies are unchanged). */
export const REQUEST_HEADER = 'X-PSM-Request';

async function request<T>(method: 'GET' | 'POST', path: string, token: string, body?: unknown, requestId?: string, signal?: AbortSignal): Promise<T> {
  const headers: Record<string, string> = { Authorization: `Bearer ${token}` };
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  if (requestId !== undefined) headers[REQUEST_HEADER] = requestId;
  const init: RequestInit = { method, headers, body: body === undefined ? undefined : JSON.stringify(body) };
  if (signal !== undefined) init.signal = signal;
  const response = await fetch(`${API}${path}`, init);
  if (response.status === 401) throw new Unpaired('pairing_unknown');
  if (!response.ok) {
    let code = 'internal';
    try {
      const answer = (await response.json()) as { error?: { code?: string } };
      if (answer.error?.code) code = answer.error.code;
    } catch {
      // A body that is not the wire's error shape: the status alone is the answer.
    }
    throw new ApiError(response.status, code);
  }
  return (await response.json()) as T;
}

export const hello = (token: string) => request<Hello>('GET', '/hello', token);
export const session = (token: string) => request<PhoneSessionView>('GET', '/session', token);
/** Every action wrapper takes the action's request id (RQ1, PL4): a resend with the same id is done once. */
/**
 * CR15 SF3, SF5, SF6: the shutter names the shot the person saw as current (`{container_id: null}` = Free), the press in
 * the Mac's clock (`tapped_at`, `null` while no clock offset is known) and the phone's wait from the press to this
 * request (`wait_ms`). The answer is `{capture_id, rev}` (no session, SF2).
 */
export const capture = (token: string, session_id: number, shot: { container_id: number | null }, tapped_at: number | null, wait_ms: number, requestId: string) =>
  request<{ capture_id: string } & ActionAnswer>('POST', '/capture', token, { session_id, shot, tapped_at, wait_ms }, requestId);
export const focus = (token: string, session_id: number, x: number, y: number) =>
  request<{ focus_id: string }>('POST', '/focus', token, { session_id, x, y });
export const focusClear = (token: string, session_id: number) => request<{ focus_id: string }>('POST', '/focus/clear', token, { session_id });
/** `container_id` null = Free shot (Condition in a templated session, card LV7). */
export const setCurrent = (token: string, session_id: number, container_id: number | null, requestId: string) =>
  request<ActionAnswer>('POST', '/current', token, { session_id, container_id }, requestId);
export const retake = (token: string, session_id: number, container_id: number, requestId: string) =>
  request<ActionAnswer>('POST', '/retake', token, { session_id, container_id }, requestId);
export const movePhoto = (token: string, photo_id: number, session_id: number, target: MoveTarget, requestId: string) =>
  request<ActionAnswer>('POST', `/photos/${photo_id}/move`, token, { session_id, target }, requestId);
/** PH4a: the swipe to Main or to Condition (and a drop into the other group); the Mac decides what that changes. */
export const classifyPhoto = (token: string, photo_id: number, session_id: number, to: 'main' | 'condition', requestId: string) =>
  request<ActionAnswer>('POST', `/photos/${photo_id}/classify`, token, { session_id, to }, requestId);
export const deletePhoto = (token: string, photo_id: number, session_id: number, requestId: string) =>
  request<ActionAnswer>('POST', `/photos/${photo_id}/delete`, token, { session_id }, requestId);
/** PH4b `values`: a framing in the Mac's spellings (what `PhoneComposition` carries, without its frame and state). */
export type CompositionValuesBody = Pick<PhoneComposition, 'kind' | 'shape' | 'orientation' | 'quarter_turns' | 'flip' | 'straighten' | 'rect'>;
/**
 * PH4b: the reframe editor's Done. `revision` is the photo's when the editor opened: the Mac saves
 * only if its framing is still that one (else 409 `composition_changed`), validates as for its own
 * editor (400 `composition_invalid`) and answers the new revision.
 */
export const saveComposition = (token: string, photo_id: number, session_id: number, revision: number, values: CompositionValuesBody, requestId: string, madeOn?: { w: number; h: number }) =>
  request<{ revision: number } & ActionAnswer>('POST', `/photos/${photo_id}/composition`, token, madeOn ? { session_id, revision, values, made_on: madeOn } : { session_id, revision, values }, requestId);
/** PH4b: Done after Reset: the Mac's own default framing, behind the same revision check. */
export const resetComposition = (token: string, photo_id: number, session_id: number, revision: number, requestId: string) =>
  request<{ revision: number } & ActionAnswer>('POST', `/photos/${photo_id}/composition/reset`, token, { session_id, revision }, requestId);
/**
 * CR16 QF4: Done in the reframe editor opened on a quick picture: saved on the exposure (before its photo), or on its
 * photo once it arrived unless the photo's framing changed since (409 `composition_changed`); the answer's `revision`
 * is the held one, or the photo's.
 */
export const exposureCompositionSave = (token: string, exposure_id: number, session_id: number, revision: number, values: CompositionValuesBody, requestId: string) =>
  request<{ revision: number } & ActionAnswer>('POST', `/exposures/${exposure_id}/composition`, token, { session_id, revision, values }, requestId);
/** CR16 QF4: Done after Reset on a quick picture: the Mac's default framing, behind the same revision check. */
export const exposureCompositionReset = (token: string, exposure_id: number, session_id: number, revision: number, requestId: string) =>
  request<{ revision: number } & ActionAnswer>('POST', `/exposures/${exposure_id}/composition/reset`, token, { session_id, revision }, requestId);

/**
 * CR23 SX2–SX4 (§4.22): one session as the Sessions screen lists it. `cover` is the cover thumbnail's version (`null`:
 * none to show); `photos` counts the session's photos that are not denied.
 */
export type SessionRow = { id: number; sku: string; title: string; item_type: string; photos: number; published: boolean; arranged: boolean; cover: string | null };
/** CR23 SX3: one page of the open sessions. */
export type SessionsPage = { rows: SessionRow[]; page: number; pages: number };
/** CR23 SX3: the open sessions, page `page` (from 1). */
export const sessionsPage = (token: string, page: number, signal?: AbortSignal) =>
  request<SessionsPage>('GET', `/sessions?page=${page}`, token, undefined, undefined, signal);
/** CR23 SX2: the sessions whose item's SKU, title or barcode holds `q`. */
export const searchSessions = (token: string, q: string, signal?: AbortSignal) =>
  request<{ rows: SessionRow[] }>('GET', `/sessions/search?q=${encodeURIComponent(q)}`, token, undefined, undefined, signal);
/** CR23 SX5: opens session `session_id` (not guarded by the active session: it chooses it). */
export const openSession = (token: string, session_id: number, requestId: string) =>
  request<{ ok: true } & ActionAnswer>('POST', `/sessions/${session_id}/open`, token, undefined, requestId);
/** CR23 SX6: back to no session, while `session_id` is the active one. */
export const leaveSession = (token: string, session_id: number, requestId: string) =>
  request<{ ok: true } & ActionAnswer>('POST', '/session/leave', token, { session_id }, requestId);
/** CR23 SX6: the active session `session_id` marked arranged (research queued), then left. */
export const finishSession = (token: string, session_id: number, requestId: string) =>
  request<{ research_queued: boolean } & ActionAnswer>('POST', '/session/finish', token, { session_id }, requestId);
/**
 * CR24 SX8 (§4.22): an item a session can be started for: a Mac item without a session (`kind: "item"`, `item_id`) or a
 * shop product not yet on the Mac (`kind: "shop"`, `external_id`).
 */
export type ItemHit = { kind: 'item' | 'shop'; item_id?: number; external_id?: string; sku: string; title: string; item_type: string; barcode: string | null };
/** CR24 SX9: where a started session's item comes from. */
export type StartFrom =
  | { kind: 'shop'; external_id: string }
  | { kind: 'item'; item_id: number }
  | { kind: 'new'; sku: string; title: string; item_type: string }
  /** MG8 (master plan §11): a Manager hit, picked as the Mac's New session picks it (`folded`: the row it is). */
  | { kind: 'supplier'; supplier_id: string; folded: ManagerFolded | null; sku: string; title: string; item_type: string; barcode: string | null };
/** MG8 (master plan §11): the Mac item or shop product a Manager hit is the same piece as (decided by the Mac). */
export type ManagerFolded = { kind: 'item'; item_id: number } | { kind: 'shop'; external_id: string };
/** MG8 (master plan §11; §12 SC): one of Manager's hits as the phone reads it; never an address (its picture comes from `managerImage`). */
export type ManagerHit = {
  kind: 'manager'; supplier_id: string; sku: string | null; barcode: string | null; category: string | null;
  proposed_type: string | null; folded: ManagerFolded | null;
};
/** MG8: the Manager search's answer (`state`: hits, waking, unavailable or off; `phase` while waking). */
export type ManagerAnswer = { state: string; items: ManagerHit[]; truncated: boolean; phase: string | null };
/** CR24 SX10: one set field (`kind`: choice, choices, boolean, integer, decimal, text, other); `value` the item's (`null`: none). */
export type FieldView = { key: string; label: string; kind: string; choices: string[]; unit: string | null; value: unknown };
/** CR24 SX9: what a start did (`opened: false`: the set-fields step shows `fields` and `set_in_use`). */
export type Started = { session_id: number; opened: boolean; fields: FieldView[]; set_in_use: string | null } & Partial<SequenceAnswer>;
/** DS12 (10I MC-MT15): where the sequence goes (`session`: nothing to ask, no run) and the measuring snapshot after it. */
export type SequenceAnswer = { page: import('@/services/measuring').Sequence['page']; measuring: MeasuringSnapshot | null };
/** CR24 SX8: the New item sheet's facts (`types_failed`: the shop's types could not be read). */
export type NewItem = { sku: string | null; types: string[]; types_failed: boolean };
/** CR24 SX8: the Mac's items without a session whose SKU, title or barcode holds `q`. */
export const searchItems = (token: string, q: string, signal?: AbortSignal) =>
  request<{ items: ItemHit[] }>('GET', `/items/search?q=${encodeURIComponent(q)}`, token, undefined, undefined, signal);
/** CR24 SX8, SH5: the shop's products (by SKU, title or barcode) not yet on the Mac. */
export const searchShop = (token: string, q: string, signal?: AbortSignal) =>
  request<{ items: ItemHit[] }>('GET', `/items/search/shop?q=${encodeURIComponent(q)}`, token, undefined, undefined, signal);
/** MG8 (master plan §11, 09D §5): Manager's items for `q` (3…128 characters), each with the row the Mac folded it into. */
export const searchManager = (token: string, q: string, signal?: AbortSignal) =>
  request<ManagerAnswer>('GET', `/items/search/manager?q=${encodeURIComponent(q)}`, token, undefined, undefined, signal);
/** MG8 (MC-MG14 §4; E36: the preview is the only image shown): a kept hit's preview as a `data:` URL from the Mac's memory (`null`: none). */
export const managerImage = (token: string, q: string, supplier_id: string, which: 'preview') =>
  request<{ data_url: string | null }>('GET', `/items/search/manager/image?q=${encodeURIComponent(q)}&supplier_id=${encodeURIComponent(supplier_id)}&which=${which}`, token);
/** CR24 SX8: the next free SKU and the shop's types. */
export const newItem = (token: string, signal?: AbortSignal) => request<NewItem>('GET', '/items/new', token, undefined, undefined, signal);
/** MGC5 (05B House SKU; master_plan_manager.md §13.2): the Mac's house SKU for a new item of `itemType` (`null`: none). */
export const proposeSku = (token: string, itemType: string, signal?: AbortSignal) =>
  request<{ sku: string | null }>('GET', `/items/sku?item_type=${encodeURIComponent(itemType)}`, token, undefined, undefined, signal);
/** CR24 SX9: a session started for `from` (opened at once when no set field is needed). */
export const startSession = (token: string, from: StartFrom, requestId: string) =>
  request<Started & ActionAnswer>('POST', '/sessions/start', token, { from, open_when_no_fields: true }, requestId);
/** DS12 (10I MC-MT15, MC-MT20): the sequence for session `session_id`; `dimensions_to_take` opens it on Dimensions. */
export const sessionSequence = (token: string, session_id: number, from: import('@/services/measuring').SequenceFrom, requestId: string) =>
  request<SequenceAnswer & ActionAnswer>('POST', `/sessions/${session_id}/sequence`, token, { from }, requestId);
/** CR24 SX10: a session's set fields and the set in use. */
export const sessionFields = (token: string, session_id: number) =>
  request<{ fields: FieldView[]; set_in_use: string | null }>('GET', `/sessions/${session_id}/fields`, token);
/** CR24 SX10: one set field written (`null` clears it); the answer is the field and the set in use after it. */
export const setField = (token: string, session_id: number, key: string, value: unknown, requestId: string) =>
  request<{ field: FieldView; set_in_use: string | null } & ActionAnswer>('POST', `/sessions/${session_id}/fields/${encodeURIComponent(key)}`, token, { value }, requestId);
/** CR23 SX4: a session's cover thumbnail; `v` names the file, so the phone may keep it (SY4). */
export const coverUrl = (token: string, session_id: number, v: string) =>
  `${API}/sessions/${session_id}/cover?v=${encodeURIComponent(v)}&pair=${encodeURIComponent(token)}`;

/**
 * The photo's preview as the Mac shows it, or `null` while the Mac has none to serve (PH6a: never
 * ask before `preview` is a string). PH7 (v1.3): `v` is the only reason to fetch a picture again
 * (the Mac changes it whenever the file it serves changes); the composition `revision` is not in
 * the URL, so a revision raised by a container's presets never refetches an unchanged picture.
 * `attempt` > 0 marks a retry after a failed load (`&try=<n>`; the Mac ignores it).
 */
export function previewUrl(token: string, image: PhoneImage, attempt = 0): string | null {
  if (image.preview === null) return null;
  const url = `${API}/photos/${image.photo_id}/preview?pair=${encodeURIComponent(token)}&v=${encodeURIComponent(image.preview)}`;
  return attempt > 0 ? `${url}&try=${attempt}` : url;
}
/**
 * The container's template example as stored (black and white is the phone's own display filter, H3).
 * SY4: with its `version`, the URL names that file, so the phone may keep it.
 */
export const exampleUrl = (token: string, container_id: number, version?: string | null) =>
  `${API}/containers/${container_id}/example?pair=${encodeURIComponent(token)}${typeof version === 'string' ? `&v=${encodeURIComponent(version)}` : ''}`;
/** CR14 QP3: a shot's quick picture on the Mac; `v` names the file, so the phone may keep it (SY4). */
export const quickUrl = (token: string, ref: QuickRef) =>
  `${API}/exposures/${ref.exposure_id}/quick?pair=${encodeURIComponent(token)}&v=${encodeURIComponent(ref.v)}`;
/** The address of what a shot on its way shows: the Mac's quick picture, or the phone's own frame (QP7). */
export const waitingUrl = (token: string, picture: WaitingPicture) => ('local' in picture ? picture.local : quickUrl(token, picture));
// ---- MT4 (`master_plan_tape.md` §4.6, §4.8; book 10I MC-MT6, MC-MT11, MC-MT12): measuring from the phone ----

/** MC-MT11's whole snapshot, MC-MT5's tape state and MC-MT12's Properties: the Mac's own types (one shape on both screens). */
export type MeasuringSnapshot = import('@/services/measuring').MeasuringSnapshot;
export type MeasuringRun = NonNullable<MeasuringSnapshot['run']>;
export type MeasuringStep = MeasuringRun['steps'][number];
export type TapeState = import('@/services/measuring').TapeState;
export type MeasuringProperties = import('@/services/measuring').MeasuringProperties;
/** MTC1's one read of the run's drawings (the Mac's own type). */
export type MeasuringDrawings = import('@/services/measuring').MeasuringDrawings;
/** A run action's answer: the snapshot nested under `measuring` (the top level carries the session feed's `rev`, §4.6). */
export type MeasuringAnswer = { measuring?: MeasuringSnapshot } & ActionAnswer;
/** A Properties write's answer. */
export type PropertiesAnswer = { properties?: MeasuringProperties } & ActionAnswer;

/** MC-MT11: the run snapshot itself. */
export const measuring = (token: string) => request<MeasuringSnapshot>('GET', '/measuring', token);
/** MC-MT5: the tape's whole state. */
export const tapeState = (token: string) => request<TapeState>('GET', '/tape', token);
/** MC-MT12: the Properties page's fields of session `session_id`. */
export const measuringProperties = (token: string, session_id: number) =>
  request<MeasuringProperties>('GET', `/measuring/properties?session_id=${session_id}`, token);
/** MC-MT6: this phone views the run of session `session_id` (arm or join). */
export const measuringOpen = (token: string, session_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/open', token, { session_id }, requestId);
/** MC-MT6: this phone leaves the page (its view detaches). */
export const measuringLeave = (token: string, run_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/leave', token, { run_id }, requestId);
export const measuringContinue = (token: string, run_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/continue', token, { run_id }, requestId);
export const measuringBack = (token: string, run_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/back', token, { run_id }, requestId);
export const measuringDone = (token: string, run_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/done', token, { run_id }, requestId);
/** MC-MT7: the step of the field `key` (DS11; entry `entry` of a list step) becomes current; `entry` is sent only when there is one. */
export const measuringChoose = (token: string, run_id: number, key: string, entry: number | null, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/choose', token, entry === null ? { run_id, key } : { run_id, key, entry }, requestId);
/** MC-MT7 typed values: the text as typed (comma or dot); the Mac reads the number. */
export const measuringType = (token: string, run_id: number, key: string, entry: number | null, text: string, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/type', token, entry === null ? { run_id, key, text } : { run_id, key, entry, text }, requestId);
/** MC-MT8: the answer to "How many <label>?". */
export const measuringCount = (token: string, run_id: number, key: string, count: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/count', token, { run_id, key, count }, requestId);
/** MC-MT12: one Properties field written (`null` clears it). */
export const measuringField = (token: string, run_id: number, key: string, value: unknown, requestId: string) =>
  request<PropertiesAnswer>('POST', '/measuring/field', token, { run_id, key, value }, requestId);
/** MC-MT12: the item type chosen (an item with none). */
export const measuringItemType = (token: string, run_id: number, item_type: string, requestId: string) =>
  request<PropertiesAnswer>('POST', '/measuring/item_type', token, { run_id, item_type }, requestId);
/** MC-MT5: Reconnect tape. */
export const tapeReconnect = (token: string, requestId: string) =>
  request<ActionAnswer>('POST', '/tape/reconnect', token, undefined, requestId);
/** MTC2 (10I §Corrections 8): Start over — every dimension of the run cleared, the run on its first step. */
export const measuringStartOver = (token: string, run_id: number, requestId: string) =>
  request<MeasuringAnswer>('POST', '/measuring/start_over', token, { run_id }, requestId);
/** SC1 (MC-SR7 §1): Retake wide plate in the active session — the next exposure becomes the active set's wide plate. */
export const plateArm = (token: string, session_id: number, requestId: string) =>
  request<{ ok: true } & ActionAnswer>('POST', '/plates/arm', token, { session_id }, requestId);
/** SC1 (MC-SR7 §1): Cancel Retake wide plate. */
export const plateCancel = (token: string, requestId: string) =>
  request<{ ok: true } & ActionAnswer>('POST', '/plates/cancel', token, undefined, requestId);
/**
 * MTC1 (10I §Corrections 1–2): the run's drawings, read once per run — every view's example drawing (its file's address,
 * sha and size) and the lines placed on it. The file address is the Mac's `view_drawing` route (cached by sha).
 */
export const measuringDrawings = (token: string) => request<MeasuringDrawings>('GET', '/measuring/drawings', token);
/** A view's example drawing file (`path` as `measuringDrawings` gives it), with the token as the phone's other images carry it. */
export const measuringViewDrawingUrl = (token: string, path: string) =>
  `${path}${path.includes('?') ? '&' : '?'}pair=${encodeURIComponent(token)}`;

/** PH5: the socket's address follows the page's scheme (`ws:` from `http:`, `wss:` from `https:`). */
export const socketUrl = (token: string) =>
  `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}${API}/ws?pair=${encodeURIComponent(token)}`;
