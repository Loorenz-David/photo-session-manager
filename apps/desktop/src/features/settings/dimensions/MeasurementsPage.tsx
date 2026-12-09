import { useCallback, useEffect, useId, useMemo, useRef, useState } from 'react';
import { Input } from '@/components/ui/input';
import {
  DangerTextButton, Dialog, FieldSelect, FormGrid, ItemList, Menu, PageHeader, QuietButton, SaveStatus, Switch, UndoButton, useSaveStatus,
  useUndoStack, type ItemRow,
} from '@/components/settings-kit';
import { freshRead, qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionsReorder, type DimensionField, type DimensionGuide,
} from '@/services/dimensionGuide';
import { dimensionName, fieldChoices, type GuideDimension } from '../DimensionsSection';
import { inverseOf, type GuideChange, type UndoPage } from './guideUndo';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** UD.6: a text field saves this long after the last keystroke. */
const TEXT_PAUSE_MS = 600;

/** 08D §19: what kind of shop field a measurement shows, in the list's words. */
const KIND_WORDS: Record<string, string> = { dimension: 'Dimension', decimal: 'Decimal', decimal_list: 'List of decimals' };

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
function TextField({ id, value, shown, placeholder, maxLength, onSave }: {
  id: string;
  /** The saved text. */
  value: string | null;
  /** Changes with each answered guide. */
  shown: unknown;
  placeholder: string;
  maxLength: number;
  onSave: (next: string | null) => void;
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
  return <Input ref={input} id={id} value={draft} placeholder={placeholder} maxLength={maxLength}
    onChange={event => {
      const text = event.target.value;
      setDraft(text);
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => commit(text), TEXT_PAUSE_MS);
    }}
    onKeyDown={event => { if (event.key === 'Enter') commit(draft); }}
    onBlur={() => commit(draft)} />;
}

/** The selected measurement's details (VA-D6): Name, Field, Hint, Required, then Remove. No Save button (VA-D3). */
function MeasurementForm({ dimension, guide, fields, onUpdate, onField, onRemove }: {
  dimension: GuideDimension;
  guide: DimensionGuide;
  fields: readonly DimensionField[];
  onUpdate: (patch: Partial<Pick<GuideDimension, 'label' | 'hint' | 'required'>>) => void;
  onField: (key: string) => void;
  onRemove: () => void;
}) {
  const base = useId();
  const field = fields.find(candidate => candidate.key === dimension.attribute_key);
  return <section className="sk-page-form" aria-label={dimensionName(dimension, fields)}>
    <FormGrid rows={[
      { label: 'Name', id: `${base}-name`, control: <TextField id={`${base}-name`} value={dimension.label} shown={guide} placeholder={field?.label ?? dimension.attribute_key} maxLength={60}
        onSave={label => onUpdate({ label })} /> },
      { label: 'Field', id: `${base}-field`, control: <FieldSelect id={`${base}-field`} value={dimension.attribute_key} options={fieldChoices(dimension, guide.dimensions, fields)}
        onChange={key => { if (key && key !== dimension.attribute_key) onField(key); }} /> },
      { label: 'Hint', id: `${base}-hint`, control: <TextField id={`${base}-hint`} value={dimension.hint} shown={guide} placeholder="How to measure it" maxLength={120}
        onSave={hint => onUpdate({ hint })} /> },
      { label: 'Required', id: `${base}-required`, control: <Switch id={`${base}-required`} checked={dimension.required} onChange={required => onUpdate({ required })} /> },
    ]} />
    <DangerTextButton onClick={onRemove}>Remove measurement</DangerTextButton>
  </section>;
}

/**
 * Settings → Dimensions → Measurements (book 08E VA-D6; master_plan_settings.md §4.2, §5 UD): what an item type is
 * measured for, in measuring order, on the Settings kit: the list, "+ Add from the shop" (the shop's eligible fields
 * not yet in the guide), and the selected measurement's details under it. Always saved (VA-D3, UD.1): every change is
 * one existing command followed by the header's save status; its inverse goes on the page's undo stack (UD.3–UD.4,
 * `guideUndo.ts`), which a removal confirmed in the dialog and another item type clear (UD.5). Without an item type
 * (no type has a shooting template) it says to make one first.
 */
export function MeasurementsPage({ itemType, setId: _setId, onOpenTemplates }: {
  /** The item type from the drawer's scope picker; empty when no type has a template. */
  itemType: string;
  /** The open set; `null` is the Original. */
  setId: number | null;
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
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  // ↑/↓: the order asked for shows at once and stays while its save is pending or failed (UD.1).
  const [askedOrder, setAskedOrder] = useState<number[] | null>(null);
  const [removing, setRemoving] = useState<{ dimension: GuideDimension; views: string[] } | null>(null);

  // The guide as the Mac last answered it: a change is built from it when its turn comes, so two quick changes never
  // send each other's old values (an update carries the label, the hint and required together).
  const latest = useRef<DimensionGuide | null>(guide);
  latest.current = guide;
  // The page's scope (UD.5): a change answered after another item type was chosen pushes nothing on the new stack.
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
  const { clear } = undo;
  useEffect(() => {
    scope.current += 1;
    clear();
    setSelectedId(null);
    setError(null);
    setAskedOrder(null);
    setRemoving(null);
  }, [itemType, clear]);

  if (!typed) return <div className="sk-page">
    <PageHeader title="Measurements" />
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">Make a shooting template first.</p>
      <div><QuietButton onClick={onOpenTemplates}>Shooting templates</QuietButton></div>
    </div></div>
  </div>;

  const fail = (cause: unknown): never => { setError(message(cause)); throw cause; };

  /**
   * UD.1, UD.4: one change. `command` is built from the guide as it is at its turn and answers the guide after it;
   * the save status follows it (a failed one can be retried); its inverse goes on the undo stack, or the stack is
   * cleared for a change that cannot be undone (UD.5).
   */
  const run = (label: string, command: (now: DimensionGuide) => { change: GuideChange | 'clear'; answer: Promise<DimensionGuide> } | null, then?: (next: DimensionGuide, before: DimensionGuide) => void) => {
    const asked = scope.current;
    const attempt = () => inTurn(async () => {
      const before = latest.current;
      const step = before && asked === scope.current ? command(before) : null;
      if (!before || !step) return;
      const next = await step.answer.catch(fail);
      show(next);
      if (asked !== scope.current) return;
      if (step.change === 'clear') undo.clear();
      else {
        const inverse = inverseOf(step.change, before, undoPage);
        undo.push({ label, undo: () => inTurn(() => inverse().catch(fail)) });
      }
      then?.(next, before);
    });
    save.track(attempt(), attempt);
  };

  const add = (key: string) => run('Add a measurement', now => ({ change: { kind: 'dimension_added', key }, answer: dimensionGuideDimensionAdd(now.item_type, key) }),
    (next, before) => {
      const added = next.dimensions.find(dimension => !before.dimensions.some(other => other.id === dimension.id));
      if (added) setSelectedId(added.id);
    });
  const update = (id: number, patch: Partial<Pick<GuideDimension, 'label' | 'hint' | 'required'>>) => run('Change a measurement', now => {
    const current = now.dimensions.find(dimension => dimension.id === id);
    if (!current) return null;
    const { label, hint, required } = { ...current, ...patch };
    return { change: { kind: 'dimension_update', key: current.attribute_key }, answer: dimensionGuideDimensionUpdate(id, label, hint, required) };
  });
  const changeField = (id: number, key: string) => run('Change a field', now => {
    const current = now.dimensions.find(dimension => dimension.id === id);
    if (!current || current.attribute_key === key) return null;
    return { change: { kind: 'dimension_field', from: current.attribute_key, to: key }, answer: dimensionGuideDimensionField(id, key) };
  });
  const shownDimensions = (() => {
    const dimensions = guide?.dimensions ?? [];
    if (!askedOrder || askedOrder.length !== dimensions.length) return dimensions;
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

  const readError = guideRead.error ?? fieldsRead.error;
  const selected = guide?.dimensions.find(dimension => dimension.id === selectedId) ?? null;
  const offered = fields.filter(field => !guide?.dimensions.some(dimension => dimension.attribute_key === field.key));
  const rows: ItemRow[] = shownDimensions.map((dimension, index, all) => ({
    id: String(dimension.id),
    title: dimensionName(dimension, fields),
    sub: fieldLine(dimension, fields),
    order: { up: index === 0 ? null : () => move(index, -1), down: index === all.length - 1 ? null : () => move(index, 1) },
  }));

  return <div className="sk-page">
    <PageHeader title="Measurements">
      <UndoButton stack={undo} />
      <SaveStatus save={save} />
    </PageHeader>
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">What {itemType} are measured for, in measuring order.</p>
      {(error ?? readError) && <p role="alert" className="sk-page-alert">{error ?? message(readError)}</p>}
      {guide && <ItemList title="Measurements" count={guide.dimensions.length} rows={rows} selected={selectedId === null ? null : String(selectedId)}
        onSelect={id => setSelectedId(Number(id))}
        add={<Menu trigger="+ Add from the shop" items={offered.map(field => ({ id: field.key, label: field.label }))} onSelect={add}
          caption={offered.length === 0 && fields.length > 0 ? 'All shop fields are added.' : undefined} />} />}
      {guide && selected && <MeasurementForm key={selected.id} dimension={selected} guide={guide} fields={fields}
        onUpdate={patch => update(selected.id, patch)} onField={key => changeField(selected.id, key)} onRemove={() => askRemove(selected)} />}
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
