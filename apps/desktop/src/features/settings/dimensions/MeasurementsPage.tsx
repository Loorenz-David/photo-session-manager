import { useEffect, useId, useMemo, useState } from 'react';
import { Input } from '@/components/ui/input';
import {
  DangerTextButton, FieldSelect, FormGrid, ItemList, Menu, PageHeader, QuietButton, SaveStatus, Switch, UndoButton, useSaveStatus,
  useUndoStack, type ItemRow,
} from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { dimensionGuideDimensionAdd, type DimensionField, type DimensionGuide } from '@/services/dimensionGuide';
import { dimensionName, fieldChoices, type GuideDimension } from '../DimensionsSection';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** 08D §19: what kind of shop field a measurement shows, in the list's words. */
const KIND_WORDS: Record<string, string> = { dimension: 'Dimension', decimal: 'Decimal', decimal_list: 'List of decimals' };

/** A row's second line: the shop field and its kind, or that the shop no longer has the field. */
function fieldLine(dimension: GuideDimension, fields: readonly DimensionField[]): string {
  if (dimension.field_missing) return 'This field is not in the shop';
  const field = fields.find(candidate => candidate.key === dimension.attribute_key);
  if (!field) return dimension.attribute_key;
  return `${field.label} · ${KIND_WORDS[field.core_type] ?? field.core_type}`;
}

/** The selected measurement's details (VA-D6): Name, Field, Hint, Required, then Remove. No Save button (VA-D3). */
function MeasurementForm({ dimension, guide, fields }: { dimension: GuideDimension; guide: DimensionGuide; fields: readonly DimensionField[] }) {
  const base = useId();
  const field = fields.find(candidate => candidate.key === dimension.attribute_key);
  const [name, setName] = useState(dimension.label ?? '');
  const [hint, setHint] = useState(dimension.hint ?? '');
  return <section className="sk-page-form" aria-label={dimensionName(dimension, fields)}>
    <FormGrid rows={[
      { label: 'Name', id: `${base}-name`, control: <Input id={`${base}-name`} value={name} placeholder={field?.label ?? dimension.attribute_key} maxLength={60} onChange={event => setName(event.target.value)} /> },
      { label: 'Field', id: `${base}-field`, control: <FieldSelect id={`${base}-field`} value={dimension.attribute_key} options={fieldChoices(dimension, guide.dimensions, fields)} onChange={() => undefined} /> },
      { label: 'Hint', id: `${base}-hint`, control: <Input id={`${base}-hint`} value={hint} placeholder="How to measure it" maxLength={120} onChange={event => setHint(event.target.value)} /> },
      { label: 'Required', id: `${base}-required`, control: <Switch id={`${base}-required`} checked={dimension.required} onChange={() => undefined} /> },
    ]} />
    <DangerTextButton>Remove measurement</DangerTextButton>
  </section>;
}

/**
 * Settings → Dimensions → Measurements (book 08E VA-D6; master_plan_settings.md §4.2): what an item type is measured
 * for, in measuring order, on the Settings kit: the list, "+ Add from the shop" (the shop's eligible fields not yet in
 * the guide), and the selected measurement's details under it. Always saved (VA-D3): no Save button; the header shows
 * the save status and undo. Without an item type (no type has a shooting template) it says to make one first.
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
  useEffect(() => { setSelectedId(null); setError(null); }, [itemType]);

  if (!typed) return <div className="sk-page">
    <PageHeader title="Measurements" />
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">Make a shooting template first.</p>
      <div><QuietButton onClick={onOpenTemplates}>Shooting templates</QuietButton></div>
    </div></div>
  </div>;

  const readError = guideRead.error ?? fieldsRead.error;
  const selected = guide?.dimensions.find(dimension => dimension.id === selectedId) ?? null;
  const offered = fields.filter(field => !guide?.dimensions.some(dimension => dimension.attribute_key === field.key));

  const add = (key: string) => {
    if (!guide) return;
    const before = new Set(guide.dimensions.map(dimension => dimension.id));
    const command = () => dimensionGuideDimensionAdd(guide.item_type, key).then(next => {
      // QC7: the answered guide is the kept one (the drawer's count follows it).
      writeAnswer(qk.dimensionGuide(next.item_type), next);
      setError(null);
      const added = next.dimensions.find(dimension => !before.has(dimension.id));
      if (added) setSelectedId(added.id);
      return next;
    }, cause => { setError(message(cause)); throw cause; });
    save.track(command(), command);
  };

  const rows: ItemRow[] = (guide?.dimensions ?? []).map((dimension, index, all) => ({
    id: String(dimension.id),
    title: dimensionName(dimension, fields),
    sub: fieldLine(dimension, fields),
    order: { up: index === 0 ? null : () => undefined, down: index === all.length - 1 ? null : () => undefined },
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
      {guide && selected && <MeasurementForm key={selected.id} dimension={selected} guide={guide} fields={fields} />}
    </div></div>
  </div>;
}
