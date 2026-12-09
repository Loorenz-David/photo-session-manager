import { useEffect, useMemo, useRef, useState } from 'react';
import { GripVertical, Plus, X } from 'lucide-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ChoiceSelect } from '@/components/ui/select';
import { ItemTypePicker, useItemTypes } from '@/features/form/ItemTypePicker';
import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionsReorder, dimensionGuideReferenceRemove, dimensionGuideSetDimensionAdd, dimensionGuideSetDimensionField,
  dimensionGuideSetLeaveOut, dimensionGuideSetLineAdd, dimensionGuideSetLineSet, dimensionGuideSetLineSumAdd, dimensionGuideSetRestore,
  dimensionGuideSetViewAdd, dimensionGuideSetViewUpdate, dimensionGuideViewAdd, dimensionGuideViewRemove,
  dimensionGuideViewUpdate, dimensionGuideViewsReorder, type DimensionField, type DimensionGuide, type GuideEntity, type GuideMark,
  type GuideSetView, type ShotGroup,
} from '@/services/dimensionGuide';
import { illustrationReferenceRender, illustrationUrl } from '@/services/illustrations';
import type { Rule } from '@/services/templateRules';
import type { Template, TemplateSummary } from '@/services/templates';
import { freshRead, keptOrRead, qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { DimensionLineEditor, type LineOps } from './DimensionLineEditor';
import { GuideSetBar } from './GuideSetBar';
import { ShotPicker, shotLabel } from './ShotPicker';
import { moved } from './TemplatesSection';

export type GuideDimension = DimensionGuide['dimensions'][number];
export type GuideView = DimensionGuide['views'][number];

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** The name a dimension goes by: its own label, else its field's label, else the field key. */
export function dimensionName(dimension: GuideDimension, fields: readonly DimensionField[]): string {
  return dimension.label?.trim() || fields.find(field => field.key === dimension.attribute_key)?.label || dimension.attribute_key;
}

/**
 * LC8 (a) (CR34): the choices of a dimension's "Field" select: its current field and every eligible field no other
 * dimension of the guide shows, in the fields' order (a current field the shop no longer has is listed by its key).
 */
export function fieldChoices(dimension: GuideDimension, others: readonly GuideDimension[], fields: readonly DimensionField[]) {
  const taken = new Set(others.filter(d => d.id !== dimension.id).map(d => d.attribute_key));
  const choices = fields.filter(f => f.key === dimension.attribute_key || !taken.has(f.key)).map(f => ({ value: f.key, label: f.label }));
  return choices.some(c => c.value === dimension.attribute_key)
    ? choices
    : [{ value: dimension.attribute_key, label: dimension.attribute_key }, ...choices];
}

/** LC8 (a): the select that changes the field a dimension shows (its lines and everything else stay). */
function FieldSelect({ dimension, name, others, fields, onField }: {
  dimension: GuideDimension; name: string; others: readonly GuideDimension[]; fields: readonly DimensionField[]; onField: (key: string) => void;
}) {
  return <ChoiceSelect className="guide-row-field-select" aria-label={`Field of ${name}`} value={dimension.attribute_key}
    choices={fieldChoices(dimension, others, fields)}
    onValueChange={key => { if (key && key !== dimension.attribute_key) onField(key); }} />;
}

/** "Kept 4 Dec": the app's short date. */
export function keptOn(ms: number): string {
  return `Kept ${new Date(ms).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}`;
}

/** A view as the segment names it: "Front · shot 1" (design page §5). */
function viewLabel(view: GuideView, shotNo: (containerId: number | null) => number | undefined): string {
  const shot = shotNo(view.container_id);
  return shot === undefined ? `${view.name} · no shot` : `${view.name} · shot ${shot}`;
}

const MARK_WORDS: Partial<Record<GuideMark, string>> = { changed: 'Changed', added: 'Added', left_out: 'Left out' };

/** IC2 GS.9: a mark beside an entry of a set's guide (none for an entry the set keeps as the Original has it). */
function MarkBadge({ mark }: { mark: GuideMark | null }) {
  const word = mark ? MARK_WORDS[mark] : undefined;
  return word ? <span className="template-card-mark" data-mark={mark}>{word}</span> : null;
}

/**
 * IC2 GS.9: a dimension of a set's guide. Its label and hint are the Original's (edited in the Original); × leaves it
 * out of the set (no confirmation), a left-out one is faded with Bring back.
 */
function SetDimensionRow({ dimension, index, fields, mark, onLeaveOut, onBringBack, others = [], onField }: {
  dimension: GuideDimension; index: number | null; fields: readonly DimensionField[]; mark: GuideMark | null;
  onLeaveOut?: () => void; onBringBack?: () => void; others?: readonly GuideDimension[]; onField?: (key: string) => void;
}) {
  const name = dimensionName(dimension, fields);
  const field = fields.find(f => f.key === dimension.attribute_key);
  const leftOut = mark === 'left_out';
  return <li className={leftOut ? 'guide-row guide-faded' : 'guide-row'} data-testid={leftOut ? `guide-dimension-left-out-${dimension.id}` : `guide-dimension-${dimension.id}`}>
    <b className="guide-row-number" aria-hidden>{index === null ? '' : index + 1}</b>
    <span className="guide-row-main">
      <b>{name}</b>
      <span className="guide-row-field">· {field?.label ?? dimension.attribute_key}</span>
      {dimension.field_missing && <span className="guide-row-missing" role="note">This field is not in the shop</span>}
    </span>
    {onField && mark === 'added' && <FieldSelect dimension={dimension} name={name} others={others} fields={fields} onField={onField} />}
    <MarkBadge mark={mark} />
    {leftOut
      ? <Button type="button" variant="outline" size="sm" aria-label={`Bring back ${name}`} onClick={onBringBack}>Bring back</Button>
      : <button type="button" className="template-icon-button" aria-label={`Leave out dimension ${name}`} onClick={onLeaveOut}><X aria-hidden /></button>}
  </li>;
}

function DimensionRow({ dimension, index, fields, others, onUpdate, onField, onRemove }: {
  dimension: GuideDimension; index: number; fields: readonly DimensionField[]; others: readonly GuideDimension[];
  onUpdate: (label: string | null, hint: string | null, required: boolean) => void; onField: (key: string) => void; onRemove: () => void;
}) {
  const sortable = useSortable({ id: dimension.id });
  const name = dimensionName(dimension, fields);
  const field = fields.find(f => f.key === dimension.attribute_key);
  const text = (value: string) => (value.trim() === '' ? null : value.trim());
  return <li ref={sortable.setNodeRef} className="guide-row" data-testid={`guide-dimension-${dimension.id}`} data-dragging={sortable.isDragging || undefined}
    style={{ transform: CSS.Translate.toString(sortable.transform), transition: sortable.transition }}>
    <button type="button" className="template-drag-handle" aria-label={`Drag ${name}`} {...sortable.attributes} {...sortable.listeners}><GripVertical aria-hidden /></button>
    <b className="guide-row-number" aria-hidden>{index + 1}</b>
    <span className="guide-row-main">
      <Input key={`label-${dimension.id}-${dimension.label ?? ''}`} className="guide-row-label" aria-label={`Label of ${name}`} defaultValue={dimension.label ?? ''}
        placeholder={field?.label ?? dimension.attribute_key} maxLength={60}
        onBlur={event => { if (text(event.target.value) !== (dimension.label ?? null)) onUpdate(text(event.target.value), dimension.hint ?? null, dimension.required); }}
        onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
      <span className="guide-row-field">· {field?.label ?? dimension.attribute_key}</span>
      {dimension.field_missing && <span className="guide-row-missing" role="note">This field is not in the shop</span>}
    </span>
    <FieldSelect dimension={dimension} name={name} others={others} fields={fields} onField={onField} />
    <Input key={`hint-${dimension.id}-${dimension.hint ?? ''}`} className="guide-row-hint" aria-label={`Hint of ${name}`} defaultValue={dimension.hint ?? ''}
      placeholder="How to measure it" maxLength={120}
      onBlur={event => { if (text(event.target.value) !== (dimension.hint ?? null)) onUpdate(dimension.label ?? null, text(event.target.value), dimension.required); }}
      onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
    <button type="button" className="guide-pill" aria-pressed={dimension.required} title="Required or optional"
      onClick={() => onUpdate(dimension.label ?? null, dimension.hint ?? null, !dimension.required)}>{dimension.required ? 'Required' : 'Optional'}</button>
    <button type="button" className="template-icon-button" aria-label={`Remove dimension ${name}`} onClick={onRemove}><X aria-hidden /></button>
  </li>;
}

/** The kept drawing of a view (KG.1), or that none is kept yet. */
function ReferenceDrawing({ view, keptAt, version, onRemove }: { view: GuideView; keptAt: number | null; version: string | null; onRemove: () => void }) {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    setUrl(null);
    if (version === null) return;
    illustrationReferenceRender(view.id, null).then(path => { if (live) setUrl(illustrationUrl(path)); }).catch(() => undefined);
    return () => { live = false; };
  }, [view.id, version]);
  return <section className="guide-reference" aria-label="Reference drawing">
    <h4 className="section-caps">Reference drawing</h4>
    {keptAt === null ? <p className="health-detail">None kept yet. Use Keep as guide on a drawing in a session.</p> : (
      <div className="guide-reference-card">
        <div className="guide-reference-art checker">{url && <img src={url} alt={`${view.name} reference drawing`} />}</div>
        <div className="guide-reference-meta">
          <span>{keptOn(keptAt)}</span>
          <button type="button" className="template-icon-button" aria-label="Remove reference drawing" onClick={onRemove}><X aria-hidden /></button>
        </div>
      </div>
    )}
  </section>;
}

/**
 * Settings → Dimensions (08D §5.1, design page §5): the Dimension guide of one item type. The dimensions in measuring
 * order, the views with their source shot, each view's lines and its reference drawing. Every change is one command
 * and saves at once ("Saved").
 */
export function DimensionsSection({ active = true, onOpenTemplates, itemType: shellType, viewId: askedView = null, newView: newViewAsked = 0, onView }: {
  active?: boolean;
  onOpenTemplates?: () => void;
  /** VA2: the item type from the Settings drawer's scope picker (no picker here then). */
  itemType?: string;
  /** VA2: the view the drawer's row asked for. */
  viewId?: number | null;
  /** VA2: counts the drawer's "+ New view" clicks; each one opens the New view form. */
  newView?: number;
  /** VA2: the view shown here changed (the drawer marks its row). */
  onView?: (viewId: number) => void;
}) {
  const [typedType, setItemType] = useState('');
  const itemType = shellType ?? typedType;
  // CR30 (QC2): the window's kept template list (shared with Templates and the Compare picker).
  const listRead = useWindowQuery({ ...reads.templates(), enabled: active });
  const summaries: TemplateSummary[] = useMemo(() => listRead.data ?? [], [listRead.data]);
  const [template, setTemplate] = useState<Template | null | undefined>(undefined);
  const [guide, setGuide] = useState<DimensionGuide | null>(null);
  const [fields, setFields] = useState<DimensionField[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [viewId, setViewId] = useState<number | null>(null);
  const [removing, setRemoving] = useState<{ dimension: GuideDimension; views: string[] } | null>(null);
  const [removingView, setRemovingView] = useState<GuideView | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [newView, setNewView] = useState<{ name: string; container: string } | null>(null);
  // IC2 GS.9: the template's sets (priority order), the open one (`null` = the Original), its guide and the shots.
  const [sets, setSets] = useState<Rule[]>([]);
  const [setId, setSetId] = useState<number | null>(null);
  const [setView, setSetView] = useState<GuideSetView | null>(null);
  const [groups, setGroups] = useState<ShotGroup[]>([]);
  const shopTypes = useItemTypes(active);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  useEffect(() => { if (listRead.error) setError(message(listRead.error)); }, [listRead.error]);
  useEffect(() => {
    let live = true;
    setTemplate(undefined);
    setGuide(null);
    setSaved(false);
    setViewId(null);
    setNewView(null);
    setSets([]);
    setSetId(null);
    setSetView(null);
    setGroups([]);
    if (!active || itemType.trim() === '') return;
    setError(null);
    void (async () => {
      try {
        // CR30: the type's template and sets are kept (the template editor's writes keep them current); the guide, its
        // fields and the shots are read fresh at each choice of a type (they follow the template).
        const found = await keptOrRead(reads.template(itemType));
        if (!live) return;
        setTemplate(found);
        if (!found) return;
        const [loaded, eligible] = await Promise.all([freshRead(reads.dimensionGuide(itemType)), freshRead(reads.dimensionFields())]);
        if (!live) return;
        setGuide(loaded);
        setFields(eligible);
        // GS.9: the set bar and the shot picker only when the template has sets (an item type without sets is as before).
        const foundSets = await keptOrRead(reads.rules(found.id)).catch(() => [] as Rule[]);
        if (!live || foundSets.length === 0) return;
        const shots = await freshRead(reads.dimensionShots(itemType)).catch(() => [] as ShotGroup[]);
        if (!live) return;
        setSets(foundSets);
        setGroups(shots);
      } catch (cause) {
        if (live) setError(message(cause));
      }
    })();
    return () => { live = false; };
  }, [active, itemType]);
  useEffect(() => {
    let live = true;
    setSetView(null);
    setNewView(null);
    if (setId === null) return;
    freshRead(reads.dimensionSet(itemType, setId)).then(view => { if (live) setSetView(view); }).catch(cause => { if (live) setError(message(cause)); });
    return () => { live = false; };
    // The item type's own effect resets the set; a set is read again when another one is opened.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [setId]);
  // VA2: the drawer's Views rows and "+ New view" (after the item type's reset above).
  useEffect(() => { if (askedView !== null) { setViewId(askedView); setNewView(null); } }, [askedView, itemType]);
  const askedNewView = useRef(newViewAsked);
  const [newViewDue, setNewViewDue] = useState(false);
  useEffect(() => {
    if (newViewAsked === askedNewView.current) return;
    askedNewView.current = newViewAsked;
    setNewViewDue(true);
  }, [newViewAsked]);

  const choices = useMemo(() => Array.from(new Set([...summaries.map(s => s.item_type), ...(shopTypes.types ?? [])])), [shopTypes.types, summaries]);
  const hints = useMemo(() => Object.fromEntries(summaries.map(s => [s.item_type, 'has a template'])), [summaries]);
  const containers = useMemo(() => (template?.containers ?? []).slice().sort((a, b) => a.shoot_no - b.shoot_no), [template]);
  const shots = useMemo(() => [...containers.map(c => ({ value: String(c.id), label: `Shot ${c.shoot_no}${c.name ? ` · ${c.name}` : ''}` })), { value: '', label: 'No shot' }], [containers]);
  const inSet = setId !== null;
  const hasSets = sets.length > 0;
  // What the screen shows: the Original, or the open set's effective guide.
  const shown: DimensionGuide | null = inSet ? setView?.guide ?? null : guide;
  const markOf = (entity: GuideEntity, id: number): GuideMark | null =>
    (setView?.marks.find(m => m.entity === entity && m.id === id)?.mark as GuideMark | undefined) ?? null;
  // A shot's number: the open set's group first (its numbers), then the Original's, then the template's containers.
  const shotOf = (containerId: number | null) => {
    if (containerId === null) return undefined;
    const ordered = [...groups.filter(g => g.set_id === setId), ...groups.filter(g => g.set_id !== setId)];
    return ordered.flatMap(g => g.shots).find(s => s.container_id === containerId)
      ?? containers.find(c => c.id === containerId);
  };
  const shotNo = (containerId: number | null) => shotOf(containerId)?.shoot_no;
  const setShots = useMemo(() => {
    const group = groups.find(g => g.set_id === setId);
    return [...(group?.shots ?? []).map(s => ({ value: String(s.container_id), label: shotLabel(s) }))];
  }, [groups, setId]);
  const newViewShots = inSet ? [...setShots, { value: '', label: 'No shot' }] : shots;
  // The drawer's "+ New view": the form opens once the guide is shown.
  useEffect(() => {
    if (!newViewDue || !shown) return;
    setNewViewDue(false);
    setNewView({ name: '', container: newViewShots[0]?.value ?? '' });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [newViewDue, shown]);
  const selected = shown?.views.find(view => view.id === viewId) ?? shown?.views[0] ?? null;

  /** One command; the guide it answers is what is shown, with "Saved". */
  const change = async (op: () => Promise<DimensionGuide>): Promise<DimensionGuide | null> => {
    try {
      const next = await op();
      // QC7: the answered guide is the kept one.
      writeAnswer(qk.dimensionGuide(next.item_type), next);
      setGuide(next);
      setSaved(true);
      setError(null);
      return next;
    } catch (cause) {
      setSaved(false);
      setError(message(cause));
      return null;
    }
  };

  /** IC2: one set command; the set's guide it answers is what is shown, with "Saved". */
  const setChange = async (op: () => Promise<GuideSetView>): Promise<GuideSetView | null> => {
    try {
      const next = await op();
      setSetView(next);
      setSaved(true);
      setError(null);
      return next;
    } catch (cause) {
      setSaved(false);
      setError(message(cause));
      return null;
    }
  };
  const applySet = (next: GuideSetView) => { setSetView(next); setSaved(true); setError(null); return next.guide; };
  const lineOps: LineOps | undefined = setId === null ? undefined : {
    set: async (view, dimension, spec) => applySet(await dimensionGuideSetLineSet(setId, view, dimension, spec)),
    add: async (view, dimension) => applySet(await dimensionGuideSetLineAdd(setId, view, dimension)),
    sumAdd: async (view, dimensions) => applySet(await dimensionGuideSetLineSumAdd(setId, view, dimensions)),
    remove: async line => applySet(await dimensionGuideSetLeaveOut(setId, 'line', line.id)),
    restore: async line => applySet(await dimensionGuideSetRestore(setId, 'line', line.id)),
    markOf: id => markOf('line', id),
    leftOut: setView?.left_out.lines ?? [],
  };

  const askRemove = async (dimension: GuideDimension) => {
    try {
      const views = await freshRead(reads.dimensionUsage(dimension.id));
      if (views.length === 0) await change(() => dimensionGuideDimensionRemove(dimension.id));
      else setRemoving({ dimension, views });
    } catch (cause) {
      setError(message(cause));
    }
  };
  const dragEnd = (event: DragEndEvent) => {
    if (!guide || !event.over) return;
    const ids = moved(guide.dimensions.map(d => d.id), Number(event.active.id), Number(event.over.id));
    if (!ids) return;
    // The new order shows at once; the stored guide replaces it when the write answers.
    setGuide({ ...guide, dimensions: ids.map(id => guide.dimensions.find(d => d.id === id)!) });
    void change(() => dimensionGuideDimensionsReorder(guide.item_type, ids));
  };
  const addView = async (name: string, containerId: number | null, detailOf: number | null) => {
    if (!shown) return;
    const before = new Set(shown.views.map(view => view.id));
    const next = setId === null
      ? await change(() => dimensionGuideViewAdd(shown.item_type, name, containerId, detailOf))
      : (await setChange(() => dimensionGuideSetViewAdd(setId, name, containerId, detailOf)))?.guide ?? null;
    const added = next?.views.find(view => !before.has(view.id));
    if (added) setViewId(added.id);
  };
  const setViewShot = (view: GuideView, container: number | null) => {
    if (container === view.container_id) return;
    if (setId === null) void change(() => dimensionGuideViewUpdate(view.id, view.name, container));
    else void setChange(() => dimensionGuideSetViewUpdate(setId, view.id, view.name, container));
  };
  const moveView = (view: GuideView, delta: number) => {
    if (!guide) return;
    const ids = guide.views.map(v => v.id);
    const from = ids.indexOf(view.id);
    const to = from + delta;
    if (to < 0 || to >= ids.length) return;
    ids.splice(to, 0, ids.splice(from, 1)[0]);
    void change(() => dimensionGuideViewsReorder(guide.item_type, ids));
  };

  const offered = fields.filter(field => !shown?.dimensions.some(d => d.attribute_key === field.key));
  const root = selected ? shown?.views.find(view => view.id === (selected.detail_of ?? selected.id)) ?? selected : null;
  const reference = selected ? shown?.references.find(r => r.view_id === selected.id) ?? null : null;
  const viewMark = selected ? markOf('view', selected.id) : null;

  return <div className="guide-editor">
    <div className="guide-head">
      <h2>Dimensions</h2>
      <span className="guide-saved" role="status">{saved ? 'Saved' : ''}</span>
    </div>
    <p className="health-detail">Which dimensions a kind of piece has, and where each line goes on its drawing. The list order is the measuring order.</p>
    {shellType === undefined && <ItemTypePicker id="guide-item-type" value={itemType} onChange={setItemType} types={choices} failed={shopTypes.failed} hints={hints} />}
    {error && <p role="alert">{error}</p>}
    {itemType.trim() !== '' && template === null && (
      <p className="guide-no-template">Make a shooting template first.{' '}
        <button type="button" className="guide-link" onClick={onOpenTemplates}>Shooting templates</button>
      </p>
    )}
    {guide && template && hasSets && <GuideSetBar sets={sets} open={setId} onOpen={id => { setSetId(id); setViewId(null); setSaved(false); }} onOpenTemplates={onOpenTemplates} />}
    {shown && template && <>
      <section aria-label="Dimensions list" className="guide-block">
        <h3 className="section-caps">Dimensions <small>· measuring order</small></h3>
        {setId !== null ? <ol className="guide-rows">
          {shown.dimensions.map((dimension, index) => <SetDimensionRow key={dimension.id} dimension={dimension} index={index} fields={fields}
            mark={markOf('dimension', dimension.id)} onLeaveOut={() => void setChange(() => dimensionGuideSetLeaveOut(setId, 'dimension', dimension.id))}
            others={shown.dimensions} onField={key => void setChange(() => dimensionGuideSetDimensionField(setId, dimension.id, key))} />)}
          {(setView?.left_out.dimensions ?? []).map(dimension => <SetDimensionRow key={`left-out-${dimension.id}`} dimension={dimension} index={null} fields={fields}
            mark="left_out" onBringBack={() => void setChange(() => dimensionGuideSetRestore(setId, 'dimension', dimension.id))} />)}
        </ol> : <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={dragEnd}>
          <SortableContext items={shown.dimensions.map(d => d.id)} strategy={verticalListSortingStrategy}>
            <ol className="guide-rows">
              {shown.dimensions.map((dimension, index) => <DimensionRow key={dimension.id} dimension={dimension} index={index} fields={fields}
                others={shown.dimensions}
                onUpdate={(label, hint, required) => void change(() => dimensionGuideDimensionUpdate(dimension.id, label, hint, required))}
                onField={key => void change(() => dimensionGuideDimensionField(dimension.id, key))}
                onRemove={() => void askRemove(dimension)} />)}
            </ol>
          </SortableContext>
        </DndContext>}
        {/* No value of its own: choosing a field adds it, and the list offers the next ones. */}
        <ChoiceSelect className="guide-add" aria-label="Add dimension" value="" disabled={offered.length === 0}
          placeholder={offered.length === 0 && fields.length > 0 ? 'Every dimension field is added' : '＋ Add dimension'}
          choices={offered.map(field => ({ value: field.key, label: field.label }))}
          onValueChange={key => {
            if (!key) return;
            if (setId === null) void change(() => dimensionGuideDimensionAdd(shown.item_type, key));
            else void setChange(() => dimensionGuideSetDimensionAdd(setId, key));
          }} />
      </section>

      <section aria-label="Views" className="guide-block">
        <div className="guide-views-head">
          <h3 className="section-caps">Views</h3>
          <div className="guide-segment" role="group" aria-label="Views">
            {shown.views.map(view => {
              const mark = markOf('view', view.id);
              return <button key={view.id} type="button" aria-pressed={selected?.id === view.id} data-mark={mark ?? undefined} onClick={() => { setViewId(view.id); setNewView(null); onView?.(view.id); }}>
                {viewLabel(view, shotNo)}{mark && MARK_WORDS[mark] ? ` · ${MARK_WORDS[mark]}` : ''}
              </button>;
            })}
            <Popover open={menuOpen} onOpenChange={setMenuOpen}>
              <PopoverTrigger asChild><button type="button" aria-label="Add view"><Plus aria-hidden />＋</button></PopoverTrigger>
              <PopoverContent align="end" className="w-56">
                <div className="guide-menu">
                  <button type="button" onClick={() => { setMenuOpen(false); setNewView({ name: '', container: newViewShots[0]?.value ?? '' }); }}>New view</button>
                  {root && <button type="button" onClick={() => { setMenuOpen(false); void addView(`${root.name} · details`, root.container_id, root.id); }}>Detail view of {root.name}</button>}
                </div>
              </PopoverContent>
            </Popover>
          </div>
        </div>
        {newView && (
          <form className="guide-new-view" aria-label="New view" onSubmit={event => {
            event.preventDefault();
            if (newView.name.trim() === '') return;
            const form = newView;
            setNewView(null);
            void addView(form.name.trim(), form.container === '' ? null : Number(form.container), null);
          }}>
            <label>Name<Input aria-label="New view name" value={newView.name} placeholder="Front, Side, Back…" onChange={event => setNewView({ ...newView, name: event.target.value })} /></label>
            <label>Shot<ChoiceSelect aria-label="New view shot" value={newView.container} choices={newViewShots} onValueChange={container => setNewView({ ...newView, container })} /></label>
            <Button type="submit" size="sm" disabled={newView.name.trim() === ''}>Add view</Button>
            <Button type="button" size="sm" variant="outline" onClick={() => setNewView(null)}>Cancel</Button>
          </form>
        )}
        {setId !== null && (setView?.left_out.views ?? []).length > 0 && <ul className="guide-rows" aria-label="Views left out">
          {(setView?.left_out.views ?? []).map(view => <li key={view.id} className="guide-row guide-faded" data-testid={`guide-view-left-out-${view.id}`}>
            <span className="guide-row-main"><b>{view.name}</b></span>
            <MarkBadge mark="left_out" />
            <Button type="button" variant="outline" size="sm" aria-label={`Bring back ${view.name}`}
              onClick={() => void setChange(() => dimensionGuideSetRestore(setId, 'view', view.id))}>Bring back</Button>
          </li>)}
        </ul>}
        {shown.views.length === 0 && !newView && <p className="health-detail">No view yet. A view is one drawing of the piece, made from one shot of the template.</p>}
        {selected && (
          <div className="guide-view" data-testid={`guide-view-${selected.id}`}>
            <div className="guide-view-settings" role="group" aria-label={`${selected.name} view`}>
              {/* GS.3: in a set an Original view's name is the Original's; a view the set added is named here. */}
              <label>Name<Input key={`view-name-${selected.id}-${selected.name}`} aria-label="View name" defaultValue={selected.name} maxLength={60}
                disabled={setId !== null && viewMark !== 'added'} title={setId !== null && viewMark !== 'added' ? "A view's name is changed in the Original" : undefined}
                onBlur={event => {
                  const name = event.target.value.trim();
                  if (name === '' || name === selected.name) return;
                  if (setId === null) void change(() => dimensionGuideViewUpdate(selected.id, name, selected.container_id));
                  else void setChange(() => dimensionGuideSetViewUpdate(setId, selected.id, name, selected.container_id));
                }}
                onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} /></label>
              {hasSets
                ? <label>Shot<ShotPicker groups={groups} setId={setId} value={selected.container_id} onPick={container => setViewShot(selected, container)} /></label>
                : <label>Shot<ChoiceSelect aria-label="View shot" value={selected.container_id === null ? '' : String(selected.container_id)} choices={shots}
                  onValueChange={value => setViewShot(selected, value === '' ? null : Number(value))} /></label>}
              {setId !== null && viewMark === 'changed' && <Button type="button" size="sm" variant="link" aria-label={`Use the Original's shot for ${selected.name}`}
                onClick={() => void setChange(() => dimensionGuideSetRestore(setId, 'view', selected.id))}>Use the Original's</Button>}
              {setId === null && <>
                <Button type="button" size="sm" variant="outline" disabled={shown.views[0]?.id === selected.id} onClick={() => moveView(selected, -1)}>Move earlier</Button>
                <Button type="button" size="sm" variant="outline" disabled={shown.views[shown.views.length - 1]?.id === selected.id} onClick={() => moveView(selected, 1)}>Move later</Button>
                <Button type="button" size="sm" variant="outline" onClick={() => setRemovingView(selected)}>Remove view</Button>
              </>}
              {setId !== null && <Button type="button" size="sm" variant="outline" onClick={() => { setViewId(null); void setChange(() => dimensionGuideSetLeaveOut(setId, 'view', selected.id)); }}>Leave out view</Button>}
            </div>
            <div className="guide-lineeditor">
              <DimensionLineEditor guide={shown} view={selected}
                shot={shotNo(selected.container_id) ?? null}
                examplePath={shotOf(selected.container_id)?.example_path ?? null}
                hasReference={reference !== null}
                nameOf={id => { const dimension = shown.dimensions.find(d => d.id === id) ?? setView?.left_out.dimensions.find(d => d.id === id); return dimension ? dimensionName(dimension, fields) : 'Removed dimension'; }}
                isList={id => { const dimension = shown.dimensions.find(d => d.id === id); return fields.find(field => field.key === dimension?.attribute_key)?.core_type === 'decimal_list'; }}
                onSaved={next => { if (setId === null) setGuide(next); setSaved(true); setError(null); }}
                ops={lineOps}
                aside={setId === null ? <ReferenceDrawing view={selected} keptAt={reference?.kept_at ?? null} version={reference?.drawing_sha ?? null}
                  onRemove={() => void change(() => dimensionGuideReferenceRemove(selected.id))} /> : undefined} />
            </div>
          </div>
        )}
      </section>
    </>}

    <Dialog open={removing !== null} onOpenChange={open => { if (!open) setRemoving(null); }}>
      <DialogContent>
        <DialogTitle>Remove {removing ? dimensionName(removing.dimension, fields) : ''}?</DialogTitle>
        <DialogDescription>
          Its lines are used in {removing?.views.join(' and ')}. Removing the dimension removes those lines too.
        </DialogDescription>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => setRemoving(null)}>Keep</Button>
          <Button type="button" onClick={() => { const target = removing; setRemoving(null); if (target) void change(() => dimensionGuideDimensionRemove(target.dimension.id)); }}>Remove</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
    <Dialog open={removingView !== null} onOpenChange={open => { if (!open) setRemovingView(null); }}>
      <DialogContent>
        <DialogTitle>Remove the {removingView?.name} view?</DialogTitle>
        <DialogDescription>Its drawings in sessions are removed too.</DialogDescription>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => setRemovingView(null)}>Keep</Button>
          <Button type="button" onClick={() => { const target = removingView; setRemovingView(null); setViewId(null); if (target) void change(() => dimensionGuideViewRemove(target.id)); }}>Remove view</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>;
}

/** VA2: the views part in the Settings shell, its item type from the drawer (until VA3b's Views page). */
export { DimensionsSection as OldViewsPage };
