import type { DimensionField, DimensionGuide, GuideShot } from '@/services/dimensionGuide';
import type { Crossing } from '@/services/viewSetup';
import type { Side } from './lineModel';

// The words of the Dimensions pages (master_plan_settings.md §4.9): names of measurements and shots, a line's state in
// the list and in the Assistant's card, and the card's sentences.

export type GuideDimension = DimensionGuide['dimensions'][number];
export type GuideView = DimensionGuide['views'][number];
export type GuideLine = DimensionGuide['lines'][number];

export function besideHint(fallback: Side): string {
  return `Stands beside the part it measures on each piece; otherwise ${fallback}.`;
}

/** A line's state (book 08E VA-D11): a guide line is always `confirmed`; the others are drafts (DR.1). */
export type LineState = 'confirmed' | 'proposed' | 'question' | 'unplaced' | 'thinking';

/** The name a measurement goes by: its own label, else its field's label, else the field key. */
export function dimensionName(dimension: GuideDimension, fields: readonly DimensionField[]): string {
  return dimension.label?.trim() || fields.find(field => field.key === dimension.attribute_key)?.label || dimension.attribute_key;
}

/**
 * LC8 (a) (CR34): the choices of a measurement's "Field" select: its current field and every eligible field no other
 * measurement of the guide shows, in the fields' order (a current field the shop no longer has is listed by its key).
 */
export function fieldChoices(dimension: GuideDimension, others: readonly GuideDimension[], fields: readonly DimensionField[]) {
  const taken = new Set(others.filter(d => d.id !== dimension.id).map(d => d.attribute_key));
  const choices = fields.filter(f => f.key === dimension.attribute_key || !taken.has(f.key)).map(f => ({ value: f.key, label: f.label }));
  return choices.some(c => c.value === dimension.attribute_key)
    ? choices
    : [{ value: dimension.attribute_key, label: dimension.attribute_key }, ...choices];
}

/** "Shot 3 · Side wide": a shot as every picker and the drawer name it. */
export function shotLabel(shot: Pick<GuideShot, 'shoot_no' | 'name'>): string {
  return `Shot ${shot.shoot_no}${shot.name ? ` · ${shot.name}` : ''}`;
}

/** LC6 (b): a list measurement's part name from its shown name: lower-cased, one trailing "s" dropped. */
export function partNameOf(name: string): string {
  const lower = name.trim().toLowerCase();
  return (lower.endsWith('s') ? lower.slice(0, -1) : lower).slice(0, 40);
}

const STATE_WORDS: Record<LineState, string> = {
  confirmed: 'Confirmed',
  proposed: 'Proposal to check',
  question: 'Waiting for your answer',
  unplaced: 'Could not be placed',
  thinking: 'Assistant is reading the line…',
};

/** A line's state as the list and the card's subject say it (§4.9). */
export function stateWords(state: LineState): string {
  return STATE_WORDS[state];
}

/** A confirmed line the example cannot place (OE (4)): the list asks for it to be drawn. */
export const PLACE_IT = 'Place it on the drawing';
/** A line with no measurement yet. */
export const PICK_MEASUREMENT = 'Pick measurement';
/** A line with no measurement yet that the assistant reads or asks about (the owner is not asked to pick one). */
export const LINE = 'Line';

/** §4.9: a row's mark in a set (none for an entry the set keeps as the Original has it). */
export const MARK_WORDS: Record<string, string | undefined> = {
  added: 'Added in this set',
  changed: 'Changed in this set',
  left_out: 'Left out of this set',
};

/** The card's sentence when the setup agent could not tell what a line measures (§4.9, VA-D11). */
export const CANT_TELL = "I can't tell what this line measures. Pick the measurement below, then drag the dots onto its two ends.";

/**
 * The card's sentence (§4.9): a line read by the assistant says so; a proposal is the assistant's own sentence; a line
 * the assistant could not tell (`told`: its last turn was the assistant's) or one set up by hand says what to do; a
 * confirmed line and a question (the card shows the question itself) need none.
 */
export function lineSentence(state: LineState, proposal: string | null = null, told = false): string | null {
  switch (state) {
    case 'thinking': return STATE_WORDS.thinking;
    case 'proposed': return proposal;
    case 'unplaced': return told ? CANT_TELL : 'Pick what this line measures, then drag the dots onto its two ends on the piece.';
    default: return null;
  }
}

/** DR.6: one turn of a draft's history with the setup agent. */
export type DraftTurn = { kind: 'proposal' | 'question' | 'answer' | 'by_hand' | 'landed_wrong'; text: string; at: number };

/** A draft's history as the Mac sends it (a JSON list); anything else reads as no history. */
export function turnsOf(history: string | null | undefined): DraftTurn[] {
  try {
    const turns: unknown = JSON.parse(history ?? '[]');
    return Array.isArray(turns) ? turns as DraftTurn[] : [];
  } catch {
    return [];
  }
}

/** The assistant spoke last on a draft (a proposal, a question or "can't tell" the owner has not settled by hand): its
 *  last turn, else `null` (no turn yet, or "Set it by hand instead" was the last). */
export function assistantTurn(history: string | null | undefined): DraftTurn | null {
  const last = turnsOf(history).at(-1);
  return last && last.kind !== 'by_hand' ? last : null;
}

/** A draft's question as the Mac sends it (JSON `{text, choices}`), or none. */
export function questionOf(question: string | null | undefined): { text: string; choices: string[] } | null {
  if (!question) return null;
  try {
    const asked = JSON.parse(question) as { text?: unknown; choices?: unknown };
    return typeof asked.text === 'string' && Array.isArray(asked.choices) ? { text: asked.text, choices: asked.choices.map(String) } : null;
  } catch {
    return null;
  }
}

/** §4.9 (AV, VA-D17): the assistant is off, and why; the canvas hint, the card and a paid button's title start with it. */
export function assistantOff(reason: string | null | undefined): string {
  return `Assistant is off · ${exampleReason(reason)}`;
}

/** AV's codes: why the assistant cannot run (master_plan_settings.md §5 AV). */
const AV_CODES: readonly string[] = ['no_key', 'day_limit', 'offline', 'no_research'];

/** A refusal as the owner reads it: one of AV's codes (alone, or after the error's `invalid_value: `) becomes "Assistant
 *  is off · <reason>" (§4.9), never the code; any other text is shown as it is. */
export function refusalWords(text: string): string {
  const reason = text.replace(/^invalid_value:\s*/, '').trim();
  return AV_CODES.includes(reason) ? assistantOff(reason) : text;
}

/** A line's kind in the card's words (§6: shown, changed only through Measures). */
export function kindWords(kind: 'single' | 'repeat' | 'sum', name: string, members: readonly string[]): string {
  if (kind === 'sum') return `Sum (${members.join(' + ')})`;
  if (kind === 'repeat') return `One per ${partNameOf(name)}`;
  return 'One line';
}

/** §4.9 (AV): why an example drawing was refused before any call, in the owner's words; another reason is shown as it is. */
export const NO_SHOT_PHOTO = 'invalid_value: the shot has no example photo';

export function exampleReason(reason: string | null | undefined): string {
  switch (reason) {
    case NO_SHOT_PHOTO: return 'this shot has no photo yet; add it in Shooting templates';
    case 'no_key': return 'no OpenAI key in Settings → Research';
    case 'day_limit': return "today's spending limit is reached";
    case 'offline': return "you're offline";
    case 'no_research': return 'research is not set up';
    case null: case undefined: case '': return 'no reason given';
    default: return reason;
  }
}

/** §4.9: a free source of an example drawing, as the offers word it. */
export function sourceWords(source: { kind: string; sku: string | null; label: string }): string {
  return source.kind === 'reference' ? 'Use the kept drawing (free)' : `Use the drawing of ${source.sku ?? source.label} (free)`;
}

/** §6 v26 (CR40): where a suggested side puts a line, in the notes' words. */
export function crossingSide(side: string): string {
  switch (side) {
    case 'top': return 'on top';
    case 'bottom': return 'at the bottom';
    case 'left': return 'on the left';
    case 'right': return 'on the right';
    default: return side;
  }
}

/** The note's question: the suggested side when there is one, else to try another side or row (book 08D §24 rule 3). */
function crossingAsk(c: Crossing): string {
  return c.side ? `Put ${c.first_name} ${crossingSide(c.side)}?` : `Try ${c.first_name} on another side or row?`;
}

/** XG9 (a), §6 v26: one pair that crosses on the example drawing. */
export function exampleCrossingNote(c: Crossing): string {
  return `${c.first_name} and ${c.second_name} cross on the example drawing. ${crossingAsk(c)}`;
}

/** XG9 (b), §6 v26: one pair over the pieces Try on tried (`n` of `m`). */
export function tryCrossingNote(c: Crossing, n: number, m: number): string {
  return `${c.first_name} and ${c.second_name} cross on ${n} of ${m} ${m === 1 ? 'piece' : 'pieces'}. ${crossingAsk(c)}`;
}

/** The note's name on the Views page and in Try on (XG9). */
export const CROSSINGS_NOTE = 'Lines that cross';

// ── Drawn at (DS2; book 08D §32B) ───────────────────────────────────────────────────────────────────────

/** §32B point 2: the book's sentence for a view whose Drawn at is not confirmed. */
export const CONFIRM_SIZE = "Confirm this view's size";
/** In a set, a view's Drawn at that is the Original's (the page's set words, MARK_WORDS). */
export const SAME_AS_ORIGINAL = 'Same as the Original';
/** In a set, the way back from the set's own Drawn at (as "Use the Original's shot"). */
export const USE_ORIGINAL_SIZE = "Use the Original's size";
/** The drawer's mark on an exported view that cannot be sized yet (§32 point 3, §32B point 2). */
export const SIZE_TO_CONFIRM = 'Size to confirm';

/** One side of a Drawn at in words: its measurements by name, a sum joined by " + " ("Width + Extensions"); a key the
 *  guide no longer has is named by itself. */
export function sideWords(keys: readonly string[], dimensions: readonly GuideDimension[], fields: readonly DimensionField[]): string {
  return keys.map(key => {
    const dimension = dimensions.find(candidate => candidate.attribute_key === key);
    return dimension ? dimensionName(dimension, fields) : key;
  }).join(' + ');
}
