import { useEffect, useState, type ReactNode } from 'react';
import { X } from 'lucide-react';
import { Input } from '@/components/ui/input';
import { ChoiceSelect } from '@/components/ui/select';
import { Button } from '@/components/ui/button';
import { dimensionGuideLineAdd, dimensionGuideLineRemove, dimensionGuideLineSet, type DimensionGuide, type GuideMark } from '@/services/dimensionGuide';
import { illustrationReferenceRender, illustrationUrl } from '@/services/illustrations';
import { previewUrl } from '@/services/sessions';

type GuideLine = DimensionGuide['lines'][number];
type GuideView = DimensionGuide['views'][number];
type Side = 'top' | 'bottom' | 'left' | 'right';
type Direction = 'straight' | 'aligned';
type Pick = 'outermost' | 'widest' | { nth: number };
type SpotEnd = { spot: string } | 'floor';
/** A line's rule as the guide stores it (master plan illustrator §5 DI2.1). */
export type LineSpec = {
  rule: 'extent' | 'gap' | 'spots' | 'parts';
  at?: number;
  pick?: Pick;
  a?: SpotEnd;
  b?: SpotEnd;
  /** LC6 (a): a repeated-parts line's part name and whether its total is drawn. */
  part?: string;
  total?: boolean;
  side: Side;
  row: number;
  direction: Direction;
  flip: boolean;
};
type EndDraft = { floor: boolean; name: string };

/**
 * IC2 GS.3, GS.9: how the editor writes. Without `ops` it edits the Original (the ID3 commands). In a set the parent
 * passes the set's commands: × leaves a line out, a changed line offers "Use the Original's", a left-out one "Bring
 * back"; each answers the set's effective guide.
 */
export type LineOps = {
  set: (viewId: number, dimensionId: number, spec: LineSpec) => Promise<DimensionGuide>;
  add: (viewId: number, dimensionId: number) => Promise<DimensionGuide>;
  remove: (line: GuideLine) => Promise<DimensionGuide>;
  restore?: (line: GuideLine) => Promise<DimensionGuide>;
  markOf?: (lineId: number) => GuideMark | null;
  /** The Original lines the set leaves out (every view; the editor shows this view's). */
  leftOut?: readonly GuideLine[];
};
const ORIGINAL_OPS: LineOps = {
  set: (viewId, dimensionId, spec) => dimensionGuideLineSet(viewId, dimensionId, spec),
  add: (viewId, dimensionId) => dimensionGuideLineAdd(viewId, dimensionId),
  remove: line => dimensionGuideLineRemove(line.id),
};
const MARK_WORDS: Partial<Record<GuideMark, string>> = { changed: 'Changed', added: 'Added', left_out: 'Left out' };
type Field = 'rule' | 'gap' | 'ends' | 'side' | 'direction' | 'part';

const RULES: { id: LineSpec['rule']; label: string }[] = [
  { id: 'extent', label: 'Outer edges' },
  { id: 'gap', label: 'Gap' },
  { id: 'spots', label: 'Named spot' },
];
/** LC8 (b): a list field's one rule. */
const PARTS_RULES: { id: LineSpec['rule']; label: string }[] = [{ id: 'parts', label: 'Repeated parts' }];

/** LC6 (b): a list dimension's part name from its shown name: lower-cased, one trailing "s" dropped. */
export function partNameOf(name: string): string {
  const lower = name.trim().toLowerCase();
  return (lower.endsWith('s') ? lower.slice(0, -1) : lower).slice(0, 40);
}
const SIDES: { id: Side; label: string }[] = [
  { id: 'top', label: 'Top' }, { id: 'bottom', label: 'Bottom' }, { id: 'left', label: 'Left' }, { id: 'right', label: 'Right' },
];
const NTH = ['1st gap', '2nd gap', '3rd gap', '4th gap'];
const DEFAULT_GAP_AT = 0.10;

export function parseSpec(text: string): LineSpec {
  const raw = JSON.parse(text) as Partial<LineSpec>;
  const named = (end: SpotEnd | undefined) => end !== undefined && end !== 'floor';
  return {
    ...raw,
    rule: raw.rule ?? 'extent',
    side: raw.side ?? 'bottom',
    row: raw.row ?? 0,
    direction: raw.direction ?? (raw.rule === 'spots' && named(raw.a) && named(raw.b) ? 'aligned' : 'straight'),
    flip: raw.flip ?? false,
  };
}

/** What the list says under a line's name: "Outer edges · bottom · row 1" (rows shown from 1). */
export function lineSummary(spec: LineSpec): string {
  if (spec.rule === 'spots') return `Named spot · ${spec.direction}`;
  if (spec.rule === 'parts') return `Repeated parts · ${spec.part ?? ''} · ${spec.side} · row ${spec.row + 1}${spec.total ? ' · total' : ''}`;
  return `${spec.rule === 'gap' ? 'Gap' : 'Outer edges'} · ${spec.side} · row ${spec.row + 1}`;
}

function endDraft(end: SpotEnd | undefined): EndDraft {
  if (end === 'floor') return { floor: true, name: '' };
  return { floor: false, name: end?.spot ?? '' };
}
function pickValue(pick: Pick | undefined): string {
  return typeof pick === 'object' ? `nth:${pick.nth}` : pick ?? 'outermost';
}
function failure(error: unknown): string {
  const place = error as { code?: string; data?: Record<string, string> };
  if (place.code === 'line_place_taken' && place.data) {
    const side = place.data.side ?? 'This side';
    const row = Number(place.data.row ?? 0) + 1;
    return `${side[0].toUpperCase()}${side.slice(1)} row ${row} already has a line`;
  }
  const text = error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
  return (error as { code?: string }).code === 'invalid_value' ? `Invalid value: ${text}` : text;
}

type Segment = { x1: number; y1: number; x2: number; y2: number };

/** Where a rule sits on the example's box, schematically (the editor shows rules, not measurements). */
function schematic(spec: LineSpec, span?: [number, number]): Segment {
  const out = 84 + spec.row * 5;
  const near = 16 - spec.row * 5;
  const [from, to] = span ?? (spec.rule === 'gap' ? [32, 68] : spec.rule === 'spots' ? [28, 72] : [20, 80]);
  const tilt = spec.rule === 'spots' && spec.direction === 'aligned' ? 5 : 0;
  switch (spec.side) {
    case 'top': return { x1: from, y1: near + tilt, x2: to, y2: near - tilt };
    case 'left': return { x1: near + tilt, y1: from, x2: near - tilt, y2: to };
    case 'right': return { x1: out - tilt, y1: from, x2: out + tilt, y2: to };
    default: return { x1: from, y1: out + tilt, x2: to, y2: out - tilt };
  }
}

/** LC8 (b): a repeated-parts line drawn as three segments on its side, and its total one row further out when on. */
function partsSchematic(spec: LineSpec): { segments: Segment[]; total: Segment | null } {
  const spans: [number, number][] = [[20, 38], [41, 59], [62, 80]];
  return {
    segments: spans.map(span => schematic(spec, span)),
    total: spec.total ? schematic({ ...spec, row: spec.row + 1 }, [20, 80]) : null,
  };
}

/**
 * The line editor of one view (08D §5.1, §5.3; design page §5): the example picture with the view's lines, the list
 * of lines, and the form of the selected line. Each change is one `dimension_guide_line_set` and the guide it answers
 * is what is shown. The example is the template shot's example photo, else the view's kept reference drawing (its
 * kept lines, no numbers), else a plain placeholder.
 */
export function DimensionLineEditor({ guide, view, shot, examplePath, hasReference, nameOf, isList = () => false, onSaved, aside, ops = ORIGINAL_OPS }: {
  guide: DimensionGuide;
  view: GuideView;
  /** The source shot's number in the template, or null when the view has no shot. */
  shot: number | null;
  examplePath: string | null;
  hasReference: boolean;
  nameOf: (dimensionId: number) => string;
  /** LC8 (b): whether the dimension shows a list field (its lines are repeated parts). */
  isList?: (dimensionId: number) => boolean;
  onSaved: (guide: DimensionGuide) => void;
  aside?: ReactNode;
  ops?: LineOps;
}) {
  const inSet = ops !== ORIGINAL_OPS;
  const lines = guide.lines.filter(line => line.view_id === view.id);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const selected: GuideLine | null = lines.find(line => line.id === selectedId) ?? lines[0] ?? null;
  const spec = selected ? parseSpec(selected.spec) : null;
  // "Named spot" chosen but its two ends not typed yet: nothing is saved until the ends are valid.
  const [drafting, setDrafting] = useState(false);
  const [ends, setEnds] = useState<{ a: EndDraft; b: EndDraft }>({ a: endDraft(undefined), b: endDraft(undefined) });
  const [error, setError] = useState<{ field: Field; text: string } | null>(null);
  const [referenceUrl, setReferenceUrl] = useState<string | null>(null);

  useEffect(() => {
    setDrafting(false);
    setError(null);
    const saved = selected ? parseSpec(selected.spec) : null;
    setEnds({ a: endDraft(saved?.a), b: endDraft(saved?.b) });
    // Re-read the ends only when another line is shown or its saved rule changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selected?.id, selected?.spec]);

  const showReference = !examplePath && hasReference;
  useEffect(() => {
    let live = true;
    if (!showReference) { setReferenceUrl(null); return; }
    illustrationReferenceRender(view.id, selected?.id ?? null).then(path => { if (live) setReferenceUrl(illustrationUrl(path)); }).catch(() => undefined);
    return () => { live = false; };
  }, [showReference, view.id, selected?.id]);

  const save = async (dimensionId: number, next: LineSpec, field: Field): Promise<DimensionGuide | null> => {
    const clean: LineSpec = next.rule === 'parts'
      ? { rule: 'parts', part: next.part ?? '', total: next.total ?? false, side: next.side, row: next.row, direction: 'straight', flip: false }
      : next.rule === 'extent'
      ? { rule: 'extent', side: next.side, row: next.row, direction: 'straight', flip: false }
      : next.rule === 'gap'
        ? { rule: 'gap', at: next.at ?? DEFAULT_GAP_AT, pick: next.pick ?? 'outermost', side: next.side, row: next.row, direction: 'straight', flip: false }
        : { rule: 'spots', a: next.a, b: next.b, side: next.side, row: next.row, direction: next.direction, flip: next.direction === 'aligned' ? next.flip : false };
    try {
      const saved = await ops.set(view.id, dimensionId, clean);
      setError(null);
      setDrafting(false);
      onSaved(saved);
      return saved;
    } catch (cause) {
      setError({ field, text: failure(cause) });
      return null;
    }
  };
  const patch = (changes: Partial<LineSpec>, field: Field) => { if (selected && spec) void save(selected.dimension_id, { ...spec, ...changes }, field); };

  /** The two ends as typed; saved once both are a name or the floor (at most one floor). */
  const commitEnds = (next: { a: EndDraft; b: EndDraft }, direction?: Direction, flip?: boolean) => {
    setEnds(next);
    if (!selected || !spec) return;
    const valid = (end: EndDraft) => end.floor || end.name.trim() !== '';
    if (!valid(next.a) || !valid(next.b) || (next.a.floor && next.b.floor)) return;
    const end = (draft: EndDraft): SpotEnd => (draft.floor ? 'floor' : { spot: draft.name.trim() });
    const anyFloor = next.a.floor || next.b.floor;
    const wasTwoNames = spec.rule === 'spots' && spec.a !== 'floor' && spec.b !== 'floor';
    const nextDirection: Direction = anyFloor ? 'straight' : direction ?? (wasTwoNames ? spec.direction : 'aligned');
    const wanted: LineSpec = { ...spec, rule: 'spots', a: end(next.a), b: end(next.b), direction: nextDirection, flip: nextDirection === 'aligned' ? flip ?? spec.flip : false };
    // Leaving a field without changing anything saves nothing.
    if (spec.rule === 'spots' && JSON.stringify([spec.a, spec.b, spec.direction, spec.flip]) === JSON.stringify([wanted.a, wanted.b, wanted.direction, wanted.flip])) return;
    void save(selected.dimension_id, wanted, direction ? 'direction' : 'ends');
  };

  const shownRule = drafting ? 'spots' : spec?.rule;
  const anyFloor = ends.a.floor || ends.b.floor;
  const shownDirection: Direction = anyFloor ? 'straight' : drafting ? 'aligned' : spec?.direction ?? 'straight';
  const offered = guide.dimensions.filter(dimension => !lines.some(line => line.dimension_id === dimension.id));
  const fieldError = (field: Field) => error?.field === field && <p role="alert" className="guide-field-error">{error.text}</p>;
  const endField = (key: 'a' | 'b', label: string) => (
    <div className="guide-end">
      <Input aria-label={label} placeholder="e.g. top left corner of the backrest" disabled={ends[key].floor} value={ends[key].floor ? '' : ends[key].name}
        onChange={event => setEnds({ ...ends, [key]: { floor: false, name: event.target.value } })}
        onBlur={() => commitEnds(ends)}
        onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
      <label className="guide-floor"><input type="checkbox" aria-label={`${label} is the floor`} checked={ends[key].floor}
        onChange={event => commitEnds({ ...ends, [key]: { floor: event.target.checked, name: '' } })} /> Floor</label>
    </div>
  );

  return <>
    <figure className="guide-example" aria-label={`Example for ${view.name}`}>
      <div className="guide-example-art">
        {examplePath ? <img className="guide-example-photo" src={previewUrl(examplePath)} alt={`Example photo for shot ${shot ?? ''}`.trim()} draggable={false} />
          : showReference ? (referenceUrl ? <img className="guide-example-reference checker" src={referenceUrl} alt={`${view.name} reference drawing with its lines`} draggable={false} /> : null)
            : <div className="guide-example-placeholder">{view.name}</div>}
        {!showReference && (
          <svg className="guide-example-lines" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
            {lines.map(line => {
              const shownSpec = parseSpec(line.spec);
              const chosen = line.id === selected?.id ? 'true' : 'false';
              if (shownSpec.rule === 'parts') {
                const { segments, total } = partsSchematic(shownSpec);
                return <g key={line.id} data-testid={`example-line-${line.id}`} data-selected={chosen}>
                  {segments.map((at, index) => <line key={index} data-testid="guide-part-segment" vectorEffect="non-scaling-stroke" {...at} />)}
                  {total && <line data-testid="guide-part-total" vectorEffect="non-scaling-stroke" {...total} />}
                </g>;
              }
              const at = schematic(shownSpec);
              return <line key={line.id} data-testid={`example-line-${line.id}`} data-selected={chosen} vectorEffect="non-scaling-stroke" {...at} />;
            })}
          </svg>
        )}
      </div>
      <figcaption>{examplePath ? `The template's example for shot ${shot ?? ''}, in black and white.`.replace('  ', ' ')
        : showReference ? 'The kept reference drawing with its lines.' : 'No example photo for this shot yet.'}</figcaption>
    </figure>
    <div className="guide-lines-column">
      <section aria-label={`Lines on ${view.name}`} className="guide-lines">
        <h4 className="section-caps">Lines on {view.name}</h4>
        <ul className="guide-rows">
          {lines.map(line => {
            const name = nameOf(line.dimension_id);
            const mark = ops.markOf?.(line.id) ?? null;
            return <li key={line.id} className="guide-row" data-testid={`guide-line-${line.id}`} data-selected={line.id === selected?.id ? 'true' : 'false'}>
              <button type="button" className="guide-line-pick" aria-pressed={line.id === selected?.id} onClick={() => setSelectedId(line.id)}>
                <b>{name}</b>
                <span>{lineSummary(parseSpec(line.spec))}</span>
              </button>
              {mark && MARK_WORDS[mark] && <span className="template-card-mark" data-mark={mark}>{MARK_WORDS[mark]}</span>}
              {mark === 'changed' && ops.restore && <Button type="button" variant="link" size="sm" aria-label={`Use the Original's ${name} line`}
                onClick={() => { void ops.restore!(line).then(onSaved).catch(cause => setError({ field: 'rule', text: failure(cause) })); }}>Use the Original's</Button>}
              <button type="button" className="template-icon-button" aria-label={inSet ? `Leave out line ${name}` : `Remove line ${name}`}
                onClick={() => { void ops.remove(line).then(onSaved).catch(cause => setError({ field: 'rule', text: failure(cause) })); }}><X aria-hidden /></button>
            </li>;
          })}
          {(ops.leftOut ?? []).filter(line => line.view_id === view.id).map(line => {
            const name = nameOf(line.dimension_id);
            return <li key={`left-out-${line.id}`} className="guide-row guide-faded" data-testid={`guide-line-left-out-${line.id}`}>
              <span className="guide-line-pick"><b>{name}</b><span>{lineSummary(parseSpec(line.spec))}</span></span>
              <span className="template-card-mark" data-mark="left_out">Left out</span>
              {ops.restore && <Button type="button" variant="outline" size="sm" aria-label={`Bring back line ${name}`}
                onClick={() => { void ops.restore!(line).then(onSaved).catch(cause => setError({ field: 'rule', text: failure(cause) })); }}>Bring back</Button>}
            </li>;
          })}
        </ul>
        <ChoiceSelect className="guide-add" aria-label="Add line" value="" disabled={offered.length === 0}
          placeholder={offered.length === 0 && guide.dimensions.length > 0 ? 'Every dimension has a line here' : '＋ Add line'}
          choices={offered.map(dimension => ({ value: String(dimension.id), label: nameOf(dimension.id) }))}
          onValueChange={value => {
            const dimensionId = Number(value);
            if (!dimensionId) return;
            void ops.add(view.id, dimensionId).then(saved => {
              setError(null);
              onSaved(saved);
              const added = saved?.lines.find(line => line.view_id === view.id && line.dimension_id === dimensionId);
              if (added) setSelectedId(added.id);
            }).catch(cause => setError({ field: 'side', text: failure(cause) }));
          }} />
        {selected && spec && (
          <form className="guide-line-form" aria-label={`Line ${nameOf(selected.dimension_id)}`} onSubmit={event => event.preventDefault()}>
            <div className="guide-field">
              <label id="guide-placed-by">Placed by</label>
              <div className="guide-segment" role="group" aria-labelledby="guide-placed-by">
                {(isList(selected.dimension_id) ? PARTS_RULES : RULES).map(rule => <button key={rule.id} type="button" aria-pressed={shownRule === rule.id} onClick={() => {
                  if (rule.id === 'parts') {
                    if (spec.rule !== 'parts') patch({ rule: 'parts', part: partNameOf(nameOf(selected.dimension_id)), total: false }, 'rule');
                    return;
                  }
                  if (rule.id === 'spots') {
                    if (spec.rule !== 'spots') { setDrafting(true); setEnds({ a: endDraft(undefined), b: endDraft(undefined) }); setError(null); }
                    return;
                  }
                  if (rule.id === 'gap') patch({ rule: 'gap', at: spec.rule === 'gap' ? spec.at : DEFAULT_GAP_AT, pick: spec.rule === 'gap' ? spec.pick : 'outermost' }, 'rule');
                  else patch({ rule: 'extent' }, 'rule');
                }}>{rule.label}</button>)}
              </div>
              {fieldError('rule')}
            </div>
            {shownRule === 'parts' && <>
              <div className="guide-field">
                <label htmlFor="guide-part-name">Part name</label>
                <Input id="guide-part-name" key={`part-${selected.id}-${spec.part}`} maxLength={40} defaultValue={spec.part ?? ''}
                  onBlur={event => { const part = event.target.value.trim(); if (part !== spec.part) patch({ part }, 'part'); }}
                  onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
                <label className="guide-floor"><input type="checkbox" aria-label="Show the total" checked={spec.total ?? false}
                  onChange={event => patch({ total: event.target.checked }, 'part')} /> Show the total</label>
                {fieldError('part')}
              </div>
            </>}
            {shownRule === 'gap' && (
              <div className="guide-field">
                <label htmlFor="guide-gap-height">Gap height</label>
                <div className="guide-inline">
                  <Input id="guide-gap-height" key={`gap-${selected.id}-${spec.at}`} type="number" min={1} max={99} step={1} className="guide-number" defaultValue={Math.round((spec.at ?? DEFAULT_GAP_AT) * 100)}
                    onBlur={event => { const at = Number(event.target.value) / 100; if (at !== spec.at) patch({ at }, 'gap'); }}
                    onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
                  <span className="health-detail">% of the piece&apos;s height</span>
                  <ChoiceSelect aria-label="Which gap" value={pickValue(spec.pick)}
                    choices={[{ value: 'outermost', label: 'Outermost' }, { value: 'widest', label: 'Widest' }, ...NTH.map((label, index) => ({ value: `nth:${index + 1}`, label }))]}
                    onValueChange={value => { if (value !== pickValue(spec.pick)) patch({ pick: value.startsWith('nth:') ? { nth: Number(value.slice(4)) } : value as Pick }, 'gap'); }} />
                </div>
                {fieldError('gap')}
              </div>
            )}
            {shownRule === 'spots' && <>
              <div className="guide-field">
                <label>Ends</label>
                {endField('a', 'End 1')}
                {endField('b', 'End 2')}
                <p className="health-detail">Name the spot as you would point at it, or tick Floor for the floor below the other end.</p>
                {fieldError('ends')}
              </div>
              <div className="guide-field">
                <label id="guide-direction">Direction</label>
                <div className="guide-inline">
                  <div className="guide-segment" role="group" aria-labelledby="guide-direction">
                    <button type="button" aria-pressed={shownDirection === 'straight'} onClick={() => commitEnds(ends, 'straight')}>Straight</button>
                    <button type="button" aria-pressed={shownDirection === 'aligned'} disabled={anyFloor} onClick={() => commitEnds(ends, 'aligned')}>Aligned</button>
                  </div>
                  {shownDirection === 'aligned' && !drafting && (
                    <button type="button" className="guide-pill" aria-pressed={spec.flip} onClick={() => commitEnds(ends, 'aligned', !spec.flip)}>Flip</button>
                  )}
                </div>
                {fieldError('direction')}
              </div>
            </>}
            <div className="guide-field">
              <label id="guide-side">Side</label>
              <div className="guide-inline">
                <div className="guide-segment" role="group" aria-labelledby="guide-side">
                  {SIDES.map(side => <button key={side.id} type="button" aria-pressed={spec.side === side.id} disabled={drafting} onClick={() => patch({ side: side.id }, 'side')}>{side.label}</button>)}
                </div>
                <label className="guide-row-field" htmlFor="guide-row-no">Row</label>
                <Input id="guide-row-no" key={`row-${selected.id}-${spec.row}`} type="number" min={1} max={9} step={1} className="guide-number" disabled={drafting} defaultValue={spec.row + 1}
                  onBlur={event => { const row = Math.max(0, Math.round(Number(event.target.value)) - 1); if (row !== spec.row) patch({ row }, 'side'); }}
                  onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
              </div>
              {fieldError('side')}
            </div>
          </form>
        )}
      </section>
      {aside}
    </div>
  </>;
}
