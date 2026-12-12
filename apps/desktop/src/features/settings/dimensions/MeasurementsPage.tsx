import { useCallback, useEffect, useId, useMemo, useRef, useState } from 'react';
import { Input } from '@/components/ui/input';
import {
  DangerTextButton, Dialog, FieldSelect, FormGrid, ItemList, Menu, NOT_MADE, PageHeader, QuietButton, QuietSelect, SaveStatus, Switch, UndoButton,
  useSaveStatus, useUndoStack, type ItemRow, type SelectOption,
} from '@/components/settings-kit';
import { freshRead, qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import {
  dimensionGuideCountFieldSet, dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideSetCountFieldSet, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionsReorder, dimensionGuideSetDimensionAdd, dimensionGuideSetDimensionField, dimensionGuideSetLeaveOut,
  dimensionGuideSetRestore, type DimensionField, type DimensionGuide, type GuideSetView,
} from '@/services/dimensionGuide';
import { dimensionName, fieldChoices, type GuideDimension } from './words';
import { drawnIn, inverseOf, inverseOfSet, type GuideChange, type GuideSetChange, type UndoPage, type UndoSetPage } from './guideUndo';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** UD.6: a text field saves this long after the last keystroke. */
const TEXT_PAUSE_MS = 600;

/** 08D §19: what kind of shop field a measurement shows, in the list's words. */
const KIND_WORDS: Record<string, string> = { dimension: 'Dimension', decimal: 'Decimal', decimal_list: 'List of decimals' };

/** §4.9: a row's mark in a set (none for a measurement the set keeps as the Original has it). */
const MARK_WORDS: Record<string, string> = { added: 'Added in this set', changed: 'Changed in this set', left_out: 'Left out of this set' };

/** GS.3: why a set's measurement cannot be renamed, hinted or made required here. */
const ORIGINAL_ONLY = "A measurement's name is changed in the Original";

/** MT2 (MC-MT9): a count field whose definition is no longer in the form. */
function missingCount(key: string): string {
  return `${key} (not in the form)`;
}

/** A left-out row's id in the list: it is restored from its row and never selected. */
const GHOST = 'left-out:';

/** A row's second line: the shop field and its kind, or that the shop no longer has the field. */
function fieldLine(dimension: GuideDimension, fields: readonly DimensionField[]): string {
  if (dimension.field_missing) return 'This field is not in the shop';
  const field = fields.find(candidate => candidate.key === dimension.attribute_key);
  if (!field) return dimension.attribute_key;
  return `${field.label} · ${KIND_WORDS[field.core_type] ?? field.core_type}`;
}

/**
 * A text of the form that saves by itself (UD.6): on Enter, on leaving the field, and after a pause in typing. An
 * unchanged text saves nothing; an empty one saves `null`. What was typed stays in the field when its save fails; a
 * later answer of the Mac (`shown`) puts the saved text back unless the field is being typed in.
 */
function TextField({ id, value, shown, placeholder, maxLength, onSave, disabled, title }: {
  id: string;
  /** The saved text. */
  value: string | null;
  /** Changes with each answered guide. */
  shown: unknown;
  placeholder: string;
  maxLength: number;
  onSave: (next: string | null) => void;
  disabled?: boolean;
  title?: string;
}) {
  const [draft, setDraft] = useState(value ?? '');
  // The text last saved, or sent to be saved, from here.
  const sent = useRef(value);
  const input = useRef<HTMLInputElement>(null);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => {
    sent.current = value;
    if (document.activeElement !== input.current) setDraft(value ?? '');
  }, [value, shown]);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const commit = (text: string) => {
    window.clearTimeout(timer.current);
    const next = text.trim() === '' ? null : text.trim();
    if (next === sent.current) return;
    sent.current = next;
    onSave(next);
  };
  return <Input ref={input} id={id} value={draft} placeholder={placeholder} maxLength={maxLength} disabled={disabled} title={title}
    onChange={event => {
      const text = event.target.value;
      setDraft(text);
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => commit(text), TEXT_PAUSE_MS);
    }}
    onKeyDown={event => { if (event.key === 'Enter') commit(draft); }}
    onBlur={() => commit(draft)} />;
}

/**
 * The selected measurement's details (VA-D6): Name, Field, Hint, Required, then Remove. No Save button (VA-D3). In a
 * set (`inSet`: GS.3, GS.9) the name, the hint and Required are the Original's and cannot be changed; the field only
 * of a measurement the set added (`own`); the last button leaves it out of the set.
 */
function MeasurementForm({ dimension, guide, fields, inSet, own, counts, countChanged, onUpdate, onField, onCountField, onRemove }: {
  dimension: GuideDimension;
  guide: DimensionGuide;
  fields: readonly DimensionField[];
  inSet: boolean;
  own: boolean;
  /** MT2 (MC-MT9): the item type's whole-number fields a list measurement may count by. */
  counts: readonly SelectOption[];
  /** In a set: this measurement is marked changed (an Original measurement's only change in a set is its count). */
  countChanged: boolean;
  onUpdate: (patch: Partial<Pick<GuideDimension, 'label' | 'hint' | 'required'>>) => void;
  onField: (key: string) => void;
  onCountField: (key: string | null) => void;
  onRemove: () => void;
}) {
  const base = useId();
  const field = fields.find(candidate => candidate.key === dimension.attribute_key);
  const fixed = inSet ? { disabled: true, title: ORIGINAL_ONLY } : {};
  // MT2 (MC-MT9): "Count field", for a list measurement only: None, then the type's whole-number fields; a count field
  // whose definition is gone is shown as missing.
  const isList = field?.core_type === 'decimal_list';
  const countKey = dimension.count_key ?? null;
  const countOptions: SelectOption[] = [{ value: '', label: 'None' }, ...counts];
  if (countKey !== null && !counts.some(option => option.value === countKey)) countOptions.push({ value: countKey, label: missingCount(countKey) });
  const countRow = isList ? [{
    label: 'Count field', id: `${base}-count`, control: <span className="sk-count-field" style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
      <FieldSelect id={`${base}-count`} value={countKey ?? ''} options={countOptions} onChange={key => onCountField(key === '' ? null : key)} />
      {inSet && countChanged && <span className="sk-item-sub">{MARK_WORDS.changed}</span>}
    </span>,
  }] : [];
  return <section className="sk-page-form" aria-label={dimensionName(dimension, fields)}>
    <FormGrid rows={[
      { label: 'Name', id: `${base}-name`, control: <TextField id={`${base}-name`} value={dimension.label} shown={guide} placeholder={field?.label ?? dimension.attribute_key} maxLength={60}
        onSave={label => onUpdate({ label })} {...fixed} /> },
      { label: 'Field', id: `${base}-field`, control: <FieldSelect id={`${base}-field`} value={dimension.attribute_key} options={fieldChoices(dimension, guide.dimensions, fields)}
        disabled={inSet && !own} onChange={key => { if (key && key !== dimension.attribute_key) onField(key); }} /> },
      ...countRow,
      { label: 'Hint', id: `${base}-hint`, control: <TextField id={`${base}-hint`} value={dimension.hint} shown={guide} placeholder="How to measure it" maxLength={120}
        onSave={hint => onUpdate({ hint })} {...fixed} /> },
      { label: 'Required', id: `${base}-required`, control: <Switch id={`${base}-required`} checked={dimension.required} onChange={required => onUpdate({ required })} {...fixed} /> },
    ]} />
    <DangerTextButton onClick={onRemove}>{inSet ? 'Leave out of this set' : 'Remove measurement'}</DangerTextButton>
  </section>;
}

/**
 * Settings → Dimensions → Measurements (book 08E VA-D6; master_plan_settings.md §4.2, §5 UD): what an item type is
 * measured for, in measuring order, on the Settings kit: the list, "+ Add from the shop" (the shop's eligible fields
 * not yet in the guide), and the selected measurement's details under it. Always saved (VA-D3, UD.1): every change is
 * one existing command followed by the header's save status; its inverse goes on the page's undo stack (UD.3–UD.4,
 * `guideUndo.ts`), which a removal confirmed in the dialog, another item type and another set clear (UD.5). Without an
 * item type (no type has a shooting template) it says to make one first.
 *
 * Sets (IC2 GS.3, GS.9): when the type's template has sets the header has a "Set" select (the Original first). A set's
 * page lists the set's measurements with their marks, then the Original ones it leaves out (faded, with Restore), and
 * changes them only through the set's commands: add, the field of one it added, leave out, restore.
 */
export function MeasurementsPage({ itemType, setId, onSet, onOpenTemplates }: {
  /** The item type from the drawer's scope picker; empty when no type has a template. */
  itemType: string;
  /** The open set; `null` is the Original. */
  setId: number | null;
  /** The header's "Set" select asks for another set (`null`: the Original). */
  onSet?: (setId: number | null) => void;
  /** "Shooting templates": the page asks the shell for that category. */
  onOpenTemplates?: () => void;
}) {
  const save = useSaveStatus();
  const undo = useUndoStack(save);
  const typed = itemType !== '';
  // Read again at each open and each choice of a type (they follow the template and the shop).
  const guideRead = useWindowQuery({ ...reads.dimensionGuide(itemType), enabled: typed, staleTime: 0 });
  const fieldsRead = useWindowQuery({ ...reads.dimensionFields(), enabled: typed, staleTime: 0 });
  const guide = guideRead.data ?? null;
  const fields = useMemo(() => fieldsRead.data ?? [], [fieldsRead.data]);
  // MT2 (MC-MT9): the type's form fields; the whole-number ones are what a list measurement may count by.
  const formFields = useWindowQuery({ ...reads.ruleFields(itemType), enabled: typed }).data;
  const counts = useMemo<SelectOption[]>(() => (formFields ?? []).filter(field => field.kind === 'integer').map(field => ({ value: field.key, label: field.label })), [formFields]);
  // GS.9: the template's sets (kept: Shooting templates keeps them current); none, or unreadable, is a type without sets.
  const templateId = useWindowQuery({ ...reads.templates(), enabled: typed }).data?.find(summary => summary.item_type === itemType)?.id;
  const rulesRead = useWindowQuery({ ...reads.rules(templateId ?? 0), enabled: typed && templateId !== undefined });
  const sets = useMemo(() => rulesRead.data ?? [], [rulesRead.data]);
  const inSet = setId !== null;
  const setRead = useWindowQuery({ ...reads.dimensionSet(itemType, setId ?? 0), enabled: typed && inSet, staleTime: 0 });
  const setView = inSet ? setRead.data ?? null : null;
  // What the list shows: the Original, or the open set's guide.
  const shown = inSet ? setView?.guide ?? null : guide;
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  // ↑/↓: the order asked for shows at once and stays while its save is pending or failed (UD.1).
  const [askedOrder, setAskedOrder] = useState<number[] | null>(null);
  const [removing, setRemoving] = useState<{ dimension: GuideDimension; views: string[] } | null>(null);

  // The guide as the Mac last answered it: a change is built from it when its turn comes, so two quick changes never
  // send each other's old values (an update carries the label, the hint and required together).
  const latest = useRef<DimensionGuide | null>(guide);
  latest.current = guide;
  const latestSet = useRef<GuideSetView | null>(setView);
  latestSet.current = setView;
  // The page's scope (UD.5): a change answered after another item type or set was chosen pushes nothing on the new stack.
  const scope = useRef(0);
  const turns = useRef<Promise<unknown>>(Promise.resolve());
  const inTurn = useCallback(<T,>(step: () => Promise<T>): Promise<T> => {
    const result = turns.current.then(step, step);
    turns.current = result.catch(() => undefined);
    return result;
  }, []);
  const show = useCallback((next: DimensionGuide) => {
    latest.current = next;
    // QC7: the answered guide is the kept one (the drawer's count and views follow it).
    writeAnswer(qk.dimensionGuide(next.item_type), next);
    setAskedOrder(null);
    setError(null);
  }, []);
  const undoPage = useMemo<UndoPage>(() => ({ guide: () => latest.current, show }), [show]);
  const showSet = useCallback((next: GuideSetView) => {
    latestSet.current = next;
    writeAnswer(qk.dimensionSet(next.guide.item_type, next.set_id), next);
    setError(null);
  }, []);
  const undoSetPage = useMemo<UndoSetPage>(() => ({ set: () => latestSet.current, show: showSet }), [showSet]);
  const { clear } = undo;
  useEffect(() => {
    scope.current += 1;
    clear();
    setSelectedId(null);
    setError(null);
    setAskedOrder(null);
    setRemoving(null);
  }, [itemType, setId, clear]);
  // A set deleted in Shooting templates while it was open here: back to the Original.
  const setGone = inSet && rulesRead.data !== undefined && !rulesRead.data.some(rule => rule.id === setId);
  useEffect(() => { if (setGone) onSet?.(null); }, [setGone, onSet]);

  if (!typed) return <div className="sk-page">
    <PageHeader title="Measurements" />
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">Make a shooting template first.</p>
      <div><QuietButton onClick={onOpenTemplates}>Shooting templates</QuietButton></div>
    </div></div>
  </div>;

  const fail = (cause: unknown): never => { setError(message(cause)); throw cause; };

  /**
   * UD.1, UD.4: one change. `command` is built from what the Mac last answered (`now`) when its turn comes and answers
   * the same after it; the save status follows it (a failed one can be retried); its inverse (`undo`) goes on the undo
   * stack, or the stack is cleared for a change that cannot be undone (`undo: null`, UD.5).
   */
  const perform = <T,>(label: string, now: () => T | null, showNext: (next: T) => void,
    command: (now: T) => { undo: (() => Promise<void>) | null; answer: Promise<T> } | null, then?: (next: T, before: T) => void) => {
    const asked = scope.current;
    const attempt = () => inTurn(async () => {
      // UD.1: a change whose turn comes after the page left its item type or set is not made, and not followed by the
      // save status (neither "Saved" nor "Not saved").
      if (asked !== scope.current) return NOT_MADE;
      const before = now();
      const step = before ? command(before) : null;
      if (!before || !step) return undefined;
      const next = await step.answer.catch(fail);
      showNext(next);
      if (asked !== scope.current) return undefined;
      const inverse = step.undo;
      if (inverse) undo.push({ label, undo: () => inTurn(() => inverse().catch(fail)) });
      else undo.clear();
      then?.(next, before);
      return undefined;
    });
    save.track(attempt(), attempt);
  };
  /** A change of the Original: one guide command, its inverse from `guideUndo.ts`. */
  const run = (label: string, command: (now: DimensionGuide) => { change: GuideChange | 'clear'; answer: Promise<DimensionGuide> } | null, then?: (next: DimensionGuide, before: DimensionGuide) => void) =>
    perform(label, () => latest.current, show, now => {
      const step = command(now);
      return step && { answer: step.answer, undo: step.change === 'clear' ? null : inverseOf(step.change, now, undoPage) };
    }, then);
  /** A change of the open set: one of the set's commands (GS.3), its inverse from `guideUndo.ts`. */
  const runSet = (label: string, command: (now: GuideSetView) => { change: GuideSetChange | 'clear'; answer: Promise<GuideSetView> } | null, then?: (next: GuideSetView, before: GuideSetView) => void) =>
    perform(label, () => latestSet.current, showSet, now => {
      const step = command(now);
      return step && { answer: step.answer, undo: step.change === 'clear' ? null : inverseOfSet(step.change, now, undoSetPage) };
    }, then);

  const selectNew = (next: DimensionGuide, before: DimensionGuide) => {
    const added = next.dimensions.find(dimension => !before.dimensions.some(other => other.id === dimension.id));
    if (added) setSelectedId(added.id);
  };
  const add = (key: string) => {
    if (setId === null) run('Add a measurement', now => ({ change: { kind: 'dimension_added', key }, answer: dimensionGuideDimensionAdd(now.item_type, key) }), selectNew);
    else runSet('Add a measurement to the set', now => ({ change: { kind: 'set_dimension_added', key }, answer: dimensionGuideSetDimensionAdd(now.set_id, key) }),
      (next, before) => selectNew(next.guide, before.guide));
  };
  const update = (id: number, patch: Partial<Pick<GuideDimension, 'label' | 'hint' | 'required'>>) => run('Change a measurement', now => {
    const current = now.dimensions.find(dimension => dimension.id === id);
    if (!current) return null;
    const { label, hint, required } = { ...current, ...patch };
    return { change: { kind: 'dimension_update', key: current.attribute_key }, answer: dimensionGuideDimensionUpdate(id, label, hint, required) };
  });
  const changeField = (id: number, key: string) => {
    if (setId === null) run('Change a field', now => {
      const current = now.dimensions.find(dimension => dimension.id === id);
      if (!current || current.attribute_key === key) return null;
      return { change: { kind: 'dimension_field', from: current.attribute_key, to: key }, answer: dimensionGuideDimensionField(id, key) };
    });
    else runSet('Change a field', now => {
      const current = now.guide.dimensions.find(dimension => dimension.id === id);
      if (!current || current.attribute_key === key) return null;
      return { change: { kind: 'set_dimension_field', from: current.attribute_key, to: key }, answer: dimensionGuideSetDimensionField(now.set_id, id, key) };
    });
  };
  /**
   * MT2 (MC-MT9): a list measurement's count field, saved at once like the page's other changes (the header's status);
   * its undo puts the count field back as it was, in the Original or in the open set.
   */
  const countField = (id: number, key: string | null) => {
    if (setId === null) perform('Change a count field', () => latest.current, show, now => {
      const before = now.dimensions.find(dimension => dimension.id === id);
      if (!before || (before.count_key ?? null) === key) return null;
      const was = before.count_key ?? null;
      return { answer: dimensionGuideCountFieldSet(id, key), undo: () => dimensionGuideCountFieldSet(id, was).then(show) };
    });
    else perform('Change a count field', () => latestSet.current, showSet, now => {
      const before = now.guide.dimensions.find(dimension => dimension.id === id);
      if (!before || (before.count_key ?? null) === key) return null;
      const was = before.count_key ?? null;
      const set = now.set_id;
      return { answer: dimensionGuideSetCountFieldSet(set, id, key), undo: () => dimensionGuideSetCountFieldSet(set, id, was).then(showSet) };
    });
  };
  const markOf = (view: GuideSetView | null, id: number) => view?.marks.find(mark => mark.entity === 'dimension' && mark.id === id)?.mark ?? null;
  /**
   * GS.3: a measurement leaves the set, without a question. An Original one is left out (undo restores it); one the
   * set added is deleted by the Mac, so its undo adds it again, and when lines of the set draw it they go with it and
   * the stack is cleared (UD.5: nothing here can bring them back).
   */
  const leaveOut = (dimension: GuideDimension) => runSet('Leave a measurement out of the set', now => {
    if (!now.guide.dimensions.some(other => other.id === dimension.id)) return null;
    const key = dimension.attribute_key;
    const change: GuideSetChange | 'clear' = markOf(now, dimension.id) !== 'added' ? { kind: 'set_left_out', key }
      : drawnIn(now.guide, dimension.id) ? 'clear' : { kind: 'set_own_removed', key };
    return { change, answer: dimensionGuideSetLeaveOut(now.set_id, 'dimension', dimension.id) };
  }, () => setSelectedId(current => (current === dimension.id ? null : current)));
  const restore = (dimension: GuideDimension) => runSet('Restore a measurement', now => {
    if (!now.left_out.dimensions.some(other => other.id === dimension.id)) return null;
    return { change: { kind: 'set_restored', key: dimension.attribute_key }, answer: dimensionGuideSetRestore(now.set_id, 'dimension', dimension.id) };
  });
  const shownDimensions = (() => {
    const dimensions = shown?.dimensions ?? [];
    if (inSet || !askedOrder || askedOrder.length !== dimensions.length) return dimensions;
    const ordered = askedOrder.map(id => dimensions.find(dimension => dimension.id === id));
    return ordered.every(dimension => dimension !== undefined) ? ordered : dimensions;
  })();
  const move = (index: number, delta: -1 | 1) => {
    const ids = shownDimensions.map(dimension => dimension.id);
    const [id] = ids.splice(index, 1);
    ids.splice(index + delta, 0, id);
    setAskedOrder(ids);
    run('Change the order', now => ({ change: { kind: 'dimensions_order' }, answer: dimensionGuideDimensionsReorder(now.item_type, ids) }));
  };
  const remove = (dimension: GuideDimension, confirmed: boolean) => run('Remove a measurement', now => {
    if (!now.dimensions.some(other => other.id === dimension.id)) return null;
    return { change: confirmed ? 'clear' : { kind: 'dimension_removed', key: dimension.attribute_key }, answer: dimensionGuideDimensionRemove(dimension.id) };
  }, () => setSelectedId(current => (current === dimension.id ? null : current)));
  /** VA-D6: a measurement that views draw is removed only after the owner saw which views lose its lines. */
  const askRemove = (dimension: GuideDimension) => {
    freshRead(reads.dimensionUsage(dimension.id)).then(views => {
      if (views.length === 0) remove(dimension, false);
      else setRemoving({ dimension, views });
    }, cause => setError(message(cause)));
  };

  const readError = guideRead.error ?? fieldsRead.error ?? (inSet ? setRead.error : null);
  const selected = shown?.dimensions.find(dimension => dimension.id === selectedId) ?? null;
  const offered = fields.filter(field => !shown?.dimensions.some(dimension => dimension.attribute_key === field.key));
  const rows: ItemRow[] = shownDimensions.map((dimension, index, all) => ({
    id: String(dimension.id),
    title: dimensionName(dimension, fields),
    sub: fieldLine(dimension, fields),
    // GS.3: the measuring order is the Original's; a set shows its marks instead (GS.9).
    ...(inSet ? { mark: MARK_WORDS[markOf(setView, dimension.id) ?? ''] }
      : { order: { up: index === 0 ? null : () => move(index, -1), down: index === all.length - 1 ? null : () => move(index, 1) } }),
  }));
  const leftOut: ItemRow[] = (setView?.left_out.dimensions ?? []).map(dimension => ({
    id: `${GHOST}${dimension.id}`,
    title: dimensionName(dimension, fields),
    sub: fieldLine(dimension, fields),
    mark: MARK_WORDS.left_out,
    ghost: true,
    action: { label: 'Restore', onClick: () => restore(dimension) },
  }));

  return <div className="sk-page">
    <PageHeader title="Measurements">
      {sets.length > 0 && <>
        <QuietSelect aria-label="Set" value={setId === null ? '' : String(setId)}
          options={[{ value: '', label: 'Original' }, ...sets.map(rule => ({ value: String(rule.id), label: rule.display_name }))]}
          onChange={value => onSet?.(value === '' ? null : Number(value))} />
        <PageHeader.Divider />
      </>}
      <UndoButton stack={undo} />
      <SaveStatus save={save} />
    </PageHeader>
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">What {itemType} are measured for, in measuring order.</p>
      {(error ?? readError) && <p role="alert" className="sk-page-alert">{error ?? message(readError)}</p>}
      {shown && <ItemList title="Measurements" count={shown.dimensions.length} rows={[...rows, ...leftOut]} selected={selectedId === null ? null : String(selectedId)}
        onSelect={id => { if (!id.startsWith(GHOST)) setSelectedId(Number(id)); }}
        add={<Menu trigger="+ Add from the shop" items={offered.map(field => ({ id: field.key, label: field.label }))} onSelect={add}
          caption={offered.length > 0 ? undefined : fields.length > 0 ? 'All shop fields are added.' : 'No shop fields yet: set up Shopify first.'} />} />}
      {shown && selected && <MeasurementForm key={selected.id} dimension={selected} guide={shown} fields={fields}
        inSet={inSet} own={markOf(setView, selected.id) === 'added'} counts={counts} countChanged={markOf(setView, selected.id) === 'changed'}
        onUpdate={patch => { if (!inSet) update(selected.id, patch); }} onField={key => changeField(selected.id, key)} onCountField={key => countField(selected.id, key)}
        onRemove={() => (inSet ? leaveOut(selected) : askRemove(selected))} />}
    </div></div>
    <Dialog open={removing !== null} onOpenChange={open => { if (!open) setRemoving(null); }}
      title={`Remove ${removing ? dimensionName(removing.dimension, fields) : ''}?`}
      footer={<>
        <QuietButton onClick={() => setRemoving(null)}>Cancel</QuietButton>
        <DangerTextButton onClick={() => { const target = removing; setRemoving(null); if (target) remove(target.dimension, true); }}>Remove</DangerTextButton>
      </>}>
      <p>Its lines on {removing?.views.join(', ')} go too.</p>
    </Dialog>
  </div>;
}
