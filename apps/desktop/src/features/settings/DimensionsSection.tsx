import { useEffect, useMemo, useState } from 'react';
import { GripVertical, Plus, X } from 'lucide-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ItemTypePicker, useItemTypes } from '@/features/form/ItemTypePicker';
import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate, dimensionGuideDimensionUsage,
  dimensionGuideDimensionsReorder, dimensionGuideFields, dimensionGuideGet, dimensionGuideReferenceRemove, dimensionGuideViewAdd,
  dimensionGuideViewRemove, dimensionGuideViewUpdate, dimensionGuideViewsReorder, type DimensionField, type DimensionGuide,
} from '@/services/dimensionGuide';
import { illustrationReferenceRender, illustrationUrl } from '@/services/illustrations';
import { getTemplate, listTemplates, type Template, type TemplateSummary } from '@/services/templates';
import { DimensionLineEditor } from './DimensionLineEditor';
import { moved } from './TemplatesSection';

export type GuideDimension = DimensionGuide['dimensions'][number];
export type GuideView = DimensionGuide['views'][number];
type Container = Template['containers'][number];

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** The name a dimension goes by: its own label, else its field's label, else the field key. */
export function dimensionName(dimension: GuideDimension, fields: readonly DimensionField[]): string {
  return dimension.label?.trim() || fields.find(field => field.key === dimension.attribute_key)?.label || dimension.attribute_key;
}

/** "Kept 4 Dec": the app's short date. */
export function keptOn(ms: number): string {
  return `Kept ${new Date(ms).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}`;
}

/** A view as the segment names it: "Front · shot 1" (design page §5). */
function viewLabel(view: GuideView, containers: readonly Container[]): string {
  const shot = containers.find(c => c.id === view.container_id)?.shoot_no;
  return shot === undefined ? `${view.name} · no shot` : `${view.name} · shot ${shot}`;
}

function DimensionRow({ dimension, index, fields, onUpdate, onRemove }: {
  dimension: GuideDimension; index: number; fields: readonly DimensionField[];
  onUpdate: (label: string | null, hint: string | null, required: boolean) => void; onRemove: () => void;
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
export function DimensionsSection({ active = true, onOpenTemplates }: { active?: boolean; onOpenTemplates?: () => void }) {
  const [itemType, setItemType] = useState('');
  const [summaries, setSummaries] = useState<TemplateSummary[]>([]);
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
  const shopTypes = useItemTypes(active);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  useEffect(() => { if (active) void listTemplates().then(setSummaries).catch(e => setError(message(e))); }, [active]);
  useEffect(() => {
    let live = true;
    setTemplate(undefined);
    setGuide(null);
    setSaved(false);
    setViewId(null);
    setNewView(null);
    if (!active || itemType.trim() === '') return;
    setError(null);
    void (async () => {
      try {
        const found = await getTemplate(itemType);
        if (!live) return;
        setTemplate(found);
        if (!found) return;
        const [loaded, eligible] = await Promise.all([dimensionGuideGet(itemType), dimensionGuideFields()]);
        if (!live) return;
        setGuide(loaded);
        setFields(eligible);
      } catch (cause) {
        if (live) setError(message(cause));
      }
    })();
    return () => { live = false; };
  }, [active, itemType]);

  const choices = useMemo(() => Array.from(new Set([...summaries.map(s => s.item_type), ...(shopTypes.types ?? [])])), [shopTypes.types, summaries]);
  const hints = useMemo(() => Object.fromEntries(summaries.map(s => [s.item_type, 'has a template'])), [summaries]);
  const containers = useMemo(() => (template?.containers ?? []).slice().sort((a, b) => a.shoot_no - b.shoot_no), [template]);
  const selected = guide?.views.find(view => view.id === viewId) ?? guide?.views[0] ?? null;

  /** One command; the guide it answers is what is shown, with "Saved". */
  const change = async (op: () => Promise<DimensionGuide>): Promise<DimensionGuide | null> => {
    try {
      const next = await op();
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

  const askRemove = async (dimension: GuideDimension) => {
    try {
      const views = await dimensionGuideDimensionUsage(dimension.id);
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
    if (!guide) return;
    const before = new Set(guide.views.map(view => view.id));
    const next = await change(() => dimensionGuideViewAdd(guide.item_type, name, containerId, detailOf));
    const added = next?.views.find(view => !before.has(view.id));
    if (added) setViewId(added.id);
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

  const offered = fields.filter(field => !guide?.dimensions.some(d => d.attribute_key === field.key));
  const root = selected ? guide?.views.find(view => view.id === (selected.detail_of ?? selected.id)) ?? selected : null;
  const reference = selected ? guide?.references.find(r => r.view_id === selected.id) ?? null : null;

  return <div className="guide-editor">
    <div className="guide-head">
      <h2>Dimensions</h2>
      <span className="guide-saved" role="status">{saved ? 'Saved' : ''}</span>
    </div>
    <p className="health-detail">Which dimensions a kind of piece has, and where each line goes on its drawing. The list order is the measuring order.</p>
    <ItemTypePicker id="guide-item-type" value={itemType} onChange={setItemType} types={choices} failed={shopTypes.failed} hints={hints} />
    {error && <p role="alert">{error}</p>}
    {itemType.trim() !== '' && template === null && (
      <p className="guide-no-template">Make a shooting template first.{' '}
        <button type="button" className="guide-link" onClick={onOpenTemplates}>Shooting templates</button>
      </p>
    )}
    {guide && template && <>
      <section aria-label="Dimensions list" className="guide-block">
        <h3 className="section-caps">Dimensions <small>· measuring order</small></h3>
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={dragEnd}>
          <SortableContext items={guide.dimensions.map(d => d.id)} strategy={verticalListSortingStrategy}>
            <ol className="guide-rows">
              {guide.dimensions.map((dimension, index) => <DimensionRow key={dimension.id} dimension={dimension} index={index} fields={fields}
                onUpdate={(label, hint, required) => void change(() => dimensionGuideDimensionUpdate(dimension.id, label, hint, required))}
                onRemove={() => void askRemove(dimension)} />)}
            </ol>
          </SortableContext>
        </DndContext>
        <select className="guide-add" aria-label="Add dimension" value="" disabled={offered.length === 0}
          onChange={event => { const key = event.target.value; if (key) void change(() => dimensionGuideDimensionAdd(guide.item_type, key)); }}>
          <option value="">{offered.length === 0 && fields.length > 0 ? 'Every dimension field is added' : '＋ Add dimension'}</option>
          {offered.map(field => <option key={field.key} value={field.key}>{field.label}</option>)}
        </select>
      </section>

      <section aria-label="Views" className="guide-block">
        <div className="guide-views-head">
          <h3 className="section-caps">Views</h3>
          <div className="guide-segment" role="group" aria-label="Views">
            {guide.views.map(view => <button key={view.id} type="button" aria-pressed={selected?.id === view.id} onClick={() => { setViewId(view.id); setNewView(null); }}>
              {viewLabel(view, containers)}
            </button>)}
            <Popover open={menuOpen} onOpenChange={setMenuOpen}>
              <PopoverTrigger asChild><button type="button" aria-label="Add view"><Plus aria-hidden />＋</button></PopoverTrigger>
              <PopoverContent align="end" className="w-56">
                <div className="guide-menu">
                  <button type="button" onClick={() => { setMenuOpen(false); setNewView({ name: '', container: containers[0] ? String(containers[0].id) : '' }); }}>New view</button>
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
            <label>Shot<select aria-label="New view shot" value={newView.container} onChange={event => setNewView({ ...newView, container: event.target.value })}>
              {containers.map(c => <option key={c.id} value={c.id}>Shot {c.shoot_no}{c.name ? ` · ${c.name}` : ''}</option>)}
              <option value="">No shot</option>
            </select></label>
            <Button type="submit" size="sm" disabled={newView.name.trim() === ''}>Add view</Button>
            <Button type="button" size="sm" variant="outline" onClick={() => setNewView(null)}>Cancel</Button>
          </form>
        )}
        {guide.views.length === 0 && !newView && <p className="health-detail">No view yet. A view is one drawing of the piece, made from one shot of the template.</p>}
        {selected && (
          <div className="guide-view" data-testid={`guide-view-${selected.id}`}>
            <div className="guide-view-settings" role="group" aria-label={`${selected.name} view`}>
              <label>Name<Input key={`view-name-${selected.id}-${selected.name}`} aria-label="View name" defaultValue={selected.name} maxLength={60}
                onBlur={event => { const name = event.target.value.trim(); if (name !== '' && name !== selected.name) void change(() => dimensionGuideViewUpdate(selected.id, name, selected.container_id)); }}
                onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} /></label>
              <label>Shot<select aria-label="View shot" value={selected.container_id ?? ''}
                onChange={event => { const container = event.target.value === '' ? null : Number(event.target.value); void change(() => dimensionGuideViewUpdate(selected.id, selected.name, container)); }}>
                {containers.map(c => <option key={c.id} value={c.id}>Shot {c.shoot_no}{c.name ? ` · ${c.name}` : ''}</option>)}
                <option value="">No shot</option>
              </select></label>
              <Button type="button" size="sm" variant="outline" disabled={guide.views[0]?.id === selected.id} onClick={() => moveView(selected, -1)}>Move earlier</Button>
              <Button type="button" size="sm" variant="outline" disabled={guide.views[guide.views.length - 1]?.id === selected.id} onClick={() => moveView(selected, 1)}>Move later</Button>
              <Button type="button" size="sm" variant="outline" onClick={() => setRemovingView(selected)}>Remove view</Button>
            </div>
            <div className="guide-lineeditor">
              <DimensionLineEditor guide={guide} view={selected}
                shot={containers.find(c => c.id === selected.container_id)?.shoot_no ?? null}
                examplePath={containers.find(c => c.id === selected.container_id)?.example_path ?? null}
                hasReference={reference !== null}
                nameOf={id => { const dimension = guide.dimensions.find(d => d.id === id); return dimension ? dimensionName(dimension, fields) : 'Removed dimension'; }}
                onSaved={next => { setGuide(next); setSaved(true); setError(null); }}
                aside={<ReferenceDrawing view={selected} keptAt={reference?.kept_at ?? null} version={reference?.drawing_sha ?? null}
                  onRemove={() => void change(() => dimensionGuideReferenceRemove(selected.id))} />} />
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
