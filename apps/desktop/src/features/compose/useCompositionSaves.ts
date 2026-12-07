import { useMemo, useRef, useSyncExternalStore } from 'react';
import { toast } from 'sonner';
import type { Composition, CompositionValues, Frame } from '@/services/compositions';
import type { FramingEnds } from '@/features/workspace/useWorkspaceState';

/**
 * CR22 (book 11 "Instant actions, one standard" decision 3; §5 IA1, IA2, IA5, IA12): the editor's saves on the session's
 * lane. Each save shows at once (the workspace folds it over its stored view, so the strip tile and the stage follow);
 * the lane sends one at a time in the order made; a newer save of a photo replaces an older one not yet sent (IA12; the
 * one in flight stays); each answer's row becomes the stored one (IA5 (a)). A refusal tells the photographer ("Not
 * saved: …") and hands the stored composition back so the editor snaps to it (machine rule 16). The editor hears an
 * answer (`onSettled`) only when it is the photo's newest save, so it never jumps back to an older framing.
 */
export type FramingLane = {
  /** A photo's framing on the lane (`frame` of `useWorkspaceState`); `madeOn` (CR25 FM7): the frame it was made on. */
  frame: (photoId: number, values: CompositionValues, ends: FramingEnds, madeOn: Frame | null) => void;
  /** CR16 QF8: a stand-in's framing (`save` answers the stored row as the stand-in takes it). */
  frameQuick: (photoId: number, exposureId: number, values: CompositionValues, save: () => Promise<Composition>, ends: FramingEnds) => void;
};

type SavesOptions = {
  /** Where the saves go (the session's lane). */
  lane: FramingLane;
  /** Called with the backend's row after every successful save (a stand-in is patched, the photo's tile redraws). */
  onStored: (photoId: number, composition: Composition) => void;
  /**
   * Called only for the photo's newest save — its answer, or a refusal (with the last stored row) — so the editor
   * (machine rule 16) never hears an older answer while a newer save is on its way.
   */
  onSettled: (photoId: number, composition: Composition) => void;
  /** The last composition known to be stored for the photo (the workspace view's row). */
  storedOf: (photoId: number) => Composition | null;
  /** CR16 QF8: a save of the stand-in `photoId` goes to its exposure (answering the stored row); `null`: the photo's own. */
  quick?: (photoId: number, values: CompositionValues) => { exposureId: number; save: () => Promise<Composition> } | null;
};

/** The photos with a framing on its way, per session (the tiles' "saving" mark). */
const pendingBySession = new Map<number, ReadonlySet<number>>();
let pendingIds: ReadonlySet<number> = new Set<number>();
const listeners = new Set<() => void>();
/** The lane of `sessionId` holds framings of `photoIds` (`useWorkspaceState` calls it at each change of its lane). */
export function setPendingCompositions(sessionId: number, photoIds: readonly number[]) {
  const before = pendingBySession.get(sessionId) ?? new Set<number>();
  if (before.size === photoIds.length && photoIds.every(id => before.has(id))) return;
  if (photoIds.length === 0) pendingBySession.delete(sessionId);
  else pendingBySession.set(sessionId, new Set(photoIds));
  pendingIds = new Set([...pendingBySession.values()].flatMap(ids => [...ids]));
  listeners.forEach(listener => listener());
}
export function usePendingCompositions(): ReadonlySet<number> {
  return useSyncExternalStore(listener => { listeners.add(listener); return () => { listeners.delete(listener); }; }, () => pendingIds);
}

/**
 * Autosave on the session's lane, latest-wins per photo (P31 task 4, IA12). `madeOn` (CR25 FM7): the editor's frame the
 * values were made on (the core fits them to the photo's stored frame when it differs).
 */
export function useCompositionSaves(options: SavesOptions): (photoId: number, values: CompositionValues, madeOn?: Frame) => void {
  const latest = useRef(options);
  latest.current = options;
  return useMemo(() => {
    /** Each photo's newest save (only its end reaches the editor). */
    const tickets = new Map<number, number>();
    return (photoId: number, values: CompositionValues, madeOn?: Frame) => {
      const ticket = (tickets.get(photoId) ?? 0) + 1;
      tickets.set(photoId, ticket);
      const newest = () => tickets.get(photoId) === ticket;
      const ends: FramingEnds = {
        answered: composition => {
          latest.current.onStored(photoId, composition);
          if (newest()) latest.current.onSettled(photoId, composition);
        },
        refused: error => {
          toast.error(`Not saved: ${(error as Error)?.message ?? String(error)}`);
          const stored = latest.current.storedOf(photoId);
          if (newest() && stored) latest.current.onSettled(photoId, stored);
        },
      };
      const quick = latest.current.quick?.(photoId, values) ?? null;
      if (quick) latest.current.lane.frameQuick(photoId, quick.exposureId, values, quick.save, ends);
      else latest.current.lane.frame(photoId, values, ends, madeOn ?? null);
    };
  }, []);
}
