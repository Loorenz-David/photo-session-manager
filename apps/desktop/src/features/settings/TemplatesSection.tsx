import { useEffect, useMemo, useRef, useState } from 'react';
import { GripVertical, Info, Plus, X } from 'lucide-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, rectSortingStrategy, sortableKeyboardCoordinates, useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ChoiceSelect } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { ItemTypePicker, useItemTypes } from '@/features/form/ItemTypePicker';
import {
  addContainer, createTemplate, deleteTemplate, getTemplate, listTemplates, pickExampleFiles,
  removeContainer, reorderContainers, setExample, setLabel, setPresets, setShootingOrder,
  type Presets, type Template, type TemplateSummary,
} from '@/services/templates';
import {
  templateRuleShotAdd, templateRuleShotExampleSet, templateRuleShotLabelSet, templateRuleShotPresetsSet, templateRuleShotRemove,
  templateRuleOrderReset, templateRuleShotSet, templateRuleShotsOrderSet, templateRulesList, templateRuleTypeExampleReset,
  templateRuleTypeExampleSet, templateRuleTypeLabelSet, type Rule, type RuleShot,
} from '@/services/templateRules';
import {
  templateComparisonRemove, templateComparisonSet, templateComparisonsList, type Comparison,
} from '@/services/templateComparisons';
import { ComparePicker } from './ComparePicker';
import { INITIAL_FRAME, PresetPreview, PresetResult, SAVE_REST_MS, type PresetShown } from './PresetPreview';
import { SetBar } from './SetBar';

type Container = Template['containers'][number];
type Order = 'final' | 'shooting';
const SHAPES = [
  { value: '', label: 'As the session' }, { value: 'original', label: 'Original' },
  { value: '1:1', label: '1:1' }, { value: '4:5', label: '4:5' },
  { value: '3:2', label: '3:2' }, { value: '2:3', label: '2:3' }, { value: '16:9', label: '16:9' },
];
const ZOOM_SAVE_MS = SAVE_REST_MS;

/** The ids of `ids` with `active` moved to where `over` is (dnd-kit's sortable move). */
export function moved(ids: number[], active: number, over: number): number[] | null {
  const from = ids.indexOf(active);
  const to = ids.indexOf(over);
  if (from < 0 || to < 0 || from === to) return null;
  const next = ids.slice();
  next.splice(to, 0, next.splice(from, 1)[0]);
  return next;
}

/**
 * The container's zoom slider: the preview follows the slider at once, the value is saved once it rests. CR10 ZD: the
 * save carries the latest stored presets (a preset changed meanwhile is not undone), and `cancel` drops a pending save
 * (a crop drag's save already carries the draft).
 */
function useZoomDraft(container: Container, onPresets: (presets: Presets) => void) {
  const [draft, setDraft] = useState(container.presets.zoom);
  const timer = useRef<number | undefined>(undefined);
  const latest = useRef(container.presets);
  latest.current = container.presets;
  useEffect(() => { setDraft(container.presets.zoom); }, [container.presets.zoom]);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const change = (zoom: number) => {
    setDraft(zoom);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      timer.current = undefined;
      if (zoom !== latest.current.zoom) onPresets({ ...latest.current, zoom });
    }, ZOOM_SAVE_MS);
  };
  const cancel = () => { window.clearTimeout(timer.current); timer.current = undefined; };
  return [draft, change, cancel] as const;
}

/**
 * The shot's description behind an info button. CR20 OP5: on a type card in a set, `value` is the set's own description
 * (empty = the Original's, shown as the placeholder).
 */
function DescriptionButton({ value, title, placeholder, onSave }: { value: string | null; title: string; placeholder?: string | null; onSave: (description: string) => void }) {
  const [open, setOpen] = useState(false);
  const [text, setText] = useState(value ?? '');
  useEffect(() => { if (open) setText(value ?? ''); }, [open, value]);
  return <Popover open={open} onOpenChange={setOpen}>
    <PopoverTrigger asChild>
      <button type="button" className="template-icon-button" aria-label={`Description, ${title}`} data-filled={value || placeholder ? true : undefined}><Info aria-hidden /></button>
    </PopoverTrigger>
    <PopoverContent align="end" className="w-80">
      <label className="flex flex-col gap-1 text-sm font-medium">How to take this shot
        <Textarea aria-label={`Description of ${title}`} value={text} placeholder={placeholder || 'Where you stand, the height, what must be in the frame…'}
          onChange={event => setText(event.target.value)} />
      </label>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="sm" onClick={() => setOpen(false)}>Cancel</Button>
        <Button type="button" size="sm" onClick={() => { onSave(text); setOpen(false); }}>Save description</Button>
      </div>
    </PopoverContent>
  </Popover>;
}

/** CR10 RE4: × on the Original (and on a set's added shot, which exists only there) deletes the shot, after asking. */
function RemoveButton({ title, onRemove }: { title: string; onRemove: () => void }) {
  const [open, setOpen] = useState(false);
  return <Popover open={open} onOpenChange={setOpen}>
    <PopoverTrigger asChild>
      <button type="button" className="template-icon-button" aria-label={`Delete shot ${title}`}><X aria-hidden /></button>
    </PopoverTrigger>
    <PopoverContent align="end" className="w-64">
      <p>Delete {title} and its example photo?</p>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="sm" onClick={() => setOpen(false)}>Keep</Button>
        <Button type="button" size="sm" onClick={() => { setOpen(false); onRemove(); }}>Delete shot</Button>
      </div>
    </PopoverContent>
  </Popover>;
}

const MARK_WORDS = { changed: 'Changed', added: 'Added', left_out: 'Left out' } as const;
type Mark = keyof typeof MARK_WORDS;

/**
 * CR20 OP5: a type shot's own values in the open set (`null` = the Original's) and the Original's name and description
 * (the placeholders).
 */
type OwnInSet = { name: string | null; description: string | null; example: boolean; originalName: string; originalDescription: string | null };

/**
 * One container card. With no `mark` and no `typeInRule` it is the Original's card (CR7's editor; × "Delete shot"). In an
 * open set (CR9 RE4, CR10 RE4) an added shot is the same full card with `mark="added"`; a type shot (`typeInRule`) keeps
 * split, shape, zoom and the crop drag, its × "Leave out in this set" leaves it out (no confirmation), and a left-out one
 * shows only "Bring back". CR20 OP5 (RE4 v12): its photo, name and description are the set's own (`own`) when given —
 * Replace photo, the name input over the Original's name, the description — and "Use the Original's photo" shows while
 * the set has its own photo.
 */
function TemplateCard({ container, order, onPresets, onLabel, onReplace, onRemove, mark, typeInRule = false, onBringBack,
  own, onUseOriginal, comparison, onCompare, onUncompare }:
  { container: Container; order: Order; onPresets: (presets: Presets) => void;
    onLabel: (name: string, description: string) => void; onReplace: () => void; onRemove: () => void;
    mark?: Mark; typeInRule?: boolean; onBringBack?: () => void; own?: OwnInSet; onUseOriginal?: () => void;
    comparison?: Comparison; onCompare?: () => void; onUncompare?: () => void }) {
  const leftOut = mark === 'left_out';
  // CR10 RE6: in a set every card but a left-out one can be dragged (the service decides whether the order becomes own).
  const sortable = useSortable({ id: container.id, disabled: leftOut });
  const [zoom, setZoom, cancelZoom] = useZoomDraft(container, onPresets);
  const number = order === 'shooting' ? container.shoot_no : container.final_no;
  const title = container.name ?? `Container ${container.final_no}`;
  // The name and description this card writes: the set's own on a type card in a set, else the shot's.
  const name = own ? own.name : container.name;
  const description = own ? own.description : container.description;
  const editable = !typeInRule || own !== undefined;
  const saveName = (value: string) => { if (value.trim() !== (name ?? '')) onLabel(value, description ?? ''); };
  return <article ref={sortable.setNodeRef} className="template-card" data-testid={`template-card-${container.id}`} data-dragging={sortable.isDragging || undefined}
    data-mark={mark} data-comparing={comparison && !leftOut ? true : undefined} style={{ transform: CSS.Translate.toString(sortable.transform), transition: sortable.transition }}>
    <div className="template-card-heading">
      {!leftOut && <button type="button" className="template-drag-handle" aria-label={`Drag ${title}`} {...sortable.attributes} {...sortable.listeners}><GripVertical aria-hidden /></button>}
      {!leftOut && <span className="template-card-number" aria-label={order === 'shooting' ? `Shot ${number}` : `Image ${number}`}>{number}</span>}
      {!editable || leftOut
        ? <span className="template-name template-name-fixed">{title}</span>
        : <Input key={`${container.id}-${name ?? ''}`} className="template-name" aria-label={`Name of container ${container.final_no}`}
          placeholder={own ? own.originalName : `Container ${container.final_no}`} defaultValue={name ?? ''} maxLength={60}
          onBlur={event => saveName(event.target.value)}
          onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); if (event.key === 'Escape') { event.currentTarget.value = name ?? ''; event.currentTarget.blur(); } }} />}
      {mark && <span className="template-card-mark">{MARK_WORDS[mark]}</span>}
      {!leftOut && onCompare && <Button type="button" variant="outline" size="sm" className="template-compare-button" aria-label={`Compare ${title}`} onClick={onCompare}>Compare</Button>}
      {editable && !leftOut && <DescriptionButton value={description} title={title} placeholder={own?.originalDescription}
        onSave={text => onLabel(name ?? '', text)} />}
      {typeInRule
        ? !leftOut && <button type="button" className="template-icon-button" aria-label={`Leave out ${title} in this set`} onClick={onRemove}><X aria-hidden /></button>
        : <RemoveButton title={title} onRemove={onRemove} />}
    </div>
    {leftOut
      ? <Button type="button" variant="outline" size="sm" aria-label={`Bring back ${title}`} onClick={onBringBack}>Bring back</Button>
      : <TemplateCardBody container={container} order={order} title={title} zoom={zoom} setZoom={setZoom} replaceable={editable}
        onPresets={onPresets} onReplace={onReplace} onPosition={cancelZoom} comparison={comparison} onUncompare={onUncompare} />}
    {!leftOut && own?.example && <Button type="button" variant="link" size="sm" className="template-use-original" onClick={onUseOriginal}>Use the Original's photo</Button>}
  </article>;
}

/**
 * CR11 CP5: the compared shot beside the card's own, the same size, with its own crop (not draggable) and a caption.
 * CR12 CP5a: its result is drawn in the card's results row (`onShown`).
 */
function ComparedShot({ comparison, onUncompare, onShown }: { comparison: Comparison; onUncompare?: () => void; onShown: (shown: PresetShown) => void }) {
  const shot = comparison.other_shot;
  const title = shot.name ?? `Container ${shot.final_no}`;
  return <div className="template-compare-other" data-testid="compare-other">
    <PresetPreview path={shot.example_path} presets={shot.presets} result={false} onShown={onShown} />
    <div className="template-compare-caption">
      <span data-testid="compare-caption">{`${comparison.other_item_type} · ${comparison.other_set_name} · ${title}`}</span>
      <button type="button" className="template-icon-button" aria-label="Remove comparison" onClick={onUncompare}><X aria-hidden /></button>
    </div>
  </div>;
}

function TemplateCardBody({ container, order, title, zoom, setZoom, replaceable, onPresets, onReplace, onPosition, comparison, onUncompare }:
  { container: Container; order: Order; title: string; zoom: number; setZoom: (zoom: number) => void; replaceable: boolean;
    onPresets: (presets: Presets) => void; onReplace: () => void; onPosition: () => void;
    comparison?: Comparison; onUncompare?: () => void }) {
  // CR12 CP5a: with a comparison, both results sit together under the two pictures, each from what its picture shows.
  const [ownShown, setOwnShown] = useState<PresetShown>({ frame: INITIAL_FRAME, position: container.presets.frame_position });
  const [otherShown, setOtherShown] = useState<PresetShown>({ frame: INITIAL_FRAME, position: comparison?.other_shot.presets.frame_position ?? container.presets.frame_position });
  const ownPresets = { ...container.presets, zoom };
  // CR10 ZD: the crop's save carries the zoom draft, so a pending zoom save is dropped.
  const preview = <PresetPreview path={container.example_path} presets={ownPresets} result={!comparison} onShown={comparison ? setOwnShown : undefined}
    onPosition={frame_position => { onPosition(); onPresets({ ...container.presets, zoom, frame_position }); }}
    // CR17 TK1: an arrow's move drops the slider's pending save at once; its own save carries the zoom draft.
    onNudge={onPosition} />;
  const own = !replaceable
    ? <div className="template-replace">{preview}</div>
    : <button type="button" className="template-replace" onClick={onReplace} aria-label={container.example_path ? `Replace photo, ${title}` : `Add photo, ${title}`}>
      {preview}
      <span className="template-replace-hint">{container.example_path ? 'Replace photo' : 'Add photo'}</span>
    </button>;
  return <>
    {comparison
      ? <>
        <div className="template-compare">
          <div className="template-compare-own" data-testid="compare-own">{own}</div>
          <ComparedShot comparison={comparison} onUncompare={onUncompare} onShown={setOtherShown} />
        </div>
        <div className="template-compare-results" data-testid="compare-results" aria-label="Results">
          <PresetResult path={container.example_path} presets={ownPresets} shown={ownShown} />
          <PresetResult path={comparison.other_shot.example_path} presets={comparison.other_shot.presets} shown={otherShown} />
        </div>
      </>
      : own}
    <span className="template-shoot-badge" aria-label={order === 'shooting' ? `Final image ${container.final_no}` : `Shooting number ${container.shoot_no}`}>
      {order === 'shooting' ? `Image ${container.final_no}` : `Shot ${container.shoot_no}`}
    </span>
    <div className="template-card-controls">
      <label className="template-split"><Checkbox aria-label={`Split container ${container.final_no}`} checked={container.presets.split}
        onCheckedChange={checked => onPresets({ ...container.presets, split: checked === true })} /> Split into Left and Right</label>
      <span className="template-control-label" aria-hidden>Shape</span>
      <ChoiceSelect className="template-shape-select" aria-label={`Shape container ${container.final_no}`} value={container.presets.shape ?? ''} choices={SHAPES}
        onValueChange={shape => onPresets({ ...container.presets, shape: shape || null })} />
      <span className="template-control-label" aria-hidden>Zoom</span>
      <div className="template-zoom">
        <input type="range" min={0} max={80} step={5} aria-label={`Zoom container ${container.final_no}`} value={zoom}
          onChange={event => setZoom(Number(event.target.value))} />
        <output aria-label={`Zoom of container ${container.final_no}`}>{zoom === 0 ? 'None' : `${zoom} % · ${(100 / (100 - zoom)).toFixed(2).replace(/\.?0+$/, '')}×`}</output>
      </div>
    </div>
  </>;
}

/** Templates are local database settings; each editor action commits its own change. */
export function TemplatesSection({ active = true }: { active?: boolean }) {
  const [itemType, setItemType] = useState('');
  const [summaries, setSummaries] = useState<TemplateSummary[]>([]);
  const [template, setTemplate] = useState<Template | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [order, setOrder] = useState<Order>('final');
  const [deleteOpen, setDeleteOpen] = useState(false);
  // CR9 RE3, CR10 RE5: the template's sets (code: rules; `null` until read), whether reading them failed, the open set
  // (`null` = the Original).
  const [rules, setRules] = useState<Rule[] | null>(null);
  const [rulesFailed, setRulesFailed] = useState(false);
  const [selectedRule, setSelectedRule] = useState<number | null>(null);
  // CR11 CP5: the template's comparisons (a failed read = none, no alert) and the card whose Compare picker is open.
  const [comparisons, setComparisons] = useState<Comparison[]>([]);
  const [comparing, setComparing] = useState<{ ruleId: number | null; containerId: number } | null>(null);
  const shopTypes = useItemTypes(active);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  useEffect(() => { if (active) void listTemplates().then(setSummaries).catch(e => setError(String(e))); }, [active]);
  useEffect(() => {
    let live = true;
    if (!active || itemType.trim() === '') { setTemplate(null); return; }
    void getTemplate(itemType).then(found => { if (live) setTemplate(found); }).catch(e => { if (live) setError(String(e)); });
    return () => { live = false; };
  }, [active, itemType]);
  // A rule's shots follow the type's template, so the rules are read again whenever it changes.
  useEffect(() => {
    let live = true;
    if (!template) { setRules(null); setRulesFailed(false); setSelectedRule(null); return; }
    void templateRulesList(template.id)
      .then(found => { if (live) { setRules(found); setRulesFailed(false); } })
      .catch(() => { if (live) { setRules(null); setRulesFailed(true); } });
    return () => { live = false; };
  }, [template]);
  useEffect(() => { setSelectedRule(null); }, [template?.id]);
  useEffect(() => {
    let live = true;
    setComparisons([]);
    if (template?.id === undefined) return;
    void templateComparisonsList(template.id).then(found => { if (live) setComparisons(found); }).catch(() => { if (live) setComparisons([]); });
    return () => { live = false; };
  }, [template?.id]);
  // Types with a template come first, then the shop's other types.
  const choices = useMemo(() => Array.from(new Set([...summaries.map(s => s.item_type), ...(shopTypes.types ?? [])])), [shopTypes.types, summaries]);
  const hints = useMemo(() => Object.fromEntries(summaries.map(s => [s.item_type, s.container_count === 1 ? '1 container' : `${s.container_count} containers`])), [summaries]);
  const ordered = template?.containers.slice().sort((a, b) => order === 'shooting' ? a.shoot_no - b.shoot_no : a.final_no - b.final_no) ?? [];
  // CR9 RE4, CR10 RE5: an open set turns the cards into its shots (left-out ones included), in the same order switch.
  const rule = rules?.find(r => r.id === selectedRule) ?? null;
  const ruleShots = rule?.shots.slice().sort((a, b) => order === 'shooting' ? a.shoot_index - b.shoot_index : a.final_index - b.final_index) ?? [];
  const shownIds = rule ? ruleShots.map(s => s.container.id) : ordered.map(c => c.id);
  const refreshList = () => { void listTemplates().then(setSummaries).catch(e => setError(String(e))); };
  const failure = async (cause: unknown) => {
    setError(cause instanceof Error ? cause.message : String(cause));
    if (itemType.trim()) {
      try { setTemplate(await getTemplate(itemType)); } catch { /* keep the visible failure */ }
    }
  };
  const change = async (op: () => Promise<Template>) => {
    try { setTemplate(await op()); setError(null); } catch (cause) { await failure(cause); }
  };
  const ruleChange = async (op: () => Promise<Rule[]>): Promise<Rule[] | null> => {
    try {
      const next = await op();
      setRules(next);
      setError(null);
      if (selectedRule !== null && !next.some(r => r.id === selectedRule)) setSelectedRule(null);
      return next;
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      if (template) {
        try { setRules(await templateRulesList(template.id)); } catch { /* keep the visible failure */ }
      }
      return null;
    }
  };
  const compareChange = async (op: () => Promise<Comparison[]>) => {
    try { setComparisons(await op()); setError(null); } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  /** The card's comparison in the open set, and its Compare / × handlers. */
  const compareProps = (containerId: number) => ({
    comparison: comparisons.find(c => (c.rule_id ?? null) === selectedRule && c.container_id === containerId),
    onCompare: () => setComparing({ ruleId: selectedRule, containerId }),
    onUncompare: () => { if (template) void compareChange(() => templateComparisonRemove(template.id, selectedRule, containerId)); },
  });
  const create = async () => {
    try { setTemplate(await createTemplate(itemType)); setError(null); refreshList(); } catch (cause) { await failure(cause); }
  };
  const addPhotos = async () => {
    if (!template) return;
    try {
      const paths = await pickExampleFiles();
      let latest: Template | null = null;
      for (const path of paths) latest = await addContainer(template.id, path);
      if (latest) { setTemplate(latest); refreshList(); setError(null); }
    } catch (cause) { await failure(cause); }
  };
  const dragEnd = (event: DragEndEvent) => {
    if (!template || !event.over) return;
    if (rule) {
      // CR10 RE6: any shown card moves (every shown id is sent, left-out ones where they are); the service keeps the set
      // following the Original when only added shots moved among the Original's shots in their order.
      const ids = moved(shownIds, Number(event.active.id), Number(event.over.id));
      if (ids) void ruleChange(() => templateRuleShotsOrderSet(rule.id, order === 'shooting', ids));
      return;
    }
    const ids = moved(ordered.map(c => c.id), Number(event.active.id), Number(event.over.id));
    if (!ids) return;
    // Show the new order at once; the stored template replaces it when the write returns.
    const position = new Map(ids.map((id, index) => [id, index + 1]));
    const key = order === 'shooting' ? 'shoot_no' : 'final_no';
    setTemplate({ ...template, containers: template.containers.map(c => ({ ...c, [key]: position.get(c.id) ?? c[key] })) });
    void change(() => order === 'shooting' ? setShootingOrder(template.id, ids) : reorderContainers(template.id, ids));
  };
  const replace = async (container: Container) => {
    try {
      const paths = await pickExampleFiles();
      if (paths[0]) await change(() => setExample(container.id, paths[0]));
    } catch (cause) { await failure(cause); }
  };
  const addRulePhotos = async (ruleId: number) => {
    try {
      const paths = await pickExampleFiles();
      for (const path of paths) await ruleChange(() => templateRuleShotAdd(ruleId, path));
    } catch (cause) { await failure(cause); }
  };
  const replaceRuleExample = async (shotId: number) => {
    try {
      const paths = await pickExampleFiles();
      if (paths[0]) await ruleChange(() => templateRuleShotExampleSet(shotId, paths[0]));
    } catch (cause) { await failure(cause); }
  };
  /** CR20 OP5: "Replace photo" on a type card in a set gives the set its own copy. */
  const replaceTypeExample = async (ruleId: number, containerId: number) => {
    try {
      const paths = await pickExampleFiles();
      if (paths[0]) await ruleChange(() => templateRuleTypeExampleSet(ruleId, containerId, paths[0]));
    } catch (cause) { await failure(cause); }
  };
  const ruleCard = (ruleId: number, shot: RuleShot) => {
    const container = shot.container;
    if (shot.mark === 'added') {
      return <TemplateCard key={container.id} container={container} order={order} mark="added" {...compareProps(container.id)}
        onPresets={presets => void ruleChange(() => templateRuleShotPresetsSet(container.id, presets))}
        onLabel={(name, description) => void ruleChange(() => templateRuleShotLabelSet(container.id, name, description))}
        onReplace={() => void replaceRuleExample(container.id)} onRemove={() => void ruleChange(() => templateRuleShotRemove(container.id))} />;
    }
    const set = (left_out: boolean, presets: Presets) => void ruleChange(() => templateRuleShotSet(ruleId, container.id, { left_out, ...presets }));
    const original = template?.containers.find(c => c.id === container.id);
    const own: OwnInSet = {
      name: shot.own_name, description: shot.own_description, example: shot.own_example,
      originalName: original?.name ?? `Container ${original?.final_no ?? container.final_no}`, originalDescription: original?.description ?? null,
    };
    return <TemplateCard key={container.id} container={container} order={order} typeInRule own={own} {...compareProps(container.id)}
      mark={shot.mark === 'changed' || shot.mark === 'left_out' ? shot.mark : undefined}
      onPresets={presets => set(false, presets)}
      onLabel={(name, description) => void ruleChange(() => templateRuleTypeLabelSet(ruleId, container.id, name, description))}
      onReplace={() => void replaceTypeExample(ruleId, container.id)}
      onUseOriginal={() => void ruleChange(() => templateRuleTypeExampleReset(ruleId, container.id))}
      onRemove={() => set(true, container.presets)} onBringBack={() => set(false, container.presets)} />;
  };
  const remove = (container: Container) => { void change(() => removeContainer(container.id).then(t => { refreshList(); return t; })); };
  const deleteCurrent = async () => {
    if (!template) return;
    try { await deleteTemplate(template.id); setTemplate(null); setError(null); refreshList(); } catch (cause) { await failure(cause); }
  };

  return <div className="templates-editor">
    <h2>Shooting templates</h2>
    <p className="health-detail">Choose an item type to see or make its template. Types that already have one show how many containers it has.</p>
    <ItemTypePicker id="template-item-type" value={itemType} onChange={setItemType} types={choices} failed={shopTypes.failed} hints={hints} />
    {error && <p role="alert">{error}</p>}
    {itemType.trim() && !template && <Button type="button" onClick={() => void create()}>Create template</Button>}
    {template && <>
      <SetBar templateId={template.id} itemType={template.item_type} sets={rules} failed={rulesFailed}
        open={selectedRule} onOpen={setSelectedRule} onSets={setRules} change={ruleChange} />
      <div className="template-toolbar">
        <div className="template-order-switch" role="group" aria-label="Order">
          <button type="button" aria-pressed={order === 'final'} onClick={() => setOrder('final')}>Final order</button>
          <button type="button" aria-pressed={order === 'shooting'} onClick={() => setOrder('shooting')}>Shooting order</button>
        </div>
        {rule && (order === 'shooting' ? rule.own_shooting : rule.own_final) && <>
          <span className="template-own-order">Own order</span>
          <Button type="button" variant="outline" size="sm" onClick={() => void ruleChange(() => templateRuleOrderReset(rule.id, order === 'shooting'))}>Use the Original's order</Button>
        </>}
        <Button type="button" variant="outline" className="template-delete" onClick={() => setDeleteOpen(true)}>Delete template</Button>
      </div>
      <p className="health-detail">{order === 'shooting'
        ? 'Drag the containers into the order you shoot them. The final image order stays as it is.'
        : 'Drag the containers into the order the images are published in.'}</p>
      {rule && <p className="set-line" data-testid="set-line">
        Editing set {rule.display_name}: {rule.usable ? `changes apply only to ${rule.sentence}` : 'not used until its conditions are complete'}
        {' · '}<button type="button" className="set-line-original" aria-label="Show the Original" onClick={() => setSelectedRule(null)}>Original</button>
      </p>}
      <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={dragEnd}>
        <SortableContext items={shownIds} strategy={rectSortingStrategy}>
          <div className="template-cards" data-set-frame={rule ? true : undefined}>
            {rule ? <>
              {ruleShots.map(shot => ruleCard(rule.id, shot))}
              <div className="template-add-tile">
                <button type="button" className="template-add-main" onClick={() => void addRulePhotos(rule.id)}>
                  <Plus aria-hidden /><span>Add shot to {rule.display_name}</span><small>Choose one or more example photos</small>
                </button>
                <button type="button" className="template-add-empty" onClick={() => void ruleChange(() => templateRuleShotAdd(rule.id, null))}>Add without a photo</button>
              </div>
            </> : <>
            {ordered.map(container => <TemplateCard key={container.id} container={container} order={order} {...compareProps(container.id)}
              onPresets={presets => void change(() => setPresets(container.id, presets))}
              onLabel={(name, description) => void change(() => setLabel(container.id, name, description))}
              onReplace={() => void replace(container)} onRemove={() => remove(container)} />)}
            <div className="template-add-tile">
              <button type="button" className="template-add-main" onClick={() => void addPhotos()}>
                <Plus aria-hidden /><span>Add container</span><small>Choose one or more example photos</small>
              </button>
              <button type="button" className="template-add-empty"
                onClick={() => void change(() => addContainer(template.id, null).then(t => { refreshList(); return t; }))}>Add without a photo</button>
            </div>
            </>}
          </div>
        </SortableContext>
      </DndContext>
    </>}
    {template && <ComparePicker open={comparing !== null} itemType={template.item_type}
      onOpenChange={next => { if (!next) setComparing(null); }}
      onChoose={(otherTemplateId, otherRuleId, otherContainerId) => {
        const card = comparing;
        setComparing(null);
        if (card) void compareChange(() => templateComparisonSet(template.id, card.ruleId, card.containerId, otherTemplateId, otherRuleId, otherContainerId));
      }} />}
    <Dialog open={deleteOpen} onOpenChange={setDeleteOpen}>
      <DialogContent>
        <DialogTitle>Delete shooting template?</DialogTitle>
        <DialogDescription>Delete the template for {template?.item_type}? Its example photos will also be removed.</DialogDescription>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => setDeleteOpen(false)}>Cancel</Button>
          <Button type="button" onClick={() => { setDeleteOpen(false); void deleteCurrent(); }}>Delete template</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>;
}
