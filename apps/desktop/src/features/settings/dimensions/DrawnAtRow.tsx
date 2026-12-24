import { useState } from 'react';
import { Menu, PrimaryButton, QuietButton } from '@/components/settings-kit';
import type { DimensionField, DimensionGuide, DrawnAt, DrawnAtView } from '@/services/dimensionGuide';
import { CONFIRM_SIZE, MARK_WORDS, SAME_AS_ORIGINAL, USE_ORIGINAL_SIZE, dimensionName, sideWords } from './words';

type Side = 'horizontal' | 'vertical';
const SIDE_NAMES: Record<Side, string> = { horizontal: 'Horizontal', vertical: 'Vertical' };

/** The sides a row starts from: the confirmed Drawn at, else the suggestion (book 08D §32B point 2). */
function startOf(entry: DrawnAtView): DrawnAt {
  const from = entry.sizable && entry.drawn_at ? entry.drawn_at : entry.suggestion;
  return { horizontal: [...from.horizontal], vertical: [...from.vertical] };
}

/**
 * DS2 (book 08D §32B points 1, 2, 7; book 08E, the view page): a view's **Drawn at: [horizontal] × [vertical]**, under
 * the view's header. Each side is one measurement of the type or a sum of several (its menu: "One measurement", then
 * "A sum", where "+ Extensions" adds a measurement to the side or takes it out; a list measurement counts as the sum of
 * its entries). The fields are never drawn: the row changes no line.
 * - Not confirmed (`sizable` false: none stored, or one naming a measurement the guide no longer has, PC-3): the sides
 *   hold the suggestion, the row says "Confirm this view's size", and **Confirm** saves them. A side without a
 *   suggestion is empty and Confirm waits until it is chosen. Nothing is saved before Confirm.
 * - Confirmed: a change of a side saves by itself, like the rest of the page (a side keeps at least one measurement).
 * - In a set: "Same as the Original" while the view follows the Original's; once the set has its own, the set's mark
 *   and "Use the Original's size" (the set's own is cleared). A view the set added has no Original to follow.
 * `onSet` is one change of the page (saved, undoable); the row re-reads its state from the page's answer.
 */
export function DrawnAtRow({ entry, guide, fields, inSet, added, onSet }: {
  /** The view's Drawn at as the Mac reads it (`dimension_guide_drawn_at`). */
  entry: DrawnAtView;
  /** The guide being edited (the Original's, or the open set's effective one): its measurements are the choices. */
  guide: DimensionGuide;
  fields: readonly DimensionField[];
  inSet: boolean;
  /** In a set: the set added this view. */
  added: boolean;
  onSet: (drawnAt: DrawnAt | null) => void;
}) {
  const confirmed = entry.sizable && entry.drawn_at !== null && entry.drawn_at !== undefined;
  // The sides shown: what the Mac answered, or (not confirmed) the owner's choices since, until Confirm. A new answer
  // (another view, a confirmed or changed Drawn at, another suggestion) starts again from it.
  const answered = JSON.stringify(entry);
  const [held, setHeld] = useState<{ answered: string; sides: DrawnAt }>(() => ({ answered, sides: startOf(entry) }));
  const sides = held.answered === answered ? held.sides : startOf(entry);
  const ready = sides.horizontal.length > 0 && sides.vertical.length > 0;

  /** A side's menu choice: `one:<key>` makes the side that measurement alone; `sum:<key>` adds it to the side's sum, or
   *  takes it out of the sum (a side keeps at least one measurement). */
  const choose = (side: Side, id: string) => {
    const now = sides[side];
    const key = id.slice(4);
    const members = id.startsWith('one:') ? [key] : now.includes(key) ? now.filter(member => member !== key) : [...now, key];
    if (members.length === 0 || JSON.stringify(members) === JSON.stringify(now)) return;
    const next: DrawnAt = { ...sides, [side]: members };
    if (confirmed) onSet(next);
    else setHeld({ answered, sides: next });
  };
  const sideMenu = (side: Side) => {
    const chosen = sides[side];
    return <span role="group" aria-label={SIDE_NAMES[side]} className="sk-drawn-at-side">
      <Menu trigger={chosen.length > 0 ? sideWords(chosen, guide.dimensions, fields) : 'Choose…'} align="start"
        items={[
          ...guide.dimensions.map((dimension, index) => ({
            id: `one:${dimension.attribute_key}`, label: dimensionName(dimension, fields), heading: index === 0 ? 'One measurement' : undefined,
            checked: chosen.length === 1 && chosen[0] === dimension.attribute_key,
          })),
          ...(chosen.length > 0 ? guide.dimensions.map((dimension, index) => ({
            id: `sum:${dimension.attribute_key}`, label: `+ ${dimensionName(dimension, fields)}`, heading: index === 0 ? 'A sum' : undefined,
            checked: chosen.length > 1 && chosen.includes(dimension.attribute_key),
            // The side's only measurement is not taken out (the Mac refuses an empty side).
            disabled: chosen.length === 1 && chosen[0] === dimension.attribute_key,
          })) : []),
        ]}
        onSelect={id => choose(side, id)} />
    </span>;
  };
  const follows = inSet && !added && entry.follows_original;
  const own = inSet && !added && !entry.follows_original;

  return <div className="sk-views-banner sk-drawn-at" role="group" aria-label="Drawn at">
    <span className="sk-views-banner-name">Drawn at</span>
    {sideMenu('horizontal')}
    <span aria-hidden="true">×</span>
    {sideMenu('vertical')}
    {!confirmed && <>
      <span>{CONFIRM_SIZE}</span>
      <PrimaryButton disabled={!ready} onClick={() => onSet({ horizontal: [...sides.horizontal], vertical: [...sides.vertical] })}>Confirm</PrimaryButton>
    </>}
    {follows && <span>{SAME_AS_ORIGINAL}</span>}
    {own && <>
      <span>{MARK_WORDS.changed}</span>
      <QuietButton onClick={() => onSet(null)}>{USE_ORIGINAL_SIZE}</QuietButton>
    </>}
  </div>;
}
