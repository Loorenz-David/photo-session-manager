import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  DndContext,
  DragOverlay,
  defaultDropAnimationSideEffects,
  PointerSensor,
  pointerWithin,
  useSensor,
  useSensors,
  type CollisionDetection,
  type DragEndEvent,
  type DragOverEvent,
  type DragStartEvent,
  type DropAnimation,
} from '@dnd-kit/core';
import { toast } from 'sonner';
import { screenShown } from '@/services/screens';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { Skeleton } from '@/components/ui/skeleton';
import { SkeletonTiles } from '@/components/pending/SkeletonTiles';
import { assignUnassigned, type Photo } from '@/services/photos';
import { setPreviewFocus } from '@/services/previews';
import { createSession } from '@/services/sessions';
import { adoptItem, type Item } from '@/services/items';
import { useKeyboard } from '@/lib/keyboard';
import { canCompose, COMPOSE_WAITING, valuesOf, type Composition, type CompositionValues, type Frame } from '@/services/compositions';
import { clipboardComposition, refitClipboard } from '@/features/compose/useClipboardComposition';
import { ComposeMode } from '@/features/compose/ComposeMode';
import { refit } from '@/features/compose/refit';
import { FormDialog, type FormFieldJump } from '@/features/form/FormDialog';
import type { Step } from '@/features/form/StepTabs';
import { FailurePopover } from '@/features/publish/FailurePopover';
import { publishRetry } from '@/services/publish';
import { setKeepFiles } from '@/services/retention';
import { BringBackDialog } from './remote/BringBackDialog';
import { RemoteNote } from './remote/RemoteNote';
import { remotePhotos } from './remote/remotePhotos';
import { useRemoteItem, useSharedRemoteItem } from './remote/useRemoteItem';
import { FoldedStrip } from './FoldedStrip';
import { ImportDropZone, pickAndImport } from './ImportDropZone';
import { ItemDetailsCard } from './ItemDetailsCard';
import { displayOrder, displaySequence } from './order';
import { outputNumbers, type OutputNumbers } from './outputs';
import { ItemPickerDialog, SessionPickerDialog } from './PickerDialogs';
import { PhotoPanel } from './PhotoPanel';
import { PhotoSelectionContext, type PhotoMenuAction } from './PhotoMenu';
import { PhotoTileFace, PublishFailedContext, RenderErrorsContext, useRenderErrors } from './PhotoTile';
import { SessionsPanel } from './SessionsPanel';
import { Stage } from './Stage';
import type { SwipeAction } from './SwipeLayer';
import { useWorkspaceKeyboard } from './useKeyboard';
import { usePhotosView } from './usePhotosView';
import { useWorkspaceState, type FramingEnds, type WorkspaceState } from './useWorkspaceState';
import { dropAction } from './templateDrop';
import type { TemplateView } from '@/services/templates';
import type { IncomingShot } from './PhotoGrid';
import { requestIllustrations } from './illustrationsCache';
import './workspace.css';

export const UNASSIGNED_SESSION_ID = 1;

type WorkspacePageProps = {
  sessionId: number;
  /** "Assign product" in the header of the Unassigned workspace opens the item search. */
  assignOpen: boolean;
  onAssignOpenChange: (open: boolean) => void;
  detailsOpen?: boolean;
  onDetailsOpenChange?: (open: boolean) => void;
  /** A11: the tab the details form opens on (AI review from the header pill); absent → Details. */
  detailsStep?: Step | null;
  /** C4: the field the details form opens at (the quote chip); absent → as `detailsStep` says. */
  detailsField?: FormFieldJump | null;
  /** A19: the review queue's "Next to review" for the details form's AI review tab. */
  reviewQueue?: { left: number; onNext: () => void };
  navigate: (sessionId?: number) => void;
};

type Picker = { kind: 'move' | 'copy' | 'assign'; photoIds: number[] } | null;

const idNumber = (id: string | number, prefix: string): number | null =>
  String(id).startsWith(prefix) ? Number(String(id).slice(prefix.length)) : null;

function projectedSlot(group: Photo[], photoId: number): number {
  const index = group.findIndex(candidate => candidate.id === photoId);
  return index === -1 ? group.length : index + 1;
}

/** The group with `photo` at the 1-based `slot` (moved from wherever it was): what the drop would make. */
function placedAt(group: readonly Photo[], photo: Photo, slot: number): Photo[] {
  const rest = group.filter(candidate => candidate.id !== photo.id);
  rest.splice(Math.max(0, Math.min(rest.length, slot - 1)), 0, photo);
  return rest;
}

const NO_NUMBERS: OutputNumbers = { first: 0, last: 0 };

/** Drops land on what is under the pointer; a tile or an empty container wins over the group around it. */
const collisions: CollisionDetection = args => {
  const within = pointerWithin(args);
  const tile = within.find(hit => String(hit.id).startsWith('photo:')) ?? within.find(hit => String(hit.id).startsWith('container:'));
  return tile ? [tile] : within;
};

const dropAnimation: DropAnimation = {
  duration: 200,
  easing: 'cubic-bezier(.22, 1, .36, 1)',
  keyframes: ({ transform: { initial, final } }) => [
    { transform: `translate3d(${initial.x}px, ${initial.y}px, 0)` },
    { transform: `translate3d(${final.x}px, ${final.y}px, 0)` },
  ],
  sideEffects: defaultDropAnimationSideEffects({ styles: { active: { opacity: '0' } } }),
};

/**
 * What a drag of photo `photoId` onto `overId` does (ch06 §Order, MC-5): within a group it reorders to the slot
 * under the pointer; into the other group it classifies (end of that group, whatever the drop index); onto a
 * session row it moves the dragged set there.
 */
function useDrop(state: WorkspaceState, templateView: TemplateView | null) {
  return useCallback(
    (photoId: number, overId: string | number) => {
      const photos = state.photos;
      const photo = photos.find(candidate => candidate.id === photoId);
      if (!photo) return;
      // T3: in a templated session a drop onto a container puts the photo there (fill or swap).
      const action = dropAction(photoId, overId, templateView, photos);
      if (action.kind === 'template') {
        void state.templateDrop(photoId, action.container);
        return;
      }
      const targetSession = idNumber(overId, 'session:');
      if (targetSession !== null) {
        const dragged = state.selection.has(photoId) ? displaySequence(photos).filter(p => state.selection.has(p.id)).map(p => p.id) : [photoId];
        void state.move(dragged, targetSession);
        return;
      }
      const order = displayOrder(photos);
      const overPhotoId = idNumber(overId, 'photo:');
      const overPhoto = overPhotoId === null ? undefined : photos.find(candidate => candidate.id === overPhotoId);
      const overGroup = String(overId).startsWith('group:') ? String(overId).slice('group:'.length) : null;
      const target = overPhoto ? (overPhoto.classification === 'condition' ? 'condition' : 'main') : overGroup;
      if (target !== 'main' && target !== 'condition') return;
      if (photo.classification !== target) {
        void state.classify(photoId, target, false);
        return;
      }
      if (!overPhoto || overPhoto.id === photoId) return;
      const group = target === 'main' ? order.main : order.condition;
      const position = projectedSlot(group, overPhoto.id);
      if (position !== photo.position) void state.reorder(photoId, position);
    },
    [state, templateView],
  );
}

/** The session workspace (NOTES.md §Screens 4–5): stage, photo panel or strip, and in Unassigned the sessions panel. */
export function WorkspacePage({ sessionId, assignOpen, onAssignOpenChange, detailsOpen = false, onDetailsOpenChange = () => undefined, detailsStep = null, detailsField = null, navigate, reviewQueue }: WorkspacePageProps) {
  // CR28 ML4, CR29 KS2: `from=kept` when the session's view came from what the window's client kept.
  const keptView = () => windowClient().getQueryData(qk.sessionView(sessionId)) !== undefined;
  const open = useRef({ id: sessionId, at: performance.now(), reported: false, remembered: keptView() });
  if (open.current.id !== sessionId) open.current = { id: sessionId, at: performance.now(), reported: false, remembered: keptView() };
  const unassigned = sessionId === UNASSIGNED_SESSION_ID;
  // H4 (10H §6, MC-H3.5): where the item's pictures are; the app shell's instance when it follows this session.
  const shared = useSharedRemoteItem(sessionId);
  const own = useRemoteItem(shared || unassigned ? undefined : sessionId);
  const remoteItem = shared ?? own;
  const remoteView = remoteItem.view ?? null;
  const remote = remoteItem.remote && remoteView !== null;
  // The Shopify pictures take the session photos' place on the stage, in the panel and in the menus (never in the
  // details form: its damage-report picker would offer them).
  const shown = useMemo(() => (remote && remoteView ? remotePhotos(remoteView) : null), [remote, remoteView]);
  const workspace = useWorkspaceState(sessionId, shown);
  useEffect(() => {
    if (workspace.view?.session.id === sessionId && !open.current.reported) {
      open.current.reported = true;
      screenShown('session', sessionId, performance.now() - open.current.at, open.current.remembered ? 'kept' : 'read');
    }
  }, [workspace.view, sessionId]);
  // IC4 (DS1): the session's drawings are asked in the same step as its photos and view, not when the strip mounts.
  useEffect(() => {
    if (!unassigned) void requestIllustrations(sessionId);
  }, [sessionId, unassigned]);
  const sessionPhotos = workspace.view?.photos ?? [];
  // The edit gate: while the product is remote every photo-changing action asks to bring the photos back first and
  // calls no photo command (the pseudo-photos' negative ids never reach the backend).
  const [bringBackOpen, setBringBackOpen] = useState(false);
  const askBringBack = useCallback(() => setBringBackOpen(true), []);
  const state: WorkspaceState = remote ? {
    ...workspace,
    classify: async () => { askBringBack(); return null; },
    reorder: async () => { askBringBack(); return null; },
    move: async () => { askBringBack(); return null; },
    copy: async () => { askBringBack(); return null; },
    templateDrop: async () => { askBringBack(); return null; },
    remove: async () => { askBringBack(); },
    templateBack: async () => { askBringBack(); },
    templateShiftBack: async () => { askBringBack(); },
    patchPhoto: () => undefined,
  } : workspace;
  // After a bring back the session is ordinary: its own photos are read again (never shown together with the pictures).
  const wasRemote = useRef(remote);
  const reloadWorkspace = workspace.reload;
  useEffect(() => {
    if (wasRemote.current && !remote) void reloadWorkspace();
    wasRemote.current = remote;
  }, [remote, reloadWorkspace]);
  // IA2 (CR21): the template view as shown (the stored one with the lane's pending actions predicted on it).
  const templateView = workspace.template;
  const [folded, setFolded] = useState(false);
  // PV2, PV5: the page view, remembered across sessions and restarts; none in the Unassigned session (no page there).
  const photosView = usePhotosView();
  const pageView = !unassigned && photosView.view === 'page';
  const [sessionsOpen, setSessionsOpen] = useState(unassigned);
  const [itemCardOpen, setItemCardOpen] = useState(false);
  const [picker, setPicker] = useState<Picker>(null);
  const [draggingId, setDraggingId] = useState<number | null>(null);
  const [overId, setOverId] = useState<string | number | null>(null);
  const [failureOpen, setFailureOpen] = useState(false);
  const [composing, setComposing] = useState(false);
  /** CR16 QF8: the editor's subject while it is a shot on its way (a stand-in in no list), else the stage photo. */
  const [standIn, setStandIn] = useState<Photo | null>(null);
  const shownFailure = useRef<number | null>(null);
  const shownFailureSession = useRef(sessionId);
  const drop = useDrop(state, templateView);
  // 10F Q2: "Keep files on this Mac" (the remote view carries the pin).
  const reloadRemote = remoteItem.reload;
  const toggleKeepFiles = useCallback((keep: boolean) => {
    setKeepFiles(sessionId, keep).then(() => reloadRemote()).catch(error => toast.error(`Not saved: ${(error as Error).message}`));
  }, [sessionId, reloadRemote]);
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 5 } }));
  const { active } = state;
  // P58: the photo on the stage or in the editor is the next preview Capture One renders. One message per change
  // (a "nothing" in between could arrive after the new photo); "nothing" only when the workspace closes.
  // H4 (projection r0, L12): a remote picture (negative id) is never a preview focus.
  const focusId = active && active.id > 0 ? active.id : null;
  useEffect(() => setPreviewFocus(focusId), [focusId]);
  useEffect(() => () => setPreviewFocus(null), []);
  const dragging = state.photos.find(photo => photo.id === draggingId) ?? null;
  const ordered = displayOrder(state.photos);
  const draggedGroup = dragging?.classification === 'condition' ? ordered.condition : [...ordered.main, ...ordered.unreviewed];
  // The overlay's number: the places the photo would fill after the drop (MC-29: outputs expand in photo order; a split fills two).
  let projectedList: readonly Photo[] = draggedGroup;
  let projectedGroup = dragging?.classification;
  if (dragging && overId !== null && idNumber(overId, 'session:') === null && String(overId) !== `photo:${dragging.id}`) {
    const overPhotoId = idNumber(overId, 'photo:');
    const overPhoto = overPhotoId === null ? undefined : state.photos.find(photo => photo.id === overPhotoId);
    const target = overPhoto?.classification === 'condition' ? 'condition'
      : overPhoto ? 'main'
      : String(overId).startsWith('group:') ? String(overId).slice('group:'.length) : null;
    if (target === 'main' || target === 'condition') {
      if (dragging.classification !== target) {
        projectedGroup = target;
        projectedList = [...ordered[target], { ...dragging, classification: target }];
      } else if (overPhoto) {
        projectedList = placedAt(draggedGroup, dragging, projectedSlot(ordered[target], overPhoto.id));
      }
    }
  }
  const projected = dragging ? outputNumbers(projectedList).get(dragging.id) ?? NO_NUMBERS : NO_NUMBERS;
  const reducedMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  const failure = state.view?.session.publish?.step === 'failed' ? state.view.session.publish : null;
  // NE15: the menus' selection (Develop natively / Re-develop act on it) and the tiles that need Capture One.
  const selectedPhotos = useMemo(() => displaySequence(state.photos).filter(p => state.selection.has(p.id)), [state.photos, state.selection]);
  const renderErrors = useRenderErrors(sessionId, state.photos, failure?.error);
  const retry = useCallback(() => {
    if (!failure) return;
    return publishRetry(failure.item_id).then(() => { setFailureOpen(false); toast.dismiss(`publish-failed-${failure.item_id}`); void state.reload(); });
  }, [failure, state]);
  useEffect(() => {
    if (shownFailureSession.current !== sessionId) {
      shownFailureSession.current = sessionId;
      shownFailure.current = null;
    }
    if (!failure) {
      shownFailure.current = null;
      return;
    }
    if (shownFailure.current === failure.item_id) return;
    shownFailure.current = failure.item_id;
    setFailureOpen(true);
    toast.error('Publish failed', { id: `publish-failed-${failure.item_id}`, duration: Infinity, action: { label: 'Retry', onClick: () => void retry()?.catch(error => toast.error(`Retry failed: ${(error as Error).message}`)) } });
  }, [failure, retry, sessionId]);

  const review = useCallback(
    (action: SwipeAction) => {
      if (!active) return;
      if (action === 'delete') void state.remove(active.id);
      else if (action === 'approve') {
        if (active.classification === 'main') state.advanceFrom(active.id);
        else void state.classify(active.id, 'main');
      } else if (active.classification === 'condition') state.advanceFrom(active.id);
      else void state.classify(active.id, 'condition');
    },
    [active, state],
  );

  /** Compose (10D): R, a double-click on the stage photo, or Compose… in a menu; only a photo with a preview and a frame. */
  const enterCompose = useCallback(
    (photo: Photo) => {
      if (remote) { askBringBack(); return; }
      if (!canCompose(photo)) { toast(COMPOSE_WAITING, { id: 'compose-waiting' }); return; }
      if (state.activeId !== photo.id) state.setActiveId(photo.id);
      setComposing(true);
    },
    [state, remote, askBringBack],
  );
  /**
   * CR16 QF8: a click on a waiting container (or waiting tile) whose quick picture has a framing opens Compose with the
   * exposure as its subject; each save goes to the exposure.
   */
  const openIncoming = useCallback(
    (entry: IncomingShot) => {
      if (remote) { askBringBack(); return; }
      if (!entry.framing || !entry.quick_preview_path) return;
      setStandIn(standInOf(entry, sessionId));
      setComposing(true);
    },
    [remote, askBringBack, sessionId],
  );
  // QF8: once the workspace holds the photo of that exposure, the editor is on that photo (its saves go to it).
  const arrived = standIn ? state.photos.find(photo => photo.exposure_id === standIn.exposure_id) ?? null : null;
  const { setActiveId } = state;
  useEffect(() => {
    if (!arrived || !canCompose(arrived)) return;
    setActiveId(arrived.id);
    setStandIn(null);
  }, [arrived, setActiveId]);
  const subject = standIn ?? active;
  // The editor needs a frame: when the stage photo loses it (or the stage empties) the normal stage returns.
  useEffect(() => {
    if (composing && (!subject || !canCompose(subject))) setComposing(false);
  }, [composing, subject]);

  /**
   * Split / Normal from the grid (10D: "Allowed for Main and Condition photos"; plan P33 task 4): every named photo whose
   * kind differs is re-fitted at the same centre and area; the answer updates its
   * tile in place. While composing, the stage photo belongs to the editor's machine (`ComposeMode` handles it).
   */
  /** CR22: the editor's framings on the session's lane. */
  const { frame, frameQuick, resetFrame, storedComposition } = workspace;
  const framing = useMemo(() => ({
    frame,
    reset: resetFrame,
    stored: storedComposition,
    frameQuick: (photoId: number, exposureId: number, values: CompositionValues, save: () => Promise<Composition>, ends: FramingEnds) =>
      frameQuick({ photo_id: photoId, exposure_id: exposureId, values, send: save, ...ends }),
  }), [frame, frameQuick, resetFrame, storedComposition]);

  const setKind = useCallback(
    (photoIds: number[], to: 'split' | 'normal') => {
      const items = [] as { photo_id: number; values: NonNullable<ReturnType<typeof valuesOf>>; made_on: Frame }[];
      for (const photoId of photoIds) {
        const photo = state.photos.find(candidate => candidate.id === photoId);
        if (!photo || !canCompose(photo) || photo.composition.kind === to) continue;
        if (composing && photo.id === state.activeId) continue;
        const values = valuesOf(photo.composition);
        const frame = photo.composition.frame;
        if (!values || !frame) continue;
        // CR25 FM7: made on the photo's view frame (the one `refit` used).
        items.push({ photo_id: photoId, values: refit(values, { kind: 'kind', to }, frame), made_on: frame });
      }
      // CR22 (book 11 decision 3, "Split / Normal"): on the session's lane, shown at once.
      if (items.length === 1) state.frame(items[0].photo_id, items[0].values, undefined, items[0].made_on);
      else state.applyFrames(items, { announce: false });
    },
    [state, composing],
  );

  /** The ⋯ / right-click menu acts on the selection when the photo is part of it, else on the photo alone. */
  const onMenu = useCallback(
    (action: PhotoMenuAction, photo: Photo) => {
      // H4: every menu action changes photos (compose, split / normal, apply, move between groups, deny, move, copy,
      // assign): a remote product asks to bring its photos back first.
      if (remote) { askBringBack(); return; }
      const photoIds = state.selection.has(photo.id)
        ? displaySequence(state.photos).filter(p => state.selection.has(p.id)).map(p => p.id)
        : [photo.id];
      if (action === 'compose') enterCompose(photo);
      else if (action === 'apply') {
        const clip = clipboardComposition();
        if (!clip || state.selection.size === 0) return;
        const selected = displaySequence(state.photos).filter(p => state.selection.has(p.id));
        const frameless = selected.filter(p => !p.composition.frame).map(p => p.id);
        // CR25 FM7: each item made on the photo's view frame (the one `refitClipboard` used).
        const items = selected.filter(p => p.composition.frame).map(p => ({ photo_id: p.id, values: refitClipboard(clip, p.composition.frame!), made_on: p.composition.frame! }));
        // CR22 (book 11 decision 3, "applying a framing"): on the session's lane, shown at once.
        state.applyFrames(items, { skipped: frameless });
      }
      else if (action === 'split' || action === 'normal') setKind(photoIds, action);
      else if (action === 'toggle') void state.classify(photo.id, photo.classification === 'condition' ? 'main' : 'condition', false);
      else if (action === 'delete') void state.remove(photo.id);
      else setPicker({ kind: action, photoIds });
    },
    [state, enterCompose, setKind, remote, askBringBack],
  );

  const assignWhole = useCallback(
    async (item: Item) => {
      try {
        const local = item.id === 0 && item.external_id ? await adoptItem(item.external_id) : item;
        const result = await assignUnassigned(local.id);
        onAssignOpenChange(false);
        const target = result.sessions.find(session => session.id !== UNASSIGNED_SESSION_ID);
        if (target) navigate(target.id);
        else await state.reload();
      } catch (error) {
        toast.error(`Could not assign the photos: ${(error as Error).message}`);
      }
    },
    [navigate, onAssignOpenChange, state],
  );

  const assignSome = useCallback(
    async (item: Item, photoIds: number[]) => {
      try {
        const local = item.id === 0 && item.external_id ? await adoptItem(item.external_id) : item;
        const session = await createSession(local.id);
        await state.move(photoIds, session.id);
        setPicker(null);
      } catch (error) {
        toast.error(`Could not assign the photos: ${(error as Error).message}`);
      }
    },
    [state],
  );

  const item = state.view?.item ?? null;
  const dialogOpen = picker !== null || assignOpen || detailsOpen;
  // D opens the product details form (design handoff §Keyboard); Esc closes it (the dialog's own Esc).
  useKeyboard({ d: () => onDetailsOpenChange(true) }, !dialogOpen && item !== null && !composing);
  // R opens Compose on the stage photo (10D); while composing the workspace keys are off and the editor owns the keyboard.
  useKeyboard({ r: () => { if (active) enterCompose(active); } }, !dialogOpen && !composing && active !== null && !bringBackOpen);
  // G toggles the page view (PV2), on the D key's conditions.
  useKeyboard({ g: photosView.toggle }, !dialogOpen && !composing && !unassigned);
  useWorkspaceKeyboard(
    {
      approve: () => review('approve'),
      condition: () => review('condition'),
      remove: () => review('delete'),
      previous: () => state.step(-1),
      next: () => state.step(1),
      toggleMode: state.toggleMode,
      fold: () => setFolded(current => !current),
      itemCard: () => setItemCardOpen(current => !current),
      escape: () => {
        if (itemCardOpen) setItemCardOpen(false);
        else state.clearSelection();
      },
    },
    !dialogOpen && !composing && !bringBackOpen,
  );

  function onDragStart(event: DragStartEvent) {
    const id = idNumber(event.active.id, 'photo:');
    setDraggingId(state.photos.some(photo => photo.id === id) ? id : null);
    setOverId(null);
  }

  function onDragOver(event: DragOverEvent) {
    setOverId(event.over?.id ?? null);
  }

  function onDragEnd(event: DragEndEvent) {
    const id = idNumber(event.active.id, 'photo:');
    const overId = event.over?.id;
    if (id !== null && overId !== undefined) drop(id, overId);
    setDraggingId(null);
    setOverId(null);
  }

  const tileHandlers = {
    activeId: state.activeId,
    selection: state.selection,
    onOpen: state.setActiveId,
    onToggleSelected: state.toggleSelected,
    onMenu,
    onOpenIncoming: openIncoming,
  };

  if (state.loadError && !state.view) {
    return (
      <main className="workspace workspace-error">
        <p role="alert">{state.loadError}</p>
      </main>
    );
  }

  if (!state.view) return <main className="workspace" aria-busy="true">
    <div className="stage-column"><Skeleton className="h-full min-h-64 w-full" />{itemCardOpen && <ItemDetailsCard view={null} onClose={() => setItemCardOpen(false)} />}</div>
    <aside className="photo-panel" aria-label="Photos"><div className="panel-scroll"><SkeletonTiles n={8} /></div></aside>
  </main>;

  // The stage column's other occupants, in both the normal stage and the editor.
  const stageExtras = (
    <>
      {itemCardOpen && state.view && <ItemDetailsCard view={state.view} onClose={() => setItemCardOpen(false)} onEdit={() => onDetailsOpenChange(true)} keepFiles={remoteView?.keep_files ?? false} onKeepFilesChange={remoteView ? toggleKeepFiles : undefined} />}
    </>
  );

  return (
    <PublishFailedContext.Provider value={failure !== null}>
    <PhotoSelectionContext.Provider value={selectedPhotos}>
    <RenderErrorsContext.Provider value={renderErrors}>
    <DndContext sensors={sensors} collisionDetection={collisions} onDragStart={onDragStart} onDragOver={onDragOver} onDragEnd={onDragEnd} onDragCancel={() => { setDraggingId(null); setOverId(null); }}>
      <main className="workspace" data-folded={folded || undefined} data-composing={composing || undefined} data-photos-view={pageView && !folded && !composing ? 'page' : undefined}>
        {composing && subject && canCompose(subject) ? (
          // The editor owns its folded strip while composing; workspace folding is restored when it closes.
          <ComposeMode
            photos={state.photos}
            active={subject}
            mode={state.mode}
            onMenu={onMenu}
            onItemCard={() => setItemCardOpen(current => !current)}
            tiles={{ activeId: state.activeId, selection: state.selection, onToggleSelected: state.toggleSelected, onMenu }}
            onExit={() => { setComposing(false); setStandIn(null); }}
            onSwitch={photoId => { if (photoId >= 0) setStandIn(null); state.setActiveId(photoId); }}
            patchPhoto={(photoId, patch) => (standIn?.id === photoId ? setStandIn(current => current && { ...current, ...patch }) : state.patchPhoto(photoId, patch))}
            framing={framing}
            sessionsOpen={sessionsOpen}
            onToggleSessions={() => setSessionsOpen(open => !open)}
          >
            {stageExtras}
          </ComposeMode>
        ) : (
          <div className="stage-column">
            {remoteView && <RemoteNote view={remoteView} onBringBack={askBringBack} onTryAgain={() => void remoteItem.reload()} />}
            <Stage
              photos={state.photos}
              active={active}
              mode={state.mode}
              onToggleMode={state.toggleMode}
              onStep={state.step}
              onAction={review}
              onMenu={onMenu}
              onItemCard={() => setItemCardOpen(current => !current)}
              onCompose={() => { if (active) enterCompose(active); }}
            />
            {stageExtras}
          </div>
        )}
        {composing ? null : folded ? (
          <FoldedStrip photos={state.photos} onUnfold={() => setFolded(false)} sessionsOpen={sessionsOpen} onToggleSessions={() => setSessionsOpen(open => !open)} {...tileHandlers} />
        ) : (
          <PhotoPanel photos={state.photos} photoChoice={state.photoChoice} templateView={templateView} sessionId={sessionId} onTemplateBack={state.templateBack} onTemplateShiftBack={state.templateShiftBack} onFold={() => setFolded(true)} onImport={() => pickAndImport()} sessionsOpen={sessionsOpen} onToggleSessions={() => setSessionsOpen(open => !open)} pageView={pageView} onTogglePageView={unassigned ? undefined : photosView.toggle} {...tileHandlers} />
        )}
        {sessionsOpen && <SessionsPanel currentSessionId={sessionId} onClose={() => setSessionsOpen(false)} />}
        <ImportDropZone />
      </main>
      <DragOverlay dropAnimation={reducedMotion ? null : dropAnimation}>
        {dragging && <div className={`photo-tile tile-${folded ? 'strip' : 'grid'} drag-overlay`} style={{ width: '100%', height: '100%' }} data-active={state.activeId === dragging.id || undefined} data-selected={state.selection.has(dragging.id) || undefined} aria-hidden="true">
          <PhotoTileFace photo={{ ...dragging, classification: projectedGroup ?? dragging.classification }} number={projected.first} last={projected.last} variant={folded ? 'strip' : 'grid'} />
        </div>}
      </DragOverlay>
      {failureOpen && failure && <FailurePopover reason={failure.error ?? 'Publish failed'} onRetry={retry} onClose={() => setFailureOpen(false)} />}

      <SessionPickerDialog
        open={picker?.kind === 'move' || picker?.kind === 'copy'}
        title={picker?.kind === 'copy' ? 'Copy to session' : 'Move to session'}
        excludeSessionId={sessionId}
        onOpenChange={open => !open && setPicker(null)}
        onPick={async row => {
          if (!picker) return;
          const { kind, photoIds } = picker;
          await (kind === 'copy' ? state.copy(photoIds, row.id) : state.move(photoIds, row.id));
          setPicker(null);
        }}
      />
      <ItemPickerDialog
        open={picker?.kind === 'assign'}
        title="Assign to product"
        onOpenChange={open => !open && setPicker(null)}
        onPick={item => { if (picker) return assignSome(item, picker.photoIds); }}
      />
      {remote && remoteView && <BringBackDialog open={bringBackOpen} view={remoteView} onOpenChange={setBringBackOpen} bringBack={remoteItem.bringBack} />}
      {item && <FormDialog open={detailsOpen} onOpenChange={onDetailsOpenChange} item={item} photos={sessionPhotos} sessionId={sessionId} position={detailsStep ? { step: detailsStep, scroll: 0 } : undefined} reviewFirst review={reviewQueue} field={detailsField} onItemChanged={() => void state.reload()} />}
      {unassigned && <ItemPickerDialog open={assignOpen} title="Assign product" onOpenChange={onAssignOpenChange} onPick={assignWhole} />}
    </DndContext>
    </RenderErrorsContext.Provider>
    </PhotoSelectionContext.Provider>
    </PublishFailedContext.Provider>
  );
}

/**
 * CR16 QF8: the editor's stand-in for a shot on its way (never a photo of any list, count or number): `id` −its
 * exposure, its quick picture as the picture, the frame, values and revision of its held framing, a camera frame.
 */
function standInOf(entry: IncomingShot, sessionId: number): Photo | null {
  const framing = entry.framing;
  if (!framing || !entry.quick_preview_path) return null;
  const id = -entry.exposure_id;
  return {
    id,
    session_id: sessionId,
    classification: 'main',
    position: null,
    captured_at: null,
    original_preview_path: null,
    adjusted_preview_path: null,
    thumbnail_path: null,
    composition: {
      photo_id: id, ...framing.values, frame: framing.frame, frame_source: 'camera', origin: 'user',
      revision: framing.revision, state: 'ok', review_reason: null, updated_at: 0,
    },
    orientation: null,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: entry.quick_preview_path,
    exposure_id: entry.exposure_id,
  };
}
