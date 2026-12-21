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
import { ChoiceSelect, type Choice } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { Switch } from '@/components/settings-kit';
import { ItemTypePicker, useItemTypes } from '@/features/form/ItemTypePicker';
import { ANSWERED_WITHOUT_REV, Lane, registerLane } from '@/lib/instant/lane';
import { freshRead, keptOrRead, publishShown, qk, reads, templateWritten, useWindowQuery, writeAnswer, writeChanged } from '@/lib/query';
import type { Pending } from '@/lib/instant/pending';
import {
  addContainer, createTemplate, deleteTemplate, pickExampleFiles,
  removeContainer, reorderContainers, setAddedShotCleanup, setAddedShotLook, setExample, setLabel, setPresets, setRuleShotCleanup, setRuleShotLook,
  setShootingOrder, setShotCleanup, setShotLook,
  type CleanupPreset, type Presets, type Template, type TemplateSummary,
} from '@/services/templates';
import {
  templateRuleShotAdd, templateRuleShotExampleSet, templateRuleShotLabelSet, templateRuleShotPresetsSet, templateRuleShotRemove,
  templateRuleOrderReset, templateRuleShotSet, templateRuleShotsOrderSet, templateRuleTypeExampleReset,
  templateRuleTypeExampleSet, templateRuleTypeLabelSet, type Rule, type RuleShot,
} from '@/services/templateRules';
import {
  templateComparisonRemove, templateComparisonSet, type Comparison,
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

/**
 * NE11 Task 7 (MC-ND9 §1, 10K ND15): a shot's Look select. `''` = Settings' main look (the shot names no look);
 * `UNCHANGED` = a set's type shot keeps the Original's look.
 */
type LookField = { value: string; choices: Choice[]; onChange: (value: string) => void };
const MAIN_LOOK = "Settings' main look";
const UNCHANGED = 'unchanged';
const lookOf = (value: string): number | null => (value === '' ? null : Number(value));

/**
 * SC8 Task 6 (book `10L` §Domain model, `10M` MC-SR13 §1): a shot's Clean-up group — Remove rollers, Replace what is
 * outside the set, and Frame beyond the edge (four margins, 0…50 % of the frame; all 0 = off). `value` is the shot's
 * effective clean-up (`null`: all on, no margins). On a set's type shot `unchanged` says whether it follows the
 * Original's; `onUseOriginal` makes it follow again.
 */
type CleanupField = { value: CleanupPreset | null; onChange: (next: CleanupPreset) => void; unchanged?: boolean; onUseOriginal?: () => void };
type Side = 'left' | 'right' | 'top' | 'bottom';
const SIDES: { side: Side; label: string }[] = [{ side: 'left', label: 'Left' }, { side: 'right', label: 'Right' }, { side: 'top', label: 'Top' }, { side: 'bottom', label: 'Bottom' }];
/** MC-SR13 §1: a margin is at most half the frame. */
const MAX_MARGIN = 0.5;
const ALL_ON: CleanupPreset = { rollers: true, set_extension: true, margins: null };
const marginOf = (preset: CleanupPreset | null, side: Side) => preset?.margins?.[side] ?? 0;
/** The margins as saved: only the sides that are not 0; none (`null`) when all are 0 (off). */
function marginsSaved(margins: Record<Side, number>): CleanupPreset['margins'] {
  const kept = Object.fromEntries(SIDES.map(({ side }) => [side, margins[side]] as const).filter(([, value]) => value !== 0));
  return Object.keys(kept).length === 0 ? null : kept;
}
/** A sent clean-up as the template shows it (absent margins = none). */
const shownCleanup = (next: CleanupPreset) => ({ ...next, margins: next.margins ?? null });
/** Two clean-ups mean the same (absent = all on, no margins). */
function sameCleanup(a: CleanupPreset | null | undefined, b: CleanupPreset | null | undefined): boolean {
  const [x, y] = [a ?? ALL_ON, b ?? ALL_ON];
  return x.rollers === y.rollers && x.set_extension === y.set_extension && SIDES.every(({ side }) => marginOf(x, side) === marginOf(y, side));
}

/** One margin in % (0…50): saved when the field is left or Enter is pressed; above 50 it says "At most 50 %" and nothing is sent. */
function MarginField({ label, value, number, onSave }: { label: string; value: number; number: number; onSave: (fraction: number) => void }) {
  const shown = String(Math.round(value * 1000) / 10);
  const [draft, setDraft] = useState(shown);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => { setDraft(shown); setProblem(null); }, [shown]);
  const commit = () => {
    const percent = draft.trim() === '' ? 0 : Number(draft);
    if (!Number.isFinite(percent) || percent < 0) { setProblem('From 0 to 50 %'); return; }
    if (percent > MAX_MARGIN * 100) { setProblem('At most 50 %'); return; }
    setProblem(null);
    const fraction = Math.round(percent * 10) / 1000;
    if (fraction !== value) onSave(fraction);
  };
  return <label className="template-margin" style={{ display: 'flex', alignItems: 'center', gap: 4, flexWrap: 'wrap' }}>
    <span>{label}</span>
    <Input type="number" min={0} max={50} step={1} inputMode="decimal" aria-label={`${label} margin container ${number}`} value={draft} style={{ width: 64 }}
      aria-invalid={problem !== null || undefined}
      onChange={event => { setDraft(event.target.value); setProblem(null); }} onBlur={commit}
      onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
    <span aria-hidden>%</span>
    {problem && <span role="alert" className="template-margin-problem" style={{ color: 'var(--danger-700)', width: '100%' }}>{problem}</span>}
  </label>;
}

function CleanupGroup({ field, number }: { field: CleanupField; number: number }) {
  const value = field.value ?? ALL_ON;
  const margins = Object.fromEntries(SIDES.map(({ side }) => [side, marginOf(value, side)])) as Record<Side, number>;
  const send = (patch: Partial<CleanupPreset>) => field.onChange({ rollers: value.rollers, set_extension: value.set_extension, margins: marginsSaved(margins), ...patch });
  return <fieldset className="template-cleanup" aria-label={`Clean-up container ${number}`} style={{ border: 0, padding: 0, margin: 0, display: 'flex', flexDirection: 'column', gap: 6 }}>
    <legend className="template-control-label">Clean-up</legend>
    {field.unchanged !== undefined && (field.unchanged
      ? <span className="template-cleanup-state">Unchanged</span>
      : <span className="template-cleanup-state">Own values · <button type="button" className="set-line-original" onClick={field.onUseOriginal}>Unchanged</button></span>)}
    <Switch label="Remove rollers" checked={value.rollers} onChange={on => send({ rollers: on })} />
    <Switch label="Replace what is outside the set" checked={value.set_extension} onChange={on => send({ set_extension: on })} />
    <span className="template-control-label">Frame beyond the edge</span>
    <div className="template-margins" style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
      {SIDES.map(({ side, label }) => <MarginField key={side} label={label} value={margins[side]} number={number}
        onSave={fraction => send({ margins: marginsSaved({ ...margins, [side]: fraction }) })} />)}
    </div>
  </fieldset>;
}

/**
 * CR22 (book 11 "Instant actions, one standard" decision 3, "the template editor's saves"; `master_plan_corrections.md`
 * §5 IA1, IA2, IA5 (a) by answer, IA12): a write on the template's lane `template:<id>`. `predict` shows it at the tap
 * over the stored part (the template, or its sets); the lane sends one write at a time with its request id; the answer
 * becomes the stored part (the later pending writes still shown over it); a refusal shows the alert, drops the write and
 * reads the part again. A newer write with the same `key` (one card's presets, one label, one order) replaces an older
 * one not yet sent.
 */
export type WriteOptions<T> = { key?: string; predict?: (stored: T) => T };
type Write<T> = WriteOptions<T> & { send: (requestId: string) => Promise<T>; done: (answer: T | null) => void };
type TemplateWrite = ({ part: 'template' } & Write<Template>) | ({ part: 'rules' } & Write<Rule[]>);

/** The refusal's words (a `ServiceError`, an `Error`, or a bare `{message}`). */
function failureText(cause: unknown): string {
  const message = (cause as { message?: unknown } | null)?.message;
  return typeof message === 'string' ? message : String(cause);
}

/** `stored` with the pending writes of `part` predicted over it, in the order made. */
function shownPart<T>(stored: T | null, pending: readonly Pending<TemplateWrite>[], part: TemplateWrite['part']): T | null {
  if (stored === null) return null;
  return pending.reduce<T>((shown, entry) => {
    const write = entry.action as WriteOptions<T> & { part: string };
    return write.part === part && write.predict ? write.predict(shown) : shown;
  }, stored);
}

/** Each container's number in `ids`' order (the Original's final or shooting order). */
function reordered(template: Template, ids: number[], order: Order): Template {
  const position = new Map(ids.map((id, index) => [id, index + 1]));
  const key = order === 'shooting' ? 'shoot_no' : 'final_no';
  return { ...template, containers: template.containers.map(c => ({ ...c, [key]: position.get(c.id) ?? c[key] })) };
}
const withContainer = (template: Template, id: number, patch: (container: Container) => Container): Template =>
  ({ ...template, containers: template.containers.map(c => (c.id === id ? patch(c) : c)) });
/** A set's shots with `patch` applied to the shot of container `containerId` (`ruleId` null: in every set). */
const withShot = (rules: Rule[], ruleId: number | null, containerId: number, patch: (shot: RuleShot) => RuleShot): Rule[] =>
  rules.map(r => (ruleId !== null && r.id !== ruleId ? r : { ...r, shots: r.shots.map(shot => (shot.container.id === containerId ? patch(shot) : shot)) }));
const samePresets = (a: Presets, b: Presets) => a.split === b.split && (a.shape ?? null) === (b.shape ?? null) && a.zoom === b.zoom
  && a.frame_position.x === b.frame_position.x && a.frame_position.y === b.frame_position.y;
const textOrNull = (text: string) => (text.trim() === '' ? null : text);
/** "Add without a photo" shown at the tap (CR30, QC5): a new last container with the default presets, until the answer. */
let provisional = 0;
const withNewContainer = (template: Template): Template => {
  const next = template.containers.length + 1;
  provisional -= 1;
  return { ...template, containers: [...template.containers, {
    id: provisional, final_no: next, shoot_no: next, example_file: null, example_path: null, name: null, description: null,
    presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } },
  }] };
};

/** One item type in two spellings (the service's `type_key`: trimmed, lower case) names one template. */
const sameType = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/**
 * CR30 (QC2, QC7; review r1 B1): a template write's answer is kept under its own item type (`type`: the answer's, or the
 * deleted template's), never under the type picked when the answer arrives; the picked spelling of that same type is kept
 * too. Every kept session template view is stale. True when `type` is still the picked one (the editor may show it).
 */
function keepTemplate(type: string, answer: Template | null, picked: string): boolean {
  writeAnswer(qk.template(type), answer);
  const shown = sameType(picked, type);
  if (shown && picked !== type) writeAnswer(qk.template(picked), answer);
  templateWritten();
  return shown;
}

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
  own, onUseOriginal, comparison, onCompare, onUncompare, look, cleanup }:
  { container: Container; order: Order; onPresets: (presets: Presets) => void;
    onLabel: (name: string, description: string) => void; onReplace: () => void; onRemove: () => void;
    mark?: Mark; typeInRule?: boolean; onBringBack?: () => void; own?: OwnInSet; onUseOriginal?: () => void;
    comparison?: Comparison; onCompare?: () => void; onUncompare?: () => void; look?: LookField; cleanup?: CleanupField }) {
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
        onPresets={onPresets} onReplace={onReplace} onPosition={cancelZoom} comparison={comparison} onUncompare={onUncompare} look={look} cleanup={cleanup} />}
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

function TemplateCardBody({ container, order, title, zoom, setZoom, replaceable, onPresets, onReplace, onPosition, comparison, onUncompare, look, cleanup }:
  { container: Container; order: Order; title: string; zoom: number; setZoom: (zoom: number) => void; replaceable: boolean;
    onPresets: (presets: Presets) => void; onReplace: () => void; onPosition: () => void;
    comparison?: Comparison; onUncompare?: () => void; look?: LookField; cleanup?: CleanupField }) {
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
      {look && <>
        <span className="template-control-label" aria-hidden>Look</span>
        <ChoiceSelect className="template-shape-select" aria-label={`Look container ${container.final_no}`} value={look.value} choices={look.choices}
          onValueChange={look.onChange} />
      </>}
    </div>
    {cleanup && <CleanupGroup field={cleanup} number={container.final_no} />}
  </>;
}

/** Templates are local database settings; each editor action commits its own change. */
export function TemplatesSection({ active = true }: { active?: boolean }) {
  const [itemType, setItemType] = useState('');
  // CR30 (QC2): the template list is the window's kept answer (shared with the Compare picker and Dimensions).
  const listRead = useWindowQuery({ ...reads.templates(), enabled: active });
  const summaries: TemplateSummary[] = useMemo(() => listRead.data ?? [], [listRead.data]);
  const [storedTemplate, setTemplate] = useState<Template | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [order, setOrder] = useState<Order>('final');
  const [deleteOpen, setDeleteOpen] = useState(false);
  // CR9 RE3, CR10 RE5: the template's sets (code: rules; `null` until read), whether reading them failed, the open set
  // (`null` = the Original).
  const [storedRules, setStoredRules] = useState<Rule[] | null>(null);
  const [rulesFailed, setRulesFailed] = useState(false);
  const [selectedRule, setSelectedRule] = useState<number | null>(null);
  // CR11 CP5: the template's comparisons (a failed read = none, no alert) and the card whose Compare picker is open.
  const [comparisons, setComparisons] = useState<Comparison[]>([]);
  const [comparing, setComparing] = useState<{ ruleId: number | null; containerId: number } | null>(null);
  const shopTypes = useItemTypes(active);
  // NE11 Task 7: the looks a shot can name (Settings › Looks).
  const looksRead = useWindowQuery({ ...reads.looks(), enabled: active });
  const lookChoices: Choice[] = useMemo(() => (looksRead.data ?? []).map(look => ({ value: String(look.id), label: look.name })), [looksRead.data]);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  // CR22: the template's lane and the writes on it (shown over the stored parts).
  const [pending, setPending] = useState<readonly Pending<TemplateWrite>[]>([]);
  const laneRef = useRef<Lane<TemplateWrite> | null>(null);
  const itemTypeRef = useRef(itemType);
  itemTypeRef.current = itemType;
  const template = useMemo(() => shownPart<Template>(storedTemplate, pending, 'template'), [storedTemplate, pending]);
  // CR30 (QC5): the editor's shown template (stored + pending) is in the client for every part that shows it.
  useEffect(() => { if (template) publishShown(`template:${template.id}`, template); }, [template]);
  /** QC7: a write's answered template is kept under `type` (its own) and shown only while `type` is the picked one. */
  const storeTemplate = (type: string, next: Template | null) => {
    if (keepTemplate(type, next, itemTypeRef.current)) setTemplate(next);
  };
  /** A read of the type's template again (a refusal; a failed write), fresh. */
  const readTemplateAgain = (type: string) => freshRead(reads.template(type));
  const rules = useMemo(() => shownPart<Rule[]>(storedRules, pending, 'rules'), [storedRules, pending]);
  const templateId = storedTemplate?.id;
  useEffect(() => {
    setPending([]);
    if (templateId === undefined) { laneRef.current = null; return; }
    let alive = true;
    const lane: Lane<TemplateWrite> = new Lane<TemplateWrite>(`template:${templateId}`, {
      send: async (write, requestId) => {
        if (write.part === 'template') {
          const answer = await write.send(requestId);
          const shown = keepTemplate(answer.item_type, answer, itemTypeRef.current);
          if (alive && shown) { setTemplate(answer); setError(null); }
          write.done(answer);
        } else {
          const answer = await write.send(requestId);
          writeAnswer(qk.rules(templateId), answer);
          templateWritten();
          if (alive) { setStoredRules(answer); setError(null); }
          write.done(answer);
        }
        return ANSWERED_WITHOUT_REV;
      },
      changed: next => { if (alive) setPending(next); },
      // IA5 (a) by answer: the answered write leaves; its answer is already the stored part.
      answered: entry => lane.settle(list => list.filter(other => other.request_id !== entry.request_id)),
      // IA5 (b): the alert, the write dropped, the part read again (as before CR22).
      refused: (entry, cause, list) => {
        entry.action.done(null);
        if (alive) {
          setError(failureText(cause));
          if (entry.action.part === 'template') {
            const type = itemTypeRef.current;
            if (type.trim()) void readTemplateAgain(type).then(found => { if (alive) setTemplate(found); }).catch(() => undefined);
          } else {
            void freshRead(reads.rules(templateId)).then(found => { if (alive) setStoredRules(found); }).catch(() => undefined);
          }
        }
        return list.filter(other => other.request_id !== entry.request_id);
      },
    });
    laneRef.current = lane;
    const unregister = registerLane(lane);
    return () => {
      alive = false;
      unregister();
      if (laneRef.current === lane) laneRef.current = null;
    };
  }, [templateId]);
  /** Puts a write on the template's lane (IA12: an unsent one with the same key is replaced); resolves with its answer. */
  const write = <T,>(part: TemplateWrite['part'], send: (requestId: string) => Promise<T>, options: WriteOptions<T> = {}): Promise<T | null> =>
    new Promise(resolve => {
      const lane = laneRef.current;
      if (!lane) { resolve(null); return; }
      if (options.key !== undefined) {
        lane.pending.filter(entry => !entry.sent && entry.action.key === options.key).forEach(entry => {
          if (lane.withdraw(entry.request_id)) entry.action.done(null);
        });
      }
      lane.add({ part, key: options.key, predict: options.predict, send, done: resolve } as unknown as TemplateWrite);
    });

  useEffect(() => { if (listRead.error) setError(String(listRead.error)); }, [listRead.error]);
  // CR30 (QC2): the type's template, kept per item type (this editor's writes keep it current).
  useEffect(() => {
    let live = true;
    if (!active || itemType.trim() === '') { setTemplate(null); return; }
    void keptOrRead(reads.template(itemType)).then(found => { if (live) setTemplate(found); }).catch(e => { if (live) setError(String(e)); });
    return () => { live = false; };
  }, [active, itemType]);
  // A rule's shots follow the type's template, so the rules are read again whenever the stored one changes.
  useEffect(() => {
    let live = true;
    if (!storedTemplate) { setStoredRules(null); setRulesFailed(false); setSelectedRule(null); return; }
    void freshRead(reads.rules(storedTemplate.id))
      .then(found => { if (live) { setStoredRules(found); setRulesFailed(false); } })
      .catch(() => { if (live) { setStoredRules(null); setRulesFailed(true); } });
    return () => { live = false; };
  }, [storedTemplate]);
  useEffect(() => { setSelectedRule(null); }, [template?.id]);
  useEffect(() => {
    let live = true;
    setComparisons([]);
    if (template?.id === undefined) return;
    void keptOrRead(reads.comparisons(template.id)).then(found => { if (live) setComparisons(found); }).catch(() => { if (live) setComparisons([]); });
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
  /** QC7: a write changed the list (a container count, a new or deleted template): read it again where shown. */
  const refreshList = () => { void writeChanged(qk.templates()); };
  const failure = async (cause: unknown) => {
    setError(cause instanceof Error ? cause.message : String(cause));
    const type = itemType;
    if (type.trim()) {
      // Shown only while that type is still the picked one (review r1 B1).
      try { const found = await readTemplateAgain(type); if (sameType(itemTypeRef.current, type)) setTemplate(found); } catch { /* keep the visible failure */ }
    }
  };
  /** CR22: a write of the template on its lane (shown at once when it has a prediction). */
  const change = async (op: (requestId: string) => Promise<Template>, options?: WriteOptions<Template>) => {
    await write<Template>('template', op, options);
  };
  /** CR22: a write of the template's sets on its lane; resolves with the sets it answered (`null`: refused). */
  const ruleChange = async (op: (requestId: string) => Promise<Rule[]>, options?: WriteOptions<Rule[]>): Promise<Rule[] | null> => {
    const next = await write<Rule[]>('rules', op, options);
    if (next) setSelectedRule(current => (current !== null && !next.some(r => r.id === current) ? null : current));
    return next;
  };
  /** A set's shot changed: left out, brought back, or its presets (CR22: shown at once with its mark). */
  const predictShotSet = (ruleId: number, containerId: number, leftOut: boolean, presets: Presets) => (stored: Rule[]) =>
    withShot(stored, ruleId, containerId, shot => {
      const original = template?.containers.find(c => c.id === containerId);
      const own = shot.own_name !== null || shot.own_description !== null || shot.own_example;
      const mark = leftOut ? 'left_out' : original && samePresets(original.presets, presets) && !own ? 'template' : 'changed';
      return { ...shot, mark, container: { ...shot.container, presets: { ...presets } } };
    });
  const compareChange = async (op: () => Promise<Comparison[]>) => {
    try {
      const next = await op();
      if (template) writeAnswer(qk.comparisons(template.id), next);
      setComparisons(next);
      setError(null);
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  /** The card's comparison in the open set, and its Compare / × handlers. */
  const compareProps = (containerId: number) => ({
    comparison: comparisons.find(c => (c.rule_id ?? null) === selectedRule && c.container_id === containerId),
    onCompare: () => setComparing({ ruleId: selectedRule, containerId }),
    onUncompare: () => { if (template) void compareChange(() => templateComparisonRemove(template.id, selectedRule, containerId)); },
  });
  const create = async () => {
    try { const made = await createTemplate(itemType); storeTemplate(made.item_type, made); setError(null); refreshList(); } catch (cause) { await failure(cause); }
  };
  const addPhotos = async () => {
    if (!template) return;
    try {
      const paths = await pickExampleFiles();
      let latest: Template | null = null;
      for (const path of paths) latest = await addContainer(template.id, path);
      if (latest) { storeTemplate(latest.item_type, latest); refreshList(); setError(null); }
    } catch (cause) { await failure(cause); }
  };
  const dragEnd = (event: DragEndEvent) => {
    if (!template || !event.over) return;
    if (rule) {
      // CR10 RE6: any shown card moves (every shown id is sent, left-out ones where they are); the service keeps the set
      // following the Original when only added shots moved among the Original's shots in their order.
      const ids = moved(shownIds, Number(event.active.id), Number(event.over.id));
      const shooting = order === 'shooting';
      if (ids) {
        const position = new Map(ids.map((id, index) => [id, index + 1]));
        void ruleChange(id => templateRuleShotsOrderSet(rule.id, shooting, ids, id), {
          key: `set-order:${rule.id}:${order}`,
          predict: stored => stored.map(r => (r.id !== rule.id ? r : {
            ...r,
            shots: r.shots.map(shot => ({ ...shot, [shooting ? 'shoot_index' : 'final_index']: position.get(shot.container.id) ?? (shooting ? shot.shoot_index : shot.final_index) })),
          })),
        });
      }
      return;
    }
    const ids = moved(ordered.map(c => c.id), Number(event.active.id), Number(event.over.id));
    if (!ids) return;
    // Shown at once; the stored template replaces it when the write is answered.
    const templateId = template.id;
    void change(id => order === 'shooting' ? setShootingOrder(templateId, ids, id) : reorderContainers(templateId, ids, id),
      { key: `order:${order}`, predict: stored => reordered(stored, ids, order) });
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
  /**
   * NE11 Task 7 (10K ND15): a set's type shot: "Unchanged" (the Original's look) or its own look. The rules carry the
   * shot's effective look, so a look equal to the Original's reads as Unchanged.
   */
  const ruleLook = (ruleId: number, container: Container, original: Container | undefined): LookField => {
    const base = original?.presets.look ?? null;
    const effective = container.presets.look ?? null;
    return {
      value: effective === base ? UNCHANGED : effective === null ? '' : String(effective),
      choices: [{ value: UNCHANGED, label: 'Unchanged' }, { value: '', label: MAIN_LOOK }, ...lookChoices],
      onChange: value => {
        const inherit = value === UNCHANGED;
        const look = inherit ? null : lookOf(value);
        void ruleChange(id => setRuleShotLook(ruleId, container.id, inherit, look, id), {
          key: `rule-look:${ruleId}:${container.id}`,
          predict: stored => withShot(stored, ruleId, container.id, shot => ({ ...shot, container: { ...shot.container, presets: { ...shot.container.presets, look: (inherit ? base : look) ?? undefined } } })),
        });
      },
    };
  };
  /** SC8 Task 6: a set's type shot: "Unchanged" (the Original's clean-up) or its own values. */
  const ruleCleanup = (ruleId: number, container: Container, original: Container | undefined): CleanupField => {
    const base = original?.presets.cleanup ?? null;
    const own = (inherit: boolean, next: CleanupPreset | null) => void ruleChange(id => setRuleShotCleanup(ruleId, container.id, inherit, next, id), {
      key: `rule-cleanup:${ruleId}:${container.id}`,
      predict: stored => withShot(stored, ruleId, container.id, shot => ({ ...shot, container: { ...shot.container, presets: { ...shot.container.presets, cleanup: inherit ? (base ?? undefined) : next ? shownCleanup(next) : undefined } } })),
    });
    return {
      value: container.presets.cleanup ?? null,
      unchanged: sameCleanup(container.presets.cleanup, base),
      onChange: next => own(false, next),
      onUseOriginal: () => own(true, null),
    };
  };
  const ruleCard = (ruleId: number, shot: RuleShot) => {
    const container = shot.container;
    if (shot.mark === 'added') {
      return <TemplateCard key={container.id} container={container} order={order} mark="added" {...compareProps(container.id)}
        onPresets={presets => void ruleChange(id => templateRuleShotPresetsSet(container.id, presets, id), {
          key: `shot-presets:${container.id}`,
          predict: stored => withShot(stored, null, container.id, shot => ({ ...shot, container: { ...shot.container, presets: { ...presets } } })),
        })}
        onLabel={(name, description) => void ruleChange(id => templateRuleShotLabelSet(container.id, name, description, id), {
          key: `shot-label:${container.id}`,
          predict: stored => withShot(stored, null, container.id, shot => ({ ...shot, container: { ...shot.container, name: textOrNull(name), description: textOrNull(description) } })),
        })}
        onReplace={() => void replaceRuleExample(container.id)} onRemove={() => void ruleChange(() => templateRuleShotRemove(container.id))}
        look={{
          value: container.presets.look != null ? String(container.presets.look) : '',
          choices: [{ value: '', label: MAIN_LOOK }, ...lookChoices],
          onChange: value => void ruleChange(id => setAddedShotLook(container.id, lookOf(value), id), {
            key: `shot-look:${container.id}`,
            predict: stored => withShot(stored, null, container.id, shot => ({ ...shot, container: { ...shot.container, presets: { ...shot.container.presets, look: lookOf(value) ?? undefined } } })),
          }),
        }}
        cleanup={{
          value: container.presets.cleanup ?? null,
          onChange: next => void ruleChange(id => setAddedShotCleanup(container.id, next, id), {
            key: `shot-cleanup:${container.id}`,
            predict: stored => withShot(stored, null, container.id, shot => ({ ...shot, container: { ...shot.container, presets: { ...shot.container.presets, cleanup: shownCleanup(next) } } })),
          }),
        }} />;
    }
    const set = (left_out: boolean, presets: Presets) => void ruleChange(id => templateRuleShotSet(ruleId, container.id, { left_out, ...presets }, id),
      { key: `shot:${ruleId}:${container.id}`, predict: predictShotSet(ruleId, container.id, left_out, presets) });
    const original = template?.containers.find(c => c.id === container.id);
    const own: OwnInSet = {
      name: shot.own_name, description: shot.own_description, example: shot.own_example,
      originalName: original?.name ?? `Container ${original?.final_no ?? container.final_no}`, originalDescription: original?.description ?? null,
    };
    return <TemplateCard key={container.id} container={container} order={order} typeInRule own={own} {...compareProps(container.id)}
      mark={shot.mark === 'changed' || shot.mark === 'left_out' ? shot.mark : undefined}
      onPresets={presets => set(false, presets)}
      onLabel={(name, description) => void ruleChange(id => templateRuleTypeLabelSet(ruleId, container.id, name, description, id), {
        key: `type-label:${ruleId}:${container.id}`,
        predict: stored => withShot(stored, ruleId, container.id, shot => ({ ...shot, own_name: textOrNull(name), own_description: textOrNull(description) })),
      })}
      onReplace={() => void replaceTypeExample(ruleId, container.id)}
      onUseOriginal={() => void ruleChange(id => templateRuleTypeExampleReset(ruleId, container.id, id), {
        predict: stored => withShot(stored, ruleId, container.id, shot => ({
          ...shot, own_example: false,
          container: { ...shot.container, example_file: original?.example_file ?? shot.container.example_file, example_path: original?.example_path ?? shot.container.example_path },
        })),
      })}
      onRemove={() => set(true, container.presets)} onBringBack={() => set(false, container.presets)}
      look={ruleLook(ruleId, container, original)} cleanup={ruleCleanup(ruleId, container, original)} />;
  };
  const remove = (container: Container) => { void change(() => removeContainer(container.id).then(t => { refreshList(); return t; })); };
  const deleteCurrent = async () => {
    if (!template) return;
    const type = template.item_type;
    try { await deleteTemplate(template.id); storeTemplate(type, null); setError(null); refreshList(); } catch (cause) { await failure(cause); }
  };

  return <div className="templates-editor">
    <h2>Shooting templates</h2>
    <p className="health-detail">Choose an item type to see or make its template. Types that already have one show how many containers it has.</p>
    <ItemTypePicker id="template-item-type" value={itemType} onChange={setItemType} types={choices} failed={shopTypes.failed} hints={hints} />
    {error && <p role="alert">{error}</p>}
    {itemType.trim() && !template && <Button type="button" onClick={() => void create()}>Create template</Button>}
    {template && <>
      <SetBar templateId={template.id} itemType={template.item_type} sets={rules} failed={rulesFailed}
        open={selectedRule} onOpen={setSelectedRule} change={ruleChange} />
      <div className="template-toolbar">
        <div className="template-order-switch" role="group" aria-label="Order">
          <button type="button" aria-pressed={order === 'final'} onClick={() => setOrder('final')}>Final order</button>
          <button type="button" aria-pressed={order === 'shooting'} onClick={() => setOrder('shooting')}>Shooting order</button>
        </div>
        {rule && (order === 'shooting' ? rule.own_shooting : rule.own_final) && <>
          <span className="template-own-order">Own order</span>
          <Button type="button" variant="outline" size="sm" onClick={() => void ruleChange(id => templateRuleOrderReset(rule.id, order === 'shooting', id))}>Use the Original's order</Button>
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
              onPresets={presets => void change(id => setPresets(container.id, presets, id), {
                key: `presets:${container.id}`,
                predict: stored => withContainer(stored, container.id, c => ({ ...c, presets: { ...presets } })),
              })}
              onLabel={(name, description) => void change(id => setLabel(container.id, name, description, id), {
                key: `label:${container.id}`,
                predict: stored => withContainer(stored, container.id, c => ({ ...c, name: textOrNull(name), description: textOrNull(description) })),
              })}
              onReplace={() => void replace(container)} onRemove={() => remove(container)}
              look={{
                value: container.presets.look != null ? String(container.presets.look) : '',
                choices: [{ value: '', label: MAIN_LOOK }, ...lookChoices],
                onChange: value => void change(id => setShotLook(container.id, lookOf(value), id), {
                  key: `look:${container.id}`,
                  predict: stored => withContainer(stored, container.id, c => ({ ...c, presets: { ...c.presets, look: lookOf(value) ?? undefined } })),
                }),
              }}
              cleanup={{
                value: container.presets.cleanup ?? null,
                onChange: next => void change(id => setShotCleanup(container.id, next, id), {
                  key: `cleanup:${container.id}`,
                  predict: stored => withContainer(stored, container.id, c => ({ ...c, presets: { ...c.presets, cleanup: shownCleanup(next) } })),
                }),
              }} />)}
            <div className="template-add-tile">
              <button type="button" className="template-add-main" onClick={() => void addPhotos()}>
                <Plus aria-hidden /><span>Add container</span><small>Choose one or more example photos</small>
              </button>
              <button type="button" className="template-add-empty"
                onClick={() => void change(() => addContainer(template.id, null).then(t => { refreshList(); return t; }), { predict: withNewContainer })}>Add without a photo</button>
            </div>
            </>}
          </div>
        </SortableContext>
      </DndContext>
    </>}
    {template && <ComparePicker open={comparing !== null} itemType={template.item_type} ruleId={comparing?.ruleId ?? null} containerId={comparing?.containerId ?? 0}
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
