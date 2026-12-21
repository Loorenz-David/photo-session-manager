import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import type { StudioView } from '@/services/studio';

/** Settings › Studio set's words (book `10L` §Design, SR14, SR17; plan SC8). */
export const STUDIO_TEXTS = {
  page: 'Studio set',
  lead: 'What clean-up needs to know about the room. Set up once; it runs on every photo that arrives.',
  widePlate: 'Wide plate',
  noWidePlate: 'No wide plate yet',
  take: 'Take wide plate',
  retake: 'Retake wide plate',
  armed: 'Next shot is the wide plate…',
  noSession: 'Open a session to take it',
  plateNote: 'Rollers are removed from the surrounding floor on every shot. Retake the wide plate when the lights or the paper change.',
  editOutline: 'Edit outline…',
  outlineTitle: "The set's outline",
  outlineHint: 'Drag a point to move it. Click an edge to add a point; Backspace removes the selected one.',
  outlineNote: 'Anything a photo shows outside the outline (lights, stands, other walls) is replaced by the white set.',
  rollers: 'Rollers',
  foundBy: 'Found by',
  calibrated: 'Calibrated',
  notCalibrated: 'Not calibrated',
  noColourBand: 'no colour measured',
  heightUnknown: 'Height not set',
  addKind: 'Add roller kind (shoot it alone)…',
  calibrateKind: 'Calibrate (shoot it alone)…',
  rollersNote: 'Not every piece is on rollers. None found: the photo is left as it is.',
  chooseRollerShot: 'Choose the photo of the roller alone on the floor, fully in the frame.',
  methods: 'Removing rollers',
  methodsLead: 'Tried in this order; the first that can do it is used and shown on the photo.',
  later: 'Later',
  on: 'On',
  contactShadow: 'Contact shadow under each foot',
  calibrateShadow: 'Calibrate (3 shots)…',
  shadowTitle: 'Calibrate the contact shadow',
  chooseShadowShots: 'Choose three or more photos of pieces standing on the floor without rollers.',
  atLeastThree: 'Choose at least three',
  shadowLine: 'Contact shadow',
  background: 'Background',
  evenBackground: 'Even background',
  evenNote: 'Remembered for this set. A photo can override it in the editor. Published photos keep theirs.',
  referenceWhite: 'Reference white',
  measure: 'Measure from the wide plate',
  setWhite: 'Set…',
  setWhiteTitle: 'Set the reference white',
  whiteField: 'Colour',
  whiteHint: 'A colour such as #F2F1EE.',
  whiteInvalid: 'Type a colour such as #F2F1EE',
  noSessionPhotos: 'No session is open. Open the session with the photo to choose it.',
  noPhotos: 'This session has no photos yet.',
  advanced: 'Advanced',
  advancedNote: "First-day tuning: how strictly a photo must line up with the wide plate, and how plain the floor must be for rollers to be removed from it.",
  resetDefaults: 'Reset to defaults',
  numberInvalid: 'Type a number above 0',
  ratioInvalid: 'Type a number above 0, at most 1',
  wholeInvalid: 'Type a whole number above 0',
  save: 'Save',
  cancel: 'Cancel',
};

/** The finders a roller kind can list, in their order (book `10L` SR8, MC-SR3; first build). */
export const FINDERS: { id: string; label: string }[] = [
  { id: 'colour', label: 'Colour' },
  { id: 'shape', label: 'Shape' },
  { id: 'location', label: 'Location under the feet' },
];

/** The removal methods as the page names them (`10L` SR11, SR17, N14). */
export const METHOD_NAMES: Record<string, { name: string; what: string }> = {
  surround: { name: 'Surrounding floor', what: 'Plain floors; on every shot, tripod or hand-held' },
  plate: { name: 'Clean plate per shot', what: 'Real floor from an empty-set photo of the shot' },
  ai_inpaint: { name: 'AI fill', what: 'For anything else; marked on the photo' },
};

/** The methods anticipated, not built (N14): shown disabled with "Later". */
export const LATER_METHODS = ['plate', 'ai_inpaint'];

type RollerKind = StudioView['roller_kinds'][number];

/** A kind is calibrated once a shot of it alone gave it an outline or a colour band (SC7, MC-SR5). */
export function isCalibrated(kind: RollerKind): boolean {
  return (kind.params.shape?.outline.length ?? 0) > 0 || kind.params.colour != null;
}

/** A finder's chip label; a calibrated kind listing Colour without a measured band says so (SC7 review note 3). */
export function finderLabel(kind: RollerKind, finder: string): string {
  const label = FINDERS.find(f => f.id === finder)?.label ?? finder;
  return finder === 'colour' && isCalibrated(kind) && kind.params.colour == null ? `${label} (${STUDIO_TEXTS.noColourBand})` : label;
}

/** "Contact shadow: 30 % · 12 px" (its strength at contact and its radius), or "Not calibrated". */
export function contactShadowLine(shadow: StudioView['contact_shadow'] | null | undefined): string {
  if (!shadow) return STUDIO_TEXTS.notCalibrated;
  return `${STUDIO_TEXTS.shadowLine}: ${Math.round((shadow.density ?? 0) * 100)} % · ${Math.round(shadow.radius_px ?? 0)} px`;
}

/** "60 mm" (whole millimetres shown without decimals). */
export function heightLine(height: number | null): string {
  return height === null ? STUDIO_TEXTS.heightUnknown : `${Number(height.toFixed(1))} mm`;
}

/** The wide plate's capture time, "09:12" (the Mac's clock style, 24 h). */
export function plateTime(ms: number): string {
  return new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).format(ms);
}

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const toSrgb = (c: number) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

/** "#F2F1EE" → the linear RGB the set stores; `null` when it is not a six-digit colour. */
export function hexToLinear(text: string): [number, number, number] | null {
  const match = /^#?([0-9a-f]{6})$/i.exec(text.trim());
  if (!match) return null;
  const n = parseInt(match[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255].map(v => toLinear(v / 255)) as [number, number, number];
}

/** The set's linear reference white as a screen colour ("#F2F1EE"). */
export function linearToHex(white: readonly (number | null)[]): string {
  return `#${white.map(v => Math.round(Math.min(1, Math.max(0, toSrgb(v ?? 0))) * 255).toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

/** A refusal's sentence (a `ServiceError`, an `Error`, or a bare `{message}`). */
export function refusalText(cause: unknown): string {
  const message = (cause as { message?: unknown } | null)?.message;
  return typeof message === 'string' ? message : String(cause);
}

/** Every studio write answers the studio as `studioGet` shows it: kept at once (`studio_changed` reads it again). */
export function studioAnswered(view: StudioView): StudioView {
  writeAnswer(qk.studio(), view);
  return view;
}

/** The studio read (`qk.studio()`) and the open session's id (`null`: none open). */
export function useStudio() {
  const studio = useWindowQuery(reads.studio());
  const active = useWindowQuery(reads.activeSession()).data;
  return { studio: studio.data, error: studio.error, sessionId: active?.id ?? null, sessionKnown: active !== undefined };
}
