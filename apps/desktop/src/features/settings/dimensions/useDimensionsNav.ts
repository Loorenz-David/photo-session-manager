import { useMemo } from 'react';
import type { Level2, Level2Item } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { shotLabel } from '../ShotPicker';

/** Where Dimensions is (SH.1): the item type, the sub-page and, on Views, the view. */
export type DimensionsParams = { itemType: string; subPage: 'measurements' | 'views'; viewId: number | null };

/** A move inside Dimensions asked from the drawer; `newView` asks the views page for its New view form. */
export type DimensionsMove = Partial<DimensionsParams> & { newView?: boolean };

export type DimensionsNavParams = DimensionsParams & {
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
 * view of the type's guide ("Shot n · shot name") and "+ New view". The guide and its shots are read again at each
 * choice of a type (they follow the template); the page's own writes keep the kept guide current, so the count and
 * the rows follow them. Nothing is read while `enabled` is false (another category is shown).
 */
export function useDimensionsNav(params: DimensionsNavParams, enabled: boolean): DimensionsNav {
  const { subPage, viewId, go, onBack } = params;
  const list = useWindowQuery({ ...reads.templates(), enabled });
  const types = useMemo(() => (list.data ?? []).map(summary => summary.item_type), [list.data]);
  const itemType = types.includes(params.itemType) ? params.itemType : types[0] ?? '';
  const typed = enabled && itemType !== '';
  const guide = useWindowQuery({ ...reads.dimensionGuide(itemType), enabled: typed, staleTime: 0 }).data;
  const groups = useWindowQuery({ ...reads.dimensionShots(itemType), enabled: typed, staleTime: 0 }).data;

  const detail = useMemo<Level2>(() => {
    const shots = (groups ?? []).flatMap(group => group.shots);
    const shotOf = (containerId: number | null) => {
      const shot = containerId === null ? undefined : shots.find(candidate => candidate.container_id === containerId);
      return shot ? shotLabel(shot) : 'No shot';
    };
    const items: Level2Item[] = [{
      kind: 'link', id: 'measurements', label: 'Measurements', count: itemType === '' ? undefined : guide?.dimensions.length,
      active: subPage === 'measurements', onSelect: () => go({ subPage: 'measurements', viewId: null }),
    }];
    if (itemType !== '') {
      items.push({ kind: 'group', label: 'Views' });
      for (const view of guide?.views ?? []) {
        items.push({
          kind: 'rich', id: `view-${view.id}`, name: view.name, sub: shotOf(view.container_id),
          active: subPage === 'views' && viewId === view.id, onSelect: () => go({ subPage: 'views', viewId: view.id }),
        });
      }
      items.push({ kind: 'add', label: '+ New view', onSelect: () => go({ subPage: 'views', viewId: null, newView: true }) });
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
  }, [go, groups, guide, itemType, onBack, subPage, types, viewId]);

  return { detail, itemType, ready: list.data !== undefined };
}
