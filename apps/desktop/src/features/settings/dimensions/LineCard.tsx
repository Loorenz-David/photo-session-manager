import { useEffect, useId, useState } from 'react';
import { DangerTextButton, Disclosure, FieldSelect, FormGrid, PrimaryButton, QuietButton, Segmented } from '@/components/settings-kit';
import type { DimensionField, DimensionGuide } from '@/services/dimensionGuide';
import type { Placement, PageLine, SideChoice } from './lineModel';
import { memberNames } from './lineModel';
import { assistantTurn, besideHint, dimensionName, kindWords, lineSentence, partNameOf, questionOf, refusalWords, stateWords } from './words';

/** The design's distance unit: one row of lines is 34 of them (VA-D12; `distance = value / 34`). */
const ROW_UNITS = 34;
const SUM = 'sum';
const FIELD = 'field:';
const FREE_ANSWER = 'Or answer in your words, then ↵';

/** What the card asks of the page. Each is one change of the page (saved at once, undoable). */
export type LineCardActions = {
  /** Measures: another measurement, a sum of measurements, or a shop field added as a measurement first. */
  onMeasure: (pick: { dimensionId: number } | { sum: number[] } | { addKey: string }) => void;
  onPlacement: (placement: Placement) => void;
  /** Fine placement: keys of the line's spec to set (`undefined` takes a key out). */
  onSpec: (patch: Record<string, unknown>) => void;
  onSide: (side: SideChoice) => void;
  onDelete: () => void;
  /** Accept: the assistant's proposal becomes the view's line (VA-D11). */
  onAccept: () => void;
  /** The owner's answer to the assistant's question: one of its choices, or their own words (SC.4). */
  onAnswer: (answer: { choice: string } | { text: string }) => void;
  /** "Set it by hand instead": the question is dropped and the owner picks the measurement. */
  onByHand: () => void;
};

/** The subject row of the Assistant's card: the line's name and its state. */
export function LineSubject({ line }: { line: PageLine }) {
  return <span className="sk-card-subject">
    <span className="sk-item-dot" data-dot={line.state} aria-hidden="true" />
    <span className="sk-card-subject-name">{line.name}</span>
    <span className="sk-card-subject-state">{stateWords(line.state)}</span>
  </span>;
}

/** A slider that shows its value while it moves and saves when it is let go (pointer up, a key, leaving it). */
function Range({ id, min, max, step = 1, value, text, onCommit }: {
  id: string; min: number; max: number; step?: number; value: number; text: (value: number) => string; onCommit: (value: number) => void;
}) {
  const [draft, setDraft] = useState(value);
  useEffect(() => { setDraft(value); }, [value]);
  const commit = () => { if (draft !== value) onCommit(draft); };
  return <span className="sk-range">
    <input id={id} type="range" min={min} max={max} step={step} value={draft} aria-valuetext={text(draft)}
      onChange={event => setDraft(Number(event.target.value))} onPointerUp={commit} onKeyUp={commit} onBlur={commit} />
    <output htmlFor={id}>{text(draft)}</output>
  </span>;
}

/** Between: the two ends in words: the assistant's when it gave them, else what the line's rule measures between. */
function betweenWords(line: PageLine): string {
  const ends = (line.spec?.ends ?? (line.draft ? { a: line.draft.a, b: line.draft.b } : null)) as { a?: { words?: string | null }; b?: { words?: string | null } } | null;
  if (ends?.a?.words && ends.b?.words) return `${ends.a.words} and ${ends.b.words}`;
  if (!line.ends) return 'Not placed on the drawing yet';
  switch (line.spec?.rule) {
    case 'extent': return 'The outer edges of the piece';
    case 'gap': return 'The two sides of the opening';
    case 'parts': return 'The two ends of each part';
    default: return 'The two dots on the drawing';
  }
}

/**
 * The selected line's card in the Assistant (book 08E VA-D11, VA-D12; master_plan_settings.md §4.9, §5 LX, RC, DR, SC).
 * A line the assistant is reading says so and offers nothing until it answers. A question shows the assistant's
 * question, one button per choice, a field for an answer in the owner's words (not for the offer to add a shop field)
 * and "Set it by hand instead". A proposal shows the assistant's sentence and "Accept" (the card's one primary button)
 * above the controls, which change the proposal without accepting it. A line the assistant could not tell, a line set
 * up by hand and a confirmed line show the controls: Measures (a measurement, "Sum of…" with its checklist, "Add from shop: <field>"), Between (with the hint to
 * drag the dots), Drawn (Across / Outside), Kind (shown; it follows the measurement), then behind "Fine placement":
 * Side, Distance, Number and, for a gap drawn Across, Drawn at; last "Delete line" (in a set "Leave out of this set").
 * A drawn line with no measurement yet says what to do first.
 */
export function LineCard({ line, guide, fields, taken, inSet, actions }: {
  line: PageLine;
  /** The guide being edited. */
  guide: DimensionGuide;
  /** The shop's eligible fields. */
  fields: readonly DimensionField[];
  /** The measurements other lines of the view already draw (a view has one line per measurement). */
  taken: readonly number[];
  inSet: boolean;
  actions: LineCardActions;
}) {
  const base = useId();
  // "Sum of…" chosen: the measurements ticked so far (null: the checklist is closed).
  const [summing, setSumming] = useState<number[] | null>(null);
  useEffect(() => { setSumming(null); }, [line.id]);

  const spec = line.spec;
  const confirmed = line.draft === null;
  const draft = line.draft;
  const proposed = line.state === 'proposed';
  // A reason that is one of AV's codes (the assistant went off between the page's read and the ask) is said in words.
  const sentence = line.state === 'unplaced' && draft?.reason
    ? refusalWords(draft.reason) === draft.reason ? draft.reason : `${refusalWords(draft.reason)}. ${lineSentence('unplaced')}`
    : lineSentence(line.state, draft?.sentence ?? null, assistantTurn(draft?.history) !== null);
  // The owner's own words for an answer, until Enter sends them.
  const [free, setFree] = useState('');
  useEffect(() => { setFree(''); }, [line.id, draft?.question]);
  const offered = guide.dimensions.filter(dimension => dimension.id === line.dimensionId || !taken.includes(dimension.id));
  const shopFields = fields.filter(field => !guide.dimensions.some(dimension => dimension.attribute_key === field.key));
  const measures = summing !== null || line.members.length > 0 ? SUM : line.dimensionId === null ? '' : String(line.dimensionId);
  const horizontal = line.ends ? Math.abs(line.ends.b.x - line.ends.a.x) >= Math.abs(line.ends.b.y - line.ends.a.y) : line.side === 'top' || line.side === 'bottom';
  const ruled = spec?.rule === 'extent' || spec?.rule === 'parts';
  const numberSide = typeof spec?.number_side === 'string' ? spec.number_side : 'on';
  const distance = Math.round((typeof spec?.distance === 'number' ? spec.distance : 0) * ROW_UNITS);
  const drawnAt = Math.round((typeof spec?.across_height === 'number' ? spec.across_height : 0.5) * 100);
  const names = memberNames(guide, line.members, fields);
  const part = typeof spec?.part === 'string' && spec.part !== '' ? spec.part : partNameOf(line.name);
  const canChooseBeside = line.placement === 'outside' && spec?.direction !== 'aligned';
  const sideOptions = horizontal
    ? [{ value: 'top' as const, label: 'Top' }, { value: 'bottom' as const, label: 'Bottom' }]
    : [{ value: 'left' as const, label: 'Left' }, { value: 'right' as const, label: 'Right' }];
  const choices: { value: SideChoice; label: string }[] = canChooseBeside ? [...sideOptions, { value: 'beside', label: 'Beside the part' }] : sideOptions;
  // BE10 (a)–(b): an Outside, Straight line may stand Beside the part; its side is then the fallback, named in the hint.
  const besideOn = line.beside && canChooseBeside;
  const sideRow = { label: 'Side', id: `${base}-side`, control: <><Segmented<SideChoice> id={`${base}-side`} aria-label="Side" value={besideOn ? 'beside' : line.side}
    options={choices} onChange={actions.onSide} />{besideOn && <p className="sk-card-hint">{besideHint(line.side)}</p>}</> };

  if (line.state === 'thinking') return <div className="sk-card"><p className="sk-card-sentence">{sentence}</p></div>;
  if (line.state === 'question' && draft) {
    const asked = questionOf(draft.question);
    return <div className="sk-card">
      <p className="sk-card-question">{asked?.text ?? draft.sentence}</p>
      <div className="sk-card-choices">
        {(asked?.choices ?? []).map(choice => <QuietButton key={choice} onClick={() => actions.onAnswer({ choice })}>{choice}</QuietButton>)}
      </div>
      {draft.add_field === null && <input className="sk-card-answer" type="text" aria-label={FREE_ANSWER} placeholder={FREE_ANSWER} value={free}
        onChange={event => setFree(event.target.value)}
        onKeyDown={event => {
          if (event.key !== 'Enter' || free.trim() === '') return;
          event.preventDefault();
          setFree('');
          actions.onAnswer({ text: free.trim() });
        }} />}
      <QuietButton onClick={actions.onByHand}>Set it by hand instead</QuietButton>
      <DangerTextButton onClick={actions.onDelete}>Delete line</DangerTextButton>
    </div>;
  }

  return <div className="sk-card">
    {sentence && <p className={proposed ? 'sk-card-proposal' : 'sk-card-sentence'}>{sentence}</p>}
    {proposed && <div><PrimaryButton onClick={actions.onAccept}>Accept</PrimaryButton></div>}
    <FormGrid rows={[
      { label: 'Measures', id: `${base}-measures`, control: <FieldSelect id={`${base}-measures`} value={measures}
        options={[
          ...offered.map(dimension => ({ value: String(dimension.id), label: dimensionName(dimension, fields) })),
          { value: SUM, label: 'Sum of…' },
          ...shopFields.map(field => ({ value: `${FIELD}${field.key}`, label: `Add from shop: ${field.label}` })),
        ]}
        onChange={value => {
          if (value === SUM) { setSumming(line.members); return; }
          setSumming(null);
          if (value.startsWith(FIELD)) actions.onMeasure({ addKey: value.slice(FIELD.length) });
          else if (value !== '' && Number(value) !== line.dimensionId) actions.onMeasure({ dimensionId: Number(value) });
        }} /> },
      { label: 'Between', id: `${base}-between`, control: <span id={`${base}-between`} className="sk-card-text">{betweenWords(line)}</span> },
      { label: 'Drawn', id: `${base}-drawn`, control: <Segmented id={`${base}-drawn`} aria-label="Drawn" value={line.placement} disabled={ruled}
        options={[{ value: 'across', label: 'Across' }, { value: 'outside', label: 'Outside' }]} onChange={actions.onPlacement} /> },
      { label: 'Kind', id: `${base}-kind`, control: <span id={`${base}-kind`} className="sk-card-text">{kindWords(line.kind, part, names)}</span> },
    ]} />
    {summing !== null && <fieldset className="sk-card-checks">
      {guide.dimensions.map(dimension => <label key={dimension.id}>
        <input type="checkbox" checked={summing.includes(dimension.id)}
          onChange={event => setSumming(guide.dimensions.map(candidate => candidate.id).filter(id => (id === dimension.id ? event.target.checked : summing.includes(id))))} />
        {dimensionName(dimension, fields)}
      </label>)}
      <div><QuietButton disabled={summing.length < 2} onClick={() => { const members = summing; setSumming(null); actions.onMeasure({ sum: members }); }}>Add sum line</QuietButton></div>
    </fieldset>}
    <p className="sk-card-hint">Drag the dots on the drawing to move an end</p>
    {confirmed && spec && <Disclosure label="Fine placement">
      <FormGrid rows={[
        ...(line.placement === 'outside' ? [sideRow] : []),
        ...(line.placement === 'outside' ? [{ label: 'Distance', id: `${base}-distance`, control: <Range id={`${base}-distance`} min={-10} max={60} value={distance} text={String}
          onCommit={value => actions.onSpec({ distance: value === 0 ? undefined : Math.round(value / ROW_UNITS * 100) / 100 })} /> }] : []),
        { label: 'Number', id: `${base}-number`, control: <Segmented id={`${base}-number`} aria-label="Number" value={numberSide}
          options={horizontal
            ? [{ value: 'on', label: 'On line' }, { value: 'above', label: 'Above' }, { value: 'below', label: 'Below' }]
            : [{ value: 'on', label: 'On line' }, { value: 'left', label: 'Left' }, { value: 'right', label: 'Right' }]}
          onChange={value => actions.onSpec({ number_side: value === 'on' ? undefined : value })} /> },
        ...(spec.rule === 'gap' && line.placement === 'across' ? [{ label: 'Drawn at', id: `${base}-at`, control: <Range id={`${base}-at`} min={5} max={95} step={5} value={drawnAt} text={value => `${value} %`}
          onCommit={value => actions.onSpec({ across_height: value / 100 })} /> }] : []),
      ]} />
    </Disclosure>}
    {proposed && <Disclosure label="Fine placement">
      <FormGrid rows={[
        sideRow,
      ]} />
      <p className="sk-card-hint">The side is used when the line is drawn Outside. Distance and the number&apos;s place can be set once the line is accepted.</p>
    </Disclosure>}
    <DangerTextButton onClick={actions.onDelete}>{inSet && confirmed ? 'Leave out of this set' : 'Delete line'}</DangerTextButton>
  </div>;
}
