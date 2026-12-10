import type { DimensionField, DimensionGuide, GuideShot } from '@/services/dimensionGuide';

// The words of the Dimensions pages (master_plan_settings.md §4.9): names of measurements and shots, a line's state in
// the list and in the Assistant's card, and the card's sentences.

export type GuideDimension = DimensionGuide['dimensions'][number];
export type GuideView = DimensionGuide['views'][number];
export type GuideLine = DimensionGuide['lines'][number];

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

/** §4.9: a row's mark in a set (none for an entry the set keeps as the Original has it). */
export const MARK_WORDS: Record<string, string | undefined> = {
  added: 'Added in this set',
  changed: 'Changed in this set',
  left_out: 'Left out of this set',
};

/** The card's sentence for a line set up by hand (§4.9); a confirmed line needs none. */
export function lineSentence(state: LineState): string | null {
  return state === 'unplaced' ? 'Pick what this line measures, then drag the dots onto its two ends on the piece.' : null;
}

/** A line's kind in the card's words (§6: shown, changed only through Measures). */
export function kindWords(kind: 'single' | 'repeat' | 'sum', name: string, members: readonly string[]): string {
  if (kind === 'sum') return `Sum (${members.join(' + ')})`;
  if (kind === 'repeat') return `One per ${partNameOf(name)}`;
  return 'One line';
}

/** §4.9 (AV): why an example drawing was refused before any call, in the owner's words; another reason is shown as it is. */
export function exampleReason(reason: string | null | undefined): string {
  switch (reason) {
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
