import { useMemo } from 'react';
import type { Level2, Level2Item } from '@/components/settings-kit';
import { freshRead, reads, useWindowQuery } from '@/lib/query';
import { openSettingsSection } from '../SettingsNav';
import { SIZE_TO_CONFIRM, shotLabel } from './words';

/** Where Dimensions is (SH.1): the item type, the sub-page and, on Views, the view. */
export type DimensionsParams = { itemType: string; subPage: 'measurements' | 'views'; viewId: number | null };

/** A move inside Dimensions asked from the drawer; `newView` asks the views page for its New view form. */
export type DimensionsMove = Partial<DimensionsParams> & { newView?: boolean };

/** A view another page asks Settings to open on (DS10): its item type and the set it belongs to (`null`: the Original). */
export type ViewPlace = { itemType: string; viewId: number; setId: number | null };
let requestedView: ViewPlace | null = null;

/** The view asked for before Settings › Dimensions opened, taken once (as `takeRequestedSection`). */
export function takeRequestedView(): ViewPlace | null {
  const place = requestedView;
  requestedView = null;
  return place;
}

/**
 * The set `viewId` belongs to, `null` for a view of the Original. A set's own view exists in that set only (its ids are
 * never an Original's), and a session shows it because that set is in use.
 */
async function setOfView(itemType: string, viewId: number): Promise<number | null> {
  const has = (guide: { views: { id: number }[] }) => guide.views.some(view => view.id === viewId);
  if (has(await freshRead(reads.dimensionGuide(itemType)))) return null;
  const template = (await freshRead(reads.templates())).find(summary => summary.item_type === itemType);
  if (!template) return null;
  for (const set of await freshRead(reads.rules(template.id))) {
    if (has((await freshRead(reads.dimensionSet(itemType, set.id))).guide)) return set.id;
  }
  return null;
}

/** DS10 (08D §32 point 3): Settings › Views on one view of an item type, in its set when it is a set's own. */
export async function openViewInSettings(itemType: string, viewId: number): Promise<void> {
  // A read that fails still opens the view's item type; the page says itself what it cannot read.
  const setId = await setOfView(itemType, viewId).catch(() => null);
  requestedView = { itemType, viewId, setId };
  openSettingsSection('dimensions');
}

export type DimensionsNavParams = DimensionsParams & {
  /** The set the Dimensions pages edit (`null`, or absent: the Original): the Views rows are its views. */
  setId?: number | null;
  /** The drawer asks for another item type, sub-page or view. */
  go: (move: DimensionsMove) => void;
  /** "‹ Settings": back to Level 1. */
  onBack: () => void;
};

export type DimensionsNav = {
  /** Dimensions' Level 2 (SH.6). */
  detail: Level2;
  /** The item type shown: the chosen one, else the first type with a template; empty when no type has one. */
  itemType: string;
  /** The template list is read: the page slot can show a page (or that a template is needed first). */
  ready: boolean;
};

/**
 * Dimensions' Level 2 (book 08E VA-D5; master_plan_settings.md §5 SH.3, SH.6): the item type scope (the types with a
 * shooting template, in the template list's order), Measurements with its count, then the Views group: one row per
 * view of the guide being edited (the Original, or the chosen set's: GS.2), each with its shot ("Shot n · shot name"),
 * "Detail of <view>" for a detail view or "No shot" (DS2: an exported view whose size is not confirmed adds
 * "Size to confirm", book 08D §32B), then "+ New view" (the Views page's dialog; the view shown stays
 * behind it). The guide and its shots are read again at each choice of a type (they follow the template); the pages'
 * own writes keep the kept guide current, so the count and the rows follow them. Nothing is read while `enabled` is
 * false (another category is shown).
 */
export function useDimensionsNav(params: DimensionsNavParams, enabled: boolean): DimensionsNav {
  const { subPage, viewId, go, onBack } = params;
  const setId = params.setId ?? null;
  const list = useWindowQuery({ ...reads.templates(), enabled });
  const types = useMemo(() => (list.data ?? []).map(summary => summary.item_type), [list.data]);
  const itemType = types.includes(params.itemType) ? params.itemType : types[0] ?? '';
  const typed = enabled && itemType !== '';
  const original = useWindowQuery({ ...reads.dimensionGuide(itemType), enabled: typed, staleTime: 0 }).data;
  const ofSet = useWindowQuery({ ...reads.dimensionSet(itemType, setId ?? 0), enabled: typed && setId !== null, staleTime: 0 }).data;
  const guide = setId === null ? original : ofSet?.guide;
  const groups = useWindowQuery({ ...reads.dimensionShots(itemType), enabled: typed, staleTime: 0 }).data;
  // DS2 (book 08D §32 point 3, §32B point 2): which views can be sized; the Views page's changes read it again.
  const drawnAt = useWindowQuery({ ...reads.dimensionDrawnAt(itemType, setId), enabled: typed, staleTime: 0 }).data;

  const detail = useMemo<Level2>(() => {
    const views = guide?.views ?? [];
    const subOf = (view: (typeof views)[number]) => {
      const root = view.detail_of === null ? undefined : views.find(candidate => candidate.id === view.detail_of);
      if (root) return `Detail of ${root.name}`;
      // A set's own numbering first (a set can replace a shot's photo and name).
      const ordered = [...(groups ?? []).filter(group => group.set_id === setId), ...(groups ?? []).filter(group => group.set_id !== setId)];
      const shot = view.container_id === null ? undefined : ordered.flatMap(group => group.shots).find(candidate => candidate.container_id === view.container_id);
      if (!shot) return 'No shot';
      // An exported view (on a shot, not a detail) that cannot be sized yet is marked; a detail view never is (§32B 5).
      const unsized = view.detail_of === null && drawnAt?.some(entry => entry.view_id === view.id && !entry.sizable) === true;
      return unsized ? `${shotLabel(shot)} · ${SIZE_TO_CONFIRM}` : shotLabel(shot);
    };
    const items: Level2Item[] = [{
      kind: 'link', id: 'measurements', label: 'Measurements', count: itemType === '' ? undefined : original?.dimensions.length,
      active: subPage === 'measurements', onSelect: () => go({ subPage: 'measurements', viewId: null }),
    }];
    if (itemType !== '') {
      items.push({ kind: 'group', label: 'Views' });
      for (const view of views) {
        items.push({
          kind: 'rich', id: `view-${view.id}`, name: view.name, sub: subOf(view),
          active: subPage === 'views' && viewId === view.id, onSelect: () => go({ subPage: 'views', viewId: view.id }),
        });
      }
      items.push({ kind: 'add', label: '+ New view', onSelect: () => go({ subPage: 'views', newView: true }) });
    }
    return {
      title: 'Dimensions',
      onBack,
      scope: itemType === '' ? undefined : {
        label: 'Item type', value: itemType, options: types.map(type => ({ value: type, label: type })),
        onChange: type => { if (type !== itemType) go({ itemType: type, viewId: null }); },
      },
      items,
    };
  }, [drawnAt, go, groups, guide, itemType, onBack, original, setId, subPage, types, viewId]);

  return { detail, itemType, ready: list.data !== undefined };
}
