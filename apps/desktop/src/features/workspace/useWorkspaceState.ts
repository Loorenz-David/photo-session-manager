import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { toast } from 'sonner';
import { onWorkspaceEvents } from '@/services/events';
import { historyRedo, historyUndo as historyUndoCommand } from '@/services/history';
import { announce, historyRefusalText, registerActivePhoto, registerUndo, undo as historyUndo } from '@/features/history/useHistory';
import { onSessionRevision, revisionOf } from '@/lib/instant/changes';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { keepNewer } from '@/lib/query/revisions';
import { publishShown } from '@/lib/query/shown';
import { reads } from '@/lib/query/reads';
import type { DevelopSource } from '@/services/develop';
import { Lane, registerLane } from '@/lib/instant/lane';
import { dropWithDependants, fold, type Pending } from '@/lib/instant/pending';
import { RevisionedRead } from '@/lib/instant/revisioned';
import {
  classifyPhoto,
  copyPhotos,
  deletePhoto,
  movePhotos,
  reorderPhoto,
  type Classification,
  type Photo,
  type ReviewResult,
  type SessionView,
} from '@/services/photos';
import { applyComposition, resetComposition, setComposition, type Composition, type CompositionApplyItem, type CompositionValues, type Frame } from '@/services/compositions';
import { arrangeNext, ServiceError } from '@/services/sessions';
import { templateBack as templateBackCommand, templateDrop as templateDropCommand, templateShiftBack as templateShiftBackCommand, type TemplateView } from '@/services/templates';
import { setPendingCompositions } from '@/features/compose/useCompositionSaves';
import { placeOf, predictWorkspace, type PhotoPlace, type WorkspaceAction, type WorkspaceShown } from './instantWorkspace';
import { displayOrder, displaySequence } from './order';
import { preloadSession } from './preload';

export type ViewMode = 'adjusted' | 'original';

/** Undo toast lifetime (evidence design_handoff §Review; NOTES.md §Undo timing). */
export const UNDO_TOAST_MS = 4500;
export const UNDO_TOAST_ID = 'photo-deleted';

function refusalText(error: unknown): string {
  if (error instanceof ServiceError) {
    if (error.code === 'target_published') return 'Published sessions cannot receive photos.';
    if (error.code === 'target_has_raw') return 'That session already has this photo.';
    if (error.code === 'nothing_to_undo' || error.code === 'nothing_to_redo') return historyRefusalText(error);
  }
  return (error as Error).message || 'Something went wrong.';
}

/** First unreviewed photo in display order, else the first photo shown. */
function defaultActive(photos: readonly Photo[]): number | null {
  const order = displayOrder(photos);
  return order.unreviewed[0]?.id ?? displaySequence(photos)[0]?.id ?? null;
}

/**
 * Which photo opens after an action on `actedId` (changelog 46 (2): photos arrive approved, so after an action the next
 * photo in order opens): the photo after it in the display sequence as it was before the action; on the last photo, the
 * one before it when the acted photo leaves the view, otherwise the acted photo itself.
 */
function nextAfterAction(photos: readonly Photo[], actedId: number, actedLeaves: boolean): number | null {
  const sequence = displaySequence(photos);
  const index = sequence.findIndex(photo => photo.id === actedId);
  const after = index < 0 ? undefined : sequence[index + 1];
  if (after) return after.id;
  if (!actedLeaves) return actedId;
  return (index > 0 ? sequence[index - 1]?.id : undefined) ?? null;
}

/** IA2: the Mac's session as its readers see it: the session view and the template view. */
type Shown = WorkspaceShown<SessionView, TemplateView>;
type TemplatePhoto = TemplateView['photos'][number];
/**
 * Book 11 decision 3: "Arranged" on the session's lane (the header adds it; it changes nothing the workspace shows).
 * `answered` and `refused` are the header's ends of it.
 */
export type ArrangeOnLane = {
  kind: 'arrange';
  session_id: number;
  photo_id: null;
  answered: (done: { research_queued: boolean; rev: number }) => void;
  refused: (error: unknown) => void;
};
/** CR22: the ends of a framing on the lane (the editor's: its stored row, or the refusal; none → a toast). */
export type FramingEnds = { answered?: (composition: Composition) => void; refused?: (error: unknown) => void };
type Framing = Extract<WorkspaceAction<Photo, TemplatePhoto>, { kind: 'composition' | 'composition_reset' }> & FramingEnds;
/**
 * CR22 QF8: a framing saved on the quick picture of a shot on its way (the editor's stand-in, a negative id). Its
 * prediction is QF7's: the waiting shot's held framing takes the values, one revision higher. `send` answers the stored
 * row as the stand-in takes it.
 */
export type QuickFraming = {
  kind: 'quick_framing';
  session_id: number;
  photo_id: number;
  exposure_id: number;
  values: CompositionValues | null;
  send: () => Promise<Composition>;
} & FramingEnds;
/** IA1: the session lane's actions (Main / Condition / Delete, undo, redo, Arranged; CR22: reorder, move, copy, a template drop, the framings). */
export type LaneAction = Exclude<WorkspaceAction<Photo, TemplatePhoto>, { kind: 'composition' | 'composition_reset' }> | Framing | QuickFraming | ArrangeOnLane;
type Entry = Pending<LaneAction>;
/**
 * IA11: one of the lane's own actions, with the photo's place before and after it (from the shown view at the tap) and
 * the rows as shown then (a denied photo comes back from them). `undo_id`: the undo sent for it.
 */
type OwnAction = { request_id: string; action: LaneAction; photo_id: number; before: PhotoPlace; after: PhotoPlace; photo: Photo; template_photo?: TemplatePhoto; undo_id?: string; unsent?: boolean };

/** QF7 on the Mac: the waiting shot's held framing takes the values, one revision higher. */
function predictQuick(shown: Shown, action: QuickFraming): { view: Shown } {
  const template = shown.template;
  const values = action.values;
  if (!template || !values) return { view: shown };
  const incoming = template.incoming.map(entry => (entry.exposure_id === action.exposure_id && entry.framing
    ? { ...entry, framing: { ...entry.framing, values: { ...entry.framing.values, ...values }, revision: entry.framing.revision + 1 } }
    : entry));
  return { view: { ...shown, template: { ...template, incoming } } };
}
const predictEntry = (shown: Shown, entry: Entry) => {
  const action = entry.action;
  if (action.kind === 'arrange') return { view: shown };
  if (action.kind === 'quick_framing') return predictQuick(shown, action);
  return predictWorkspace(shown, action);
};
/** IA2: `shown = fold(stored, pending, predict)`. */
const foldShown = (stored: Shown, pending: readonly Entry[]): Shown => fold(stored, pending, predictEntry);
const photoOf = (action: LaneAction): number | null => action.photo_id;
/** The actions that place a photo (a later one on the same photo leaves with a refused one, 06). */
const PLACING = new Set<LaneAction['kind']>(['classify', 'delete', 'undo', 'redo', 'reorder', 'template_drop']);
const FRAMING = new Set<LaneAction['kind']>(['composition', 'composition_reset', 'composition_apply', 'quick_framing']);
const errorText = (error: unknown) => (error as Error)?.message || 'Something went wrong.';

/** A command's answer as the lane takes it: its revision (a mock without one answers nothing). */
const revOf = (answer: { rev?: number } | null | undefined) => answer?.rev;

export type WorkspaceState = ReturnType<typeof useWorkspaceState>;

/**
 * Session workspace state: the loaded session view, the active photo, the Original/Adjusted mode, review actions.
 * H4: `shown` replaces the session view's photos on screen (a remote product's Shopify pictures); the active photo,
 * stepping and the selection follow it, while `view` stays the session view.
 *
 * CR21 IA1–IA2, IA5, IA11: Main / Condition / Delete, undo and redo of the open session go through its lane: each shows
 * at once (`view` and `template` are the stored views with the pending actions predicted on them), is sent in order one
 * at a time, leaves when both stored views are at its answer's revision, and on a refusal goes with what was stacked on
 * it and a short reason. Nothing awaits a review action.
 */
export function useWorkspaceState(sessionId: number, shown: readonly Photo[] | null = null) {
  const [view, setView] = useState<SessionView | null>(null);
  const [storedTemplate, setStoredTemplate] = useState<TemplateView | null>(null);
  const [pending, setPending] = useState<readonly Entry[]>([]);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [activeId, setActiveIdState] = useState<number | null>(null);
  const [photoChoice, setPhotoChoice] = useState(0);
  const [mode, setMode] = useState<ViewMode>('adjusted');
  const [selection, setSelection] = useState<ReadonlySet<number>>(new Set());
  const activeRef = useRef<number | null>(null);
  const commandsInFlight = useRef(0);
  const reloadWanted = useRef(false);
  const reloadScheduled = useRef(false);
  const shownRef = useRef(shown);
  shownRef.current = shown;
  const storedRef = useRef<{ view: SessionView | null; template: TemplateView | null }>({ view: null, template: null });
  const pendingRef = useRef<readonly Entry[]>([]);
  const laneRef = useRef<Lane<LaneAction> | null>(null);
  const sessionReadRef = useRef<RevisionedRead<SessionView> | null>(null);
  const templateReadRef = useRef<RevisionedRead<TemplateView> | null>(null);
  const ownRef = useRef<OwnAction[]>([]);
  const undoneRef = useRef<OwnAction[]>([]);

  const setActiveId = useCallback((id: number | null) => {
    activeRef.current = id;
    setActiveIdState(id);
    setPhotoChoice(count => count + 1);
  }, []);

  // The stored parts, each read by revision (IA8's reading rule; SY3). CR22 (IA8 view cache), CR29 (KS1, KS2, QC4): a
  // session this window read before shows the parts its query client keeps (`qk.sessionView`, `qk.templateView`, no
  // bound) at once; each part's first "read" is the kept one (so the reader holds its `rev`), and the Mac is read only
  // when a higher revision was signalled for the session meanwhile or the key was marked stale (QC7). Every read is a
  // `fetchQuery` of the key through `revisioned` (a read already in flight for it, e.g. a hover's, is shared; the kept
  // revision is never lowered).
  useEffect(() => {
    let alive = true;
    const client = windowClient();
    const sessionKey = qk.sessionView(sessionId);
    const templateKey = qk.templateView(sessionId);
    const keptSession = client.getQueryData<SessionView>(sessionKey);
    const keptTemplate = client.getQueryData<TemplateView | null>(templateKey);
    let firstSession = keptSession !== undefined && !client.getQueryState(sessionKey)?.isInvalidated;
    let firstTemplate = keptTemplate !== undefined && !client.getQueryState(templateKey)?.isInvalidated;
    setView(keptSession ?? null);
    setStoredTemplate(keptTemplate ?? null);
    storedRef.current = { view: keptSession ?? null, template: keptTemplate ?? null };
    if (keptSession) preloadSession(keptSession);
    const sessionRead = new RevisionedRead<SessionView>({
      read: async () => {
        if (firstSession && keptSession) {
          firstSession = false;
          return { session: keptSession, rev: keptSession.rev };
        }
        firstSession = false;
        const next = await client.fetchQuery({ ...reads.sessionView(sessionId), staleTime: 0 });
        return { session: next, rev: next?.rev };
      },
      apply: answer => {
        const next = answer.session;
        if (!alive || !next) return;
        preloadSession(next);
        storedRef.current = { ...storedRef.current, view: next };
        setView(next);
        setLoadError(null);
        const visiblePhotos = shownRef.current ?? foldShown({ view: next, template: storedRef.current.template }, pendingRef.current).view.photos;
        // The active photo stays while it is visible; otherwise the default rule picks one.
        if (activeRef.current === null || !visiblePhotos.some(photo => photo.id === activeRef.current)) {
          setActiveId(defaultActive(visiblePhotos));
        }
        setSelection(current => {
          const visible = new Set(visiblePhotos.map(photo => photo.id));
          const kept = [...current].filter(id => visible.has(id));
          return kept.length === current.size ? current : new Set(kept);
        });
      },
      failed: error => {
        if (alive) setLoadError((error as Error)?.message || 'Could not load the session.');
      },
    });
    const templateRead = new RevisionedRead<TemplateView>({
      read: async () => {
        if (firstTemplate && keptTemplate !== undefined) {
          firstTemplate = false;
          return { session: keptTemplate, rev: keptTemplate?.rev };
        }
        firstTemplate = false;
        const next = await client.fetchQuery({ ...reads.templateView(sessionId), staleTime: 0 });
        return { session: next ?? null, rev: next?.rev };
      },
      apply: answer => {
        if (!alive) return;
        storedRef.current = { ...storedRef.current, template: answer.session };
        setStoredTemplate(answer.session);
      },
      failed: () => {
        if (!alive) return;
        storedRef.current = { ...storedRef.current, template: null };
        setStoredTemplate(null);
      },
    });
    sessionReadRef.current = sessionRead;
    templateReadRef.current = templateRead;
    void sessionRead.read();
    void templateRead.read();
    // A revision signalled while the session was not open: read after the kept parts (nothing when they hold it).
    const known = revisionOf(sessionId);
    if (known !== undefined) {
      sessionRead.message(known);
      templateRead.message(known);
    }
    return () => {
      alive = false;
      if (sessionReadRef.current === sessionRead) sessionReadRef.current = null;
      if (templateReadRef.current === templateRead) templateReadRef.current = null;
    };
  }, [sessionId, setActiveId]);

  const reload = useCallback(async () => {
    await sessionReadRef.current?.read();
  }, []);

  /** A change was announced: the session view is read once (none while a command is in flight: it is read after). */
  const scheduleReload = useCallback(() => {
    if (commandsInFlight.current > 0) { reloadWanted.current = true; return; }
    if (reloadScheduled.current) return;
    reloadScheduled.current = true;
    queueMicrotask(() => {
      reloadScheduled.current = false;
      if (commandsInFlight.current > 0) reloadWanted.current = true;
      else sessionReadRef.current?.message(undefined);
    });
  }, []);

  /**
   * CR22 IA5 (a): a framing's stored row becomes the stored view's (unless the view already holds a newer one). CR29
   * (QC4, QC7): written to the session's kept view through `keepNewer` (its `rev` unchanged).
   */
  const storeComposition = useCallback((photoId: number, composition: Composition) => {
    const patch = (current: SessionView | null) => (current ? {
      ...current,
      photos: current.photos.map(photo => (photo.id === photoId && composition.revision >= photo.composition.revision ? { ...photo, composition } : photo)),
    } : current);
    const stored = patch(storedRef.current.view);
    const kept = stored ? keepNewer(qk.sessionView(sessionId), stored) : stored;
    storedRef.current = { ...storedRef.current, view: kept };
    setView(kept);
  }, [sessionId]);
  /** Apply framing's answer (P34): how many took it, and the refused ones by their place in the sequence. */
  const appliedToast = useCallback((skipped: readonly number[], result: { applied: number[]; refused: { photo_id: number }[] }) => {
    const sequence = displaySequence(photosRef.current);
    const labels = [...skipped, ...result.refused.map(refused => refused.photo_id)].map(id => String(sequence.findIndex(photo => photo.id === id) + 1).padStart(2, '0'));
    const n = result.applied.length;
    toast.success(`Applied to ${n} ${n === 1 ? 'photo' : 'photos'}${labels.length ? `; ${labels.length} refused: ${labels.join(', ')}` : ''}`);
  }, []);

  // IA1: the session's lane.
  useEffect(() => {
    ownRef.current = [];
    undoneRef.current = [];
    pendingRef.current = [];
    setPending([]);
    /** The command of an action, through both stored parts' reads (IA8 rule 4: its answer's revision is wanted). */
    const command = (action: LaneAction, id: string): Promise<number | null | undefined> => {
      const send = async (): Promise<number | null | undefined> => {
        switch (action.kind) {
          case 'classify': return revOf(await classifyPhoto(action.photo_id, action.to, id));
          case 'delete': return revOf(await deletePhoto(action.photo_id, id));
          case 'reorder': return revOf(await reorderPhoto(action.photo_id, action.position, id));
          case 'move': return revOf(await movePhotos(action.photo_ids, action.target_session_id, id));
          case 'copy': return revOf(await copyPhotos(action.photo_ids, action.target_session_id, id));
          case 'template_drop': return revOf(await templateDropCommand(action.photo_id, action.container_no, id));
          // IA5 (a) by answer: the stored row becomes the stored view's (and the editor's).
          case 'composition':
          case 'composition_reset': {
            const composition = action.kind === 'composition'
              ? await setComposition(action.photo_id, action.values as CompositionValues, id, action.made_on ?? null)
              : await resetComposition(action.photo_id, id);
            storeComposition(action.photo_id, composition);
            action.answered?.(composition);
            return undefined;
          }
          case 'quick_framing': {
            const composition = await action.send();
            action.answered?.(composition);
            return undefined;
          }
          case 'composition_apply': {
            const result = await applyComposition(action.items as CompositionApplyItem[], id);
            const stored = storedRef.current.view;
            for (const item of action.items) {
              if (!result.applied.includes(item.photo_id)) continue;
              const photo = stored?.photos.find(candidate => candidate.id === item.photo_id);
              if (photo) storeComposition(item.photo_id, { ...photo.composition, ...item.values, revision: photo.composition.revision + 1, origin: 'user', state: 'ok', review_reason: null });
            }
            if (action.announce !== false) appliedToast(action.skipped ?? [], result);
            return undefined;
          }
          case 'arrange': {
            const done = await arrangeNext(action.session_id, id);
            action.answered(done);
            return revOf(done);
          }
          default: {
            const outcome = await (action.kind === 'undo' ? historyUndoCommand : historyRedo)(action.session_id, id);
            if (outcome) {
              announce(outcome);
              // An undo with nothing of the lane's own to undo shows at its answer (IA11).
              if (action.photo_id === null && outcome.active_photo_id !== null) setActiveId(outcome.active_photo_id);
            }
            return revOf(outcome);
          }
        }
      };
      // IA5 (a): a framing settles by its answer (its row is stored at once); the session's signal reads the rest.
      if (FRAMING.has(action.kind)) return send();
      const template = templateReadRef.current;
      const both = template ? () => template.actRevision(send) : send;
      return sessionReadRef.current ? sessionReadRef.current.actRevision(both) : both();
    };
    const lane = new Lane<LaneAction>(`session:${sessionId}`, {
      send: command,
      changed: list => {
        pendingRef.current = list;
        setPending(list);
        // The tiles' "saving" mark: the photos with a framing on its way.
        setPendingCompositions(sessionId, list.flatMap(entry => (FRAMING.has(entry.action.kind) && entry.action.photo_id !== null ? [entry.action.photo_id] : [])));
      },
      refused: (entry, error, list) => {
        const action = entry.action;
        if (action.kind === 'arrange') action.refused(error);
        else if ('refused' in action && action.refused) action.refused(error);
        else if (action.kind === 'composition_apply') toast.error(`Not applied: ${errorText(error)}`);
        else if (action.kind === 'composition_reset') toast.error(`Not reset: ${errorText(error)}`);
        else if (FRAMING.has(action.kind)) toast.error(`Not saved: ${errorText(error)}`);
        else toast.error(refusalText(error));
        if (entry.action.kind === 'delete') toast.dismiss(UNDO_TOAST_ID);
        const stored = storedRef.current;
        const base: Shown | null = stored.view ? { view: stored.view, template: stored.template } : null;
        const kept = dropWithDependants<Shown, Entry>(base, list, entry.request_id, {
          shownOf: (from, entries) => (from ? foldShown(from, entries) : from),
          predict: predictEntry,
          stacked: (refused, later) => PLACING.has(refused.action.kind) && PLACING.has(later.action.kind)
            && photoOf(refused.action) !== null && photoOf(refused.action) === photoOf(later.action),
        });
        // IA11: the records of what left go; an undo that left gives its action back to undo.
        const left = new Set(list.filter(candidate => !kept.includes(candidate)).map(candidate => candidate.request_id));
        ownRef.current = ownRef.current.filter(record => !left.has(record.request_id));
        const back = undoneRef.current.filter(record => record.undo_id !== undefined && left.has(record.undo_id) && !left.has(record.request_id));
        undoneRef.current = undoneRef.current.filter(record => !left.has(record.request_id) && !back.includes(record));
        ownRef.current = [...ownRef.current, ...back.map(record => ({ ...record, undo_id: undefined }))];
        return kept;
      },
    });
    laneRef.current = lane;
    const unregister = registerLane(lane);
    // What was made is still sent after the workspace closes (the lane outlives it).
    return () => {
      unregister();
      if (laneRef.current === lane) laneRef.current = null;
    };
  }, [sessionId, setActiveId, storeComposition, appliedToast]);

  // IA5 (a): an answered action leaves once both stored views are at its answer's revision.
  useEffect(() => {
    if (!view) return;
    const rev = Math.min(view.rev ?? 0, storedTemplate?.rev ?? view.rev ?? 0);
    laneRef.current?.settle(list => list.filter(entry => entry.answered_rev === null || rev < entry.answered_rev));
  }, [view, storedTemplate, pending]);

  // IA8: both stored views are read at the session's signals (at most one read in flight and one more after it).
  useEffect(() => onSessionRevision(sessionId, rev => {
    sessionReadRef.current?.message(rev);
    templateReadRef.current?.message(rev);
  }), [sessionId]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let alive = true;
    onWorkspaceEvents(event => {
      if (event.session_id !== sessionId) return;
      // A new capture appears on the stage (ch04 S-C); its view comes with the signal.
      if (event.kind === 'photo_added') setActiveId(event.photo_id);
      // A publish's progress takes no revision (IA10): the session's publish state is read again.
      if (event.kind === 'publish_progress') sessionReadRef.current?.message(undefined);
    })
      .then(stop => {
        if (alive) unlisten = stop;
        else stop();
      })
      .catch(() => undefined);
    return () => {
      alive = false;
      unlisten?.();
    };
  }, [sessionId, setActiveId]);

  const stored: Shown | null = useMemo(() => (view ? { view, template: storedTemplate } : null), [view, storedTemplate]);
  const shownSession = useMemo(() => (stored ? foldShown(stored, pending) : null), [stored, pending]);
  // QC5: the lane's shown result is written into the window's client whenever the stored parts or the pending list
  // change, so every part of the window that shows the session (`useShown('session:<id>')`) shows the action at once.
  useEffect(() => {
    if (shownSession && shownSession.view.session.id === sessionId) publishShown(`session:${sessionId}`, shownSession);
  }, [shownSession, sessionId]);
  const shownView = shownSession?.view ?? null;
  const template = shownSession ? shownSession.template : storedTemplate;
  const photos = useMemo(() => (shown ? [...shown] : shownView?.photos ?? []), [shown, shownView]);
  const photosRef = useRef(photos);
  photosRef.current = photos;
  const shownSessionRef = useRef(shownSession);
  shownSessionRef.current = shownSession;
  // H4: when the shown photos change (a remote product's pictures, or back to the session's own), the active photo
  // follows the default rule unless it is still visible.
  useEffect(() => {
    if (!shown) return;
    if (activeRef.current === null || !shown.some(photo => photo.id === activeRef.current)) setActiveId(defaultActive(shown));
  }, [shown, setActiveId]);
  const active = photos.find(photo => photo.id === activeId) ?? null;

  /** Runs a command not (yet) on the lane, then opens `next` and reloads; failures are told, never silent. */
  const run = useCallback(
    async (command: () => Promise<ReviewResult>, next?: number | null, optimistic?: (photos: Photo[]) => Photo[]): Promise<ReviewResult | null> => {
      commandsInFlight.current += 1;
      // IA11: the history's newest step is no longer one of the lane's own actions.
      ownRef.current = [];
      undoneRef.current = [];
      if (optimistic) setView(current => current ? { ...current, photos: optimistic(current.photos) } : current);
      try {
        const result = await command();
        if (next !== undefined) setActiveId(next);
        return result;
      } catch (error) {
        toast.error(refusalText(error));
        return null;
      } finally {
        commandsInFlight.current -= 1;
        if (commandsInFlight.current === 0) {
          reloadWanted.current = false;
          await reload();
        } else reloadWanted.current = true;
      }
    },
    [reload, setActiveId],
  );

  /**
   * IA2, IA11: a review action on the lane, shown at once; its record keeps the photo's place before and after (the
   * redo stack empties, as the history's does).
   */
  const act = useCallback((action: Extract<LaneAction, { kind: 'classify' | 'delete' }>) => {
    const lane = laneRef.current;
    const before = shownSessionRef.current;
    if (!lane || !before) return null;
    const photo = before.view.photos.find(candidate => candidate.id === action.photo_id);
    const predicted = predictWorkspace(before, action);
    const entry = lane.add(action);
    if (photo && 'view' in predicted) {
      const template_photo = before.template?.photos.find(candidate => candidate.photo_id === action.photo_id);
      ownRef.current = [...ownRef.current, { request_id: entry.request_id, action, photo_id: action.photo_id, before: placeOf(before, action.photo_id), after: placeOf(predicted.view, action.photo_id), photo, template_photo }];
      undoneRef.current = [];
    }
    return entry;
  }, []);

  /** Classify into a group; a review action (`advance`) then opens the next photo in order, a drag does not. */
  const classify = useCallback(
    async (photoId: number, classification: Exclude<Classification, 'deleted' | 'unreviewed'>, advance = true): Promise<ReviewResult | null> => {
      const next = advance ? nextAfterAction(photosRef.current, photoId, false) : undefined;
      act({ kind: 'classify', session_id: sessionId, photo_id: photoId, to: classification });
      if (next !== undefined) setActiveId(next);
      return null;
    },
    [act, sessionId, setActiveId],
  );

  /** IA11: undo on the lane: the newest own action not undone is put back at once (its photo active). */
  const laneUndo = useCallback(() => {
    const lane = laneRef.current;
    if (!lane) return;
    toast.dismiss(UNDO_TOAST_ID);
    const record = ownRef.current[ownRef.current.length - 1];
    if (!record) {
      lane.add({ kind: 'undo', session_id: sessionId, photo_id: null, place: null });
      return;
    }
    ownRef.current = ownRef.current.slice(0, -1);
    if (lane.withdraw(record.request_id)) {
      undoneRef.current = [...undoneRef.current, { ...record, unsent: true }];
    } else {
      const entry = lane.add({ kind: 'undo', session_id: sessionId, photo_id: record.photo_id, place: record.before, photo: record.photo, template_photo: record.template_photo });
      undoneRef.current = [...undoneRef.current, { ...record, undo_id: entry.request_id }];
    }
    setActiveId(record.photo_id);
  }, [sessionId, setActiveId]);

  /** IA11: redo on the lane: the newest undone action is applied again at once. */
  const laneRedo = useCallback(() => {
    const lane = laneRef.current;
    if (!lane) return;
    const record = undoneRef.current[undoneRef.current.length - 1];
    if (!record) {
      lane.add({ kind: 'redo', session_id: sessionId, photo_id: null, place: null });
      return;
    }
    undoneRef.current = undoneRef.current.slice(0, -1);
    if (record.unsent) {
      const entry = lane.add(record.action);
      ownRef.current = [...ownRef.current, { ...record, request_id: entry.request_id, unsent: undefined, undo_id: undefined }];
    } else {
      lane.add({ kind: 'redo', session_id: sessionId, photo_id: record.photo_id, place: record.after, photo: record.photo, template_photo: record.template_photo });
      ownRef.current = [...ownRef.current, { ...record, undo_id: undefined }];
    }
    if (record.after.classification !== 'deleted') setActiveId(record.photo_id);
  }, [sessionId, setActiveId]);

  useEffect(() => registerUndo(sessionId, { undo: laneUndo, redo: laneRedo }), [sessionId, laneUndo, laneRedo]);

  /** Opens the next photo in order without changing anything (A on a photo already in Main). */
  const advanceFrom = useCallback(
    (photoId: number) => setActiveId(nextAfterAction(photosRef.current, photoId, false)),
    [setActiveId],
  );

  useEffect(() => registerActivePhoto(id => { setActiveId(id); scheduleReload(); }), [setActiveId, scheduleReload]);

  const undo = useCallback(() => historyUndo(sessionId), [sessionId]);

  /** Delete (deny) on the lane: the photo leaves, the next one opens and the undo toast shows at once (06 amendment). */
  const remove = useCallback(
    async (photoId: number) => {
      const next = nextAfterAction(photosRef.current, photoId, true);
      act({ kind: 'delete', session_id: sessionId, photo_id: photoId });
      setActiveId(next);
      toast('Photo denied · Undo ⌘Z', {
        id: UNDO_TOAST_ID,
        duration: UNDO_TOAST_MS,
        action: { label: 'Undo', onClick: () => void undo() },
      });
    },
    [act, sessionId, setActiveId, undo],
  );

  /** CR22: a reorder on the lane, shown at once (IA2); a refusal puts the order back with its reason. */
  const reorder = useCallback(async (photoId: number, position: number): Promise<ReviewResult | null> => {
    const entry = laneRef.current?.add({ kind: 'reorder', session_id: sessionId, photo_id: photoId, position });
    if (entry) {
      // IA11: the history's newest step is a lane action the lane does not record (its undo shows at its answer).
      ownRef.current = [];
      undoneRef.current = [];
    }
    return null;
  }, [sessionId]);

  /** CR22: a move on the source session's lane: the photos leave at once and the next one opens. */
  const move = useCallback(
    async (photoIds: number[], target: number): Promise<ReviewResult | null> => {
      const leaving = new Set(photoIds);
      const rest = photosRef.current.filter(photo => !leaving.has(photo.id));
      const next = activeRef.current !== null && leaving.has(activeRef.current) ? defaultActive(rest) : undefined;
      laneRef.current?.add({ kind: 'move', session_id: sessionId, photo_id: null, photo_ids: photoIds, target_session_id: target });
      ownRef.current = [];
      undoneRef.current = [];
      if (next !== undefined) setActiveId(next);
      return null;
    },
    [sessionId, setActiveId],
  );

  /** CR22: a copy on the source session's lane (nothing of this session changes). */
  const copy = useCallback(async (photoIds: number[], target: number): Promise<ReviewResult | null> => {
    laneRef.current?.add({ kind: 'copy', session_id: sessionId, photo_id: null, photo_ids: photoIds, target_session_id: target });
    return null;
  }, [sessionId]);

  /** T3: put a photo into a container, on the lane (CR22: shown at once; a refusal is a toast like any review action). */
  const templateDrop = useCallback(async (photoId: number, containerNo: number): Promise<ReviewResult | null> => {
    laneRef.current?.add({ kind: 'template_drop', session_id: sessionId, photo_id: photoId, container_no: containerNo });
    ownRef.current = [];
    undoneRef.current = [];
    return null;
  }, [sessionId]);

  /**
   * CR22 IA12: a framing of one photo on the lane, shown at once. A newer save replaces an older one not yet sent (the
   * one in flight stays). CR25 FM7: `madeOn`, the frame the values were made on (the core fits them to the stored one).
   */
  const frame = useCallback((photoId: number, values: CompositionValues, ends: FramingEnds = {}, madeOn: Frame | null = null) => {
    const lane = laneRef.current;
    if (!lane) return;
    for (const entry of lane.pending) {
      if (!entry.sent && entry.action.kind === 'composition' && entry.action.photo_id === photoId) lane.withdraw(entry.request_id);
    }
    lane.add({ kind: 'composition', session_id: sessionId, photo_id: photoId, values, made_on: madeOn, ...ends });
    // IA11: a framing is a history step the lane does not record.
    ownRef.current = [];
    undoneRef.current = [];
  }, [sessionId]);

  /** CR22: a photo's stored composition (without the lane's pending framings: what a refusal goes back to). */
  const storedComposition = useCallback((photoId: number): Composition | null => storedRef.current.view?.photos.find(photo => photo.id === photoId)?.composition ?? null, []);

  /** CR22: Reset on the lane (`defaultShape` known: shown at once; else at its answer). */
  const resetFrame = useCallback((photoId: number, defaultShape: string | null, ends: FramingEnds = {}) => {
    laneRef.current?.add({ kind: 'composition_reset', session_id: sessionId, photo_id: photoId, default_shape: defaultShape, ...ends });
    ownRef.current = [];
    undoneRef.current = [];
  }, [sessionId]);

  /** CR22 QF8: a stand-in's framing on the lane (the newest replaces an unsent older one of the same exposure, IA12). */
  const frameQuick = useCallback((action: Omit<QuickFraming, 'kind' | 'session_id'>) => {
    const lane = laneRef.current;
    if (!lane) return;
    for (const entry of lane.pending) {
      if (!entry.sent && entry.action.kind === 'quick_framing' && entry.action.exposure_id === action.exposure_id) lane.withdraw(entry.request_id);
    }
    lane.add({ kind: 'quick_framing', session_id: sessionId, ...action });
  }, [sessionId]);

  /** CR22: Apply framing to several photos (one action; the answer tells how many took it). */
  const applyFrames = useCallback((items: CompositionApplyItem[], options: { announce?: boolean; skipped?: number[] } = {}) => {
    if (items.length === 0) return;
    laneRef.current?.add({ kind: 'composition_apply', session_id: sessionId, photo_id: null, items, ...options });
    ownRef.current = [];
    undoneRef.current = [];
  }, [sessionId]);

  /** T3: Back to template, one undo step with the usual undo toast. */
  const templateBack = useCallback(async () => {
    const result = await run(() => templateBackCommand(sessionId));
    if (result) {
      toast('Back to template · Undo ⌘Z', {
        id: UNDO_TOAST_ID,
        duration: UNDO_TOAST_MS,
        action: { label: 'Undo', onClick: () => void undo() },
      });
    }
  }, [run, sessionId, undo]);

  /** T4: Shift the rest back, one undo step with the usual undo toast. */
  const templateShiftBack = useCallback(async () => {
    const result = await run(() => templateShiftBackCommand(sessionId));
    if (result) {
      toast('Shifted the rest back · Undo ⌘Z', {
        id: UNDO_TOAST_ID,
        duration: UNDO_TOAST_MS,
        action: { label: 'Undo', onClick: () => void undo() },
      });
    }
  }, [run, sessionId, undo]);

  const step = useCallback(
    (delta: number) => {
      const sequence = displaySequence(photosRef.current);
      if (sequence.length === 0) return;
      const index = sequence.findIndex(photo => photo.id === activeRef.current);
      const target = sequence[Math.min(sequence.length - 1, Math.max(0, index + delta))];
      setActiveId(target.id);
    },
    [setActiveId],
  );

  const toggleMode = useCallback(() => setMode(current => (current === 'adjusted' ? 'original' : 'adjusted')), []);

  const toggleSelected = useCallback((photoId: number) => {
    setSelection(current => {
      const next = new Set(current);
      if (next.has(photoId)) next.delete(photoId);
      else next.add(photoId);
      return next;
    });
  }, []);
  const clearSelection = useCallback(() => setSelection(new Set()), []);

  /** Writes a backend answer for one photo into the view in place (no reload): the Compose saves (P31) use it. */
  const patchPhoto = useCallback((photoId: number, patch: Partial<Photo>) => {
    const current = storedRef.current.view;
    if (!current) return;
    // CR29 (QC4): the answer is stored, so it is the session's kept view too (its `rev` unchanged).
    const kept = keepNewer(qk.sessionView(sessionId), { ...current, photos: current.photos.map(photo => photo.id === photoId ? { ...photo, ...patch } : photo) });
    storedRef.current = { ...storedRef.current, view: kept };
    setView(kept);
  }, [sessionId]);

  return {
    patchPhoto,
    sessionId,
    /** IA2: the session view shown (the stored one with the lane's pending actions predicted on it). */
    view: shownView,
    /** IA2: the template view shown (`null` before it is read). */
    template,
    loadError,
    photos,
    active,
    activeId,
    photoChoice,
    setActiveId,
    mode,
    toggleMode,
    selection,
    toggleSelected,
    clearSelection,
    reload,
    classify,
    advanceFrom,
    remove,
    undo,
    reorder,
    move,
    copy,
    templateDrop,
    frame,
    resetFrame,
    frameQuick,
    applyFrames,
    storedComposition,
    templateBack,
    templateShiftBack,
    step,
  };
}

/**
 * NE5 (book `10K` §Design 3, §What the photographer gets 7): which Adjusted rendering the window shows. One value for the
 * window: `'own'` (each photo's own source) until the person clicks a source tag, then the rendering clicked to. Kept
 * while the window lives; never stored and never sent to the Mac (only what is shown changes).
 */
export type ShownSource = 'own' | DevelopSource;

let shownSource: ShownSource = 'own';
const shownListeners = new Set<() => void>();

function setShownSource(next: ShownSource): void {
  if (next === shownSource) return;
  shownSource = next;
  shownListeners.forEach(listener => listener());
}

/** Tests only (a reload forgets): the window back to each photo's own source. */
export function forgetShownSource(): void {
  setShownSource('own');
}

function subscribeShown(listener: () => void): () => void {
  shownListeners.add(listener);
  return () => { shownListeners.delete(listener); };
}

/** The source tag of the Original / Adjusted pill: the rendering shown, and a switch when the photo has both. */
export type SourceTag = { label: 'Native' | 'Capture One'; onSwitch: (() => void) | null };

const LABEL: Record<DevelopSource, SourceTag['label']> = { native: 'Native', capture_one: 'Capture One' };

/**
 * NE5: the photo as the Adjusted view shows it (its `adjusted_preview_path` is the rendering the window chose when the
 * photo has it, else its own source's) and the tag for its pill (`null` until the photo's develop view is read, and for
 * a shot still on its way). Reads only `develop_get` (through the window's client).
 */
export function useShownRendering<P extends Photo | null>(photo: P): { photo: P; tag: SourceTag | null } {
  const chosen = useSyncExternalStore(subscribeShown, () => shownSource);
  const photoId = photo?.id ?? 0;
  const { data: view } = useWindowQuery({ ...reads.develop(photoId), enabled: photoId > 0 });
  return useMemo(() => {
    if (!photo || !view || view.photo_id !== photo.id) return { photo, tag: null };
    const paths: Record<DevelopSource, string | null> = {
      capture_one: photo.adjusted_preview_path,
      native: view.native_preview ?? null,
    };
    const own = view.source;
    const wanted = chosen === 'own' ? own : chosen;
    const source = paths[wanted] !== null ? wanted : own;
    const both = paths.capture_one !== null && paths.native !== null;
    const other: DevelopSource = source === 'native' ? 'capture_one' : 'native';
    const path = paths[source] ?? photo.adjusted_preview_path;
    return {
      photo: path === photo.adjusted_preview_path ? photo : { ...photo, adjusted_preview_path: path },
      tag: { label: LABEL[source], onSwitch: both ? () => setShownSource(other) : null },
    };
  }, [photo, view, chosen]);
}
