import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';
import { toast } from 'sonner';
import { displaySequence } from '@/features/workspace/order';
import type { TileHandlers } from '@/features/workspace/PhotoGrid';
import type { PhotoMenuAction } from '@/features/workspace/PhotoMenu';
import { Stage } from '@/features/workspace/Stage';
import { FoldedStrip } from '@/features/workspace/FoldedStrip';
import { PhotoPanel } from '@/features/workspace/PhotoPanel';
import { pickAndImport } from '@/features/workspace/ImportDropZone';
import { useShownRendering, type FramingEnds, type ViewMode } from '@/features/workspace/useWorkspaceState';
import { canCompose, perspectiveClear, perspectiveSet, resetExposureComposition, setExposureComposition, type Composition, type CompositionValues, type Frame } from '@/services/compositions';
import { keptOrRead, reads, useWindowQuery } from '@/lib/query';
import { cleanupMarkRoller, cleanupUnmark } from '@/services/studio';
import { getTemplateView } from '@/services/templates';
import type { Photo } from '@/services/photos';
import { EditorToolbar } from './EditorToolbar';
import { ComposeStage } from './ComposeStage';
import { CompositionSection } from './CompositionSection';
import { frameBox, type Box } from './geometry';
import { PerspectivePlace, movedPoint } from './FourPointHandles';
import { DEFAULT_POINTS, orderAsSeen, perspectiveOf, validatePoints, type Point } from './perspective';
import { allowanceFor, type ComposeEvent } from './machine';
import { refit } from './refit';
import { ToolsPanel } from './ToolsPanel';
import { useComposeGesture } from './useComposeGesture';
import { useComposeKeys } from './useComposeKeys';
import { useCompositionSaves, usePendingCompositions, type FramingLane } from './useCompositionSaves';
import { useToolsPanelState } from './useToolsPanelState';
import { clipboardComposition, copyComposition, refitClipboard, useClipboardComposition } from './useClipboardComposition';
import { useComposePrefs } from './useComposePrefs';
import { FrameMeter } from './FrameMeter';
import { Loupe } from './Loupe';
import { editorPicture, useEditorPhoto } from './editorPicture';
import { LookSection, LookSummary } from './LookSection';
import { useDevelopView, useNativeShown } from './useDevelop';
import { CleanupBlock } from './CleanupBlock';
import { MarkRollerLayer, type MarkBox } from './MarkRollerLayer';
import { marksAnswered, useCleanupView, useMarks } from './useCleanup';
import './compose.css';

/** `localStorage` key of the first-time line. */
export const COMPOSE_HINT_KEY = 'compose.hintShown';

type ComposeModeProps = {
  photos: readonly Photo[];
  /**
   * The photo on the stage; `canCompose(active)` holds while this is mounted. CR16 QF8: or the stand-in of a shot on its
   * way (`id` = −its exposure, `exposure_id` set, its quick picture and held framing), which is in no photo list; its
   * saves go to the exposure.
   */
  active: Photo;
  mode: ViewMode;
  onMenu: (action: PhotoMenuAction, photo: Photo) => void;
  onItemCard: () => void;
  tiles: Omit<TileHandlers, 'onOpen'>;
  onExit: () => void;
  onSwitch: (photoId: number) => void;
  patchPhoto: (photoId: number, patch: Partial<Photo>) => void;
  /**
   * CR22: the session's lane for the framings (book 11 decision 3: Split / Normal, framing saves): a save or a Reset
   * shows at once and is sent in order.
   */
  framing: FramingLane & {
    reset: (photoId: number, defaultShape: string | null, ends: FramingEnds) => void;
    /** The photo's stored composition (what a refused save goes back to). */
    stored: (photoId: number) => Composition | null;
  };
  sessionsOpen?: boolean;
  onToggleSessions?: () => void;
  /** The stage column's other occupants (item card, the Details and Sessions buttons). */
  children?: ReactNode;
};

/** True exactly once per Mac: the line is shown and the key set (guarded: `localStorage` may be unavailable). */
function firstOpen(): boolean {
  try {
    if (window.localStorage.getItem(COMPOSE_HINT_KEY) === '1') return false;
    window.localStorage.setItem(COMPOSE_HINT_KEY, '1');
    return true;
  } catch {
    return false;
  }
}

/**
 * NE17 (book `10K` §Design 1): the four points being placed — fractions of the source frame in the order the handles
 * were placed — the fine tune, and the source frame (known from the composition when the photo has no perspective;
 * else read from the picture once it has loaded: the preview is the source frame scaled, MC-ND13 §1).
 */
type Placing = { photoId: number; points: Point[]; aspect: number; source: Frame | null };

/** SC9 (MC-SR9 §5): Mark roller on a photo — the kind chosen (`null` until chosen when the set has several) and the source frame. */
type Marking = { photoId: number; kindId: number | null; source: Frame | null };

/** NE17: the arrow keys' moves of the focused handle (pixels of the picture as drawn). */
const PLACING_ARROWS: Record<string, [number, number]> = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] };

/** CR25 FM6: what the editor last saw of a photo's stored composition (its revision and its frame). */
const seenOf = (composition: Composition) => `${composition.revision}@${composition.frame ? `${composition.frame.w}x${composition.frame.h}` : '-'}`;

const sameBox = (a: Box | null, b: Box) => a !== null && a.left === b.left && a.top === b.top && a.width === b.width && a.height === b.height;

/**
 * Compose mode (10D §What the photographer sees, plans P31 and P32): the Tools panel on the left, the stage as the
 * editor, the right browser behind the edge reveal; every gesture, control and key runs through the machine and the
 * changes save when a gesture ends.
 */
/** The Mac's default shape (Settings), for Reset's prediction; `null` until read (Reset then shows at its answer). */
function useDefaultShape(): string | null {
  const [shape, setShape] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    try {
      // CR30 (QC2): the window's kept settings (Settings' saves keep them current).
      void keptOrRead(reads.settings()).then(settings => { if (alive) setShape(settings.default_shape); }, () => undefined);
    } catch {
      // No settings bridge (a test without one): Reset shows at its answer.
    }
    return () => { alive = false; };
  }, []);
  return shape;
}

export function ComposeMode({ photos, active, mode, onMenu, onItemCard, tiles, onExit, onSwitch, patchPhoto, framing, sessionsOpen = false, onToggleSessions = () => undefined, children }: ComposeModeProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const imageRef = useRef<HTMLDivElement>(null);
  const [stageBox, setStageBox] = useState<Box | null>(null);
  const [hint] = useState(firstOpen);
  const [loupeHeld, setLoupeHeld] = useState(false);
  const [loupePinned, setLoupePinned] = useState(false);
  const [pointer, setPointer] = useState({ x: 0, y: 0 });
  const [meter, setMeter] = useState(false);
  const [browserFolded, setBrowserFolded] = useState(true);
  const [straightening, setStraightening] = useState(false);
  const prefs = useComposePrefs();
  const clipboard = useClipboardComposition();
  const photosRef = useRef(photos);
  photosRef.current = photos;
  const activeRef = useRef(active);
  activeRef.current = active;
  const dispatchRef = useRef<(event: ComposeEvent) => boolean>(() => false);
  const tools = useToolsPanelState();

  useLayoutEffect(() => {
    const element = stageRef.current;
    if (!element) return;
    const measure = () => {
      const rect = element.getBoundingClientRect();
      const box = { left: rect.left, top: rect.top, width: rect.width, height: rect.height };
      setStageBox(current => (sameBox(current, box) ? current : box));
    };
    measure();
    const observer = typeof ResizeObserver === 'function' ? new ResizeObserver(measure) : null;
    observer?.observe(element);
    return () => observer?.disconnect();
  }, []);

  // CR16 QF8: the last stand-in of a shot on its way, and the revision each exposure's next save is checked against.
  const standIn = useRef<Photo | null>(active.id < 0 ? active : null);
  if (active.id < 0) standIn.current = active;
  const exposureRevisions = useRef(new Map<number, number>());
  const framingStored = framing.stored;
  const storedOf = useCallback((photoId: number) => framingStored(photoId)
    ?? (standIn.current?.id === photoId ? standIn.current.composition : null), [framingStored]);
  const defaultShape = useDefaultShape();
  const framingRef = useRef(framing);
  framingRef.current = framing;
  const save = useCompositionSaves({
    lane: framing,
    onStored: useCallback((photoId: number, composition: Composition) => patchPhoto(photoId, { composition }), [patchPhoto]),
    onSettled: useCallback((photoId: number, composition: Composition) => {
      dispatchRef.current({ type: 'Saved', photoId, composition });
    }, []),
    storedOf,
    // QF8: a stand-in saves to its exposure (latest-wins as a photo's), at the revision the last answer gave.
    quick: useCallback((photoId: number, values: CompositionValues) => {
      const subject = standIn.current;
      if (photoId >= 0 || subject?.id !== photoId || subject.exposure_id === null) return null;
      const exposureId = subject.exposure_id;
      return {
        exposureId,
        save: async () => {
          const revision = exposureRevisions.current.get(photoId) ?? subject.composition.revision;
          const next = await setExposureComposition(exposureId, revision, values);
          exposureRevisions.current.set(photoId, next);
          return { ...subject.composition, ...values, origin: 'user', revision: next, state: 'ok', review_reason: null };
        },
      };
    }, []),
  });

  const controller = useComposeGesture({ stageRef, imageRef, photo: active, stageBox, onSave: save, onExit, onSwitch, snapEnabled: prefs.snap });
  dispatchRef.current = controller.dispatch;
  const state = useSyncExternalStore(controller.subscribe, controller.getSnapshot);
  // NE5 (10K §Design 3): the editor's picture is the rendering the window chose when the photo has it.
  const { photo: shownRendering, tag: sourceTag } = useShownRendering(active);
  // NE9 (10K §Design 2, NS7): the photo's develop view for the Look section; the live picture while adjusting.
  const developView = useDevelopView(active.id);
  const nativeShown = useNativeShown(active.id, developView, sourceTag);
  const shown = useEditorPhoto(shownRendering, developView, nativeShown);
  const loupePicture = state ? editorPicture(shown, state.values) : null;
  // NE17: the picture the four points are placed on — the source frame, before turns (MC-ND13 §2).
  const placePicture = editorPicture(shown, { quarter_turns: 0, flip: 'none' });
  const copyTargets = [...tiles.selection].filter(id => id !== active.id);
  const pending = usePendingCompositions();
  // The stored composition's revision and (CR25 FM6) frame last seen per photo: a change of either reaches the machine.
  const seenRevision = useRef(new Map<number, string>([[active.id, seenOf(active.composition)]]));
  useEffect(() => {
    if (!state || state.photoId !== active.id || pending.has(active.id)) return;
    const previous = seenRevision.current.get(active.id);
    const seen = seenOf(active.composition);
    if (previous === undefined) {
      seenRevision.current.set(active.id, seen);
      return;
    }
    if (previous !== seen) {
      seenRevision.current.set(active.id, seen);
      controller.dispatch({ type: 'Saved', photoId: active.id, composition: active.composition });
    }
  }, [active.id, active.composition, controller, pending, state]);

  const pick = useCallback(
    (photoId: number) => {
      const photo = photosRef.current.find(candidate => candidate.id === photoId);
      if (!photo) return;
      if (canCompose(photo)) controller.dispatch({ type: 'SwitchPhoto', photoId, composition: photo.composition });
      else {
        controller.dispatch({ type: 'KeyReturn' });
        onSwitch(photoId);
      }
    },
    [controller, onSwitch],
  );

  /** `[` / `]`: the neighbour in the display sequence; no wrap at the ends (plan Notes). */
  const stepPhoto = useCallback(
    (delta: -1 | 1) => {
      const sequence = displaySequence(photosRef.current);
      const index = sequence.findIndex(photo => photo.id === activeRef.current.id);
      const target = sequence[index + delta];
      if (target) pick(target.id);
    },
    [pick],
  );

  /** Reset (⌘⌥R): the backend's default composition becomes the stored row and the view (machine rule 16). */
  const reset = useCallback(() => {
    const photoId = activeRef.current.id;
    const subject = activeRef.current;
    if (photoId < 0 && subject.exposure_id !== null) {
      // CR16 QF4: a stand-in's reset goes to its exposure; the framing it stored is read back from the template view.
      const exposureId = subject.exposure_id;
      const revision = exposureRevisions.current.get(photoId) ?? subject.composition.revision;
      resetExposureComposition(exposureId, revision)
        .then(async next => {
          exposureRevisions.current.set(photoId, next);
          const framing = (await getTemplateView(subject.session_id)).incoming.find(entry => entry.exposure_id === exposureId)?.framing;
          if (!framing) return;
          const composition: Composition = { ...subject.composition, ...framing.values, frame: framing.frame, revision: framing.revision, origin: 'user', state: 'ok', review_reason: null };
          patchPhoto(photoId, { composition });
          dispatchRef.current({ type: 'Saved', photoId, composition });
        })
        .catch(error => toast.error(`Not reset: ${(error as Error).message}`));
      return;
    }
    // CR22: Reset on the session's lane, shown at once when the default shape is known.
    framingRef.current.reset(photoId, defaultShape, {
      answered: composition => dispatchRef.current({ type: 'Saved', photoId, composition }),
      refused: error => {
        toast.error(`Not reset: ${(error as Error).message}`);
        const stored = storedOf(photoId);
        if (stored) dispatchRef.current({ type: 'Saved', photoId, composition: stored });
      },
    });
  }, [patchPhoto, defaultShape, storedOf]);

  const done = useCallback(() => controller.dispatch({ type: 'KeyReturn' }), [controller]);

  /** S / Normal | Split / the menu's Split–Normal on the stage photo: the kind change runs through the machine like any control (P33). */
  const setKind = useCallback(
    (to: 'normal' | 'split') => {
      const state = controller.getSnapshot();
      if (!state || state.values.kind === to) return;
      controller.dispatch({ type: 'SetValues', values: refit(state.values, { kind: 'kind', to }, state.frame, allowanceFor(state)), cause: 'kind' });
    },
    [controller],
  );
  const toggleKind = useCallback(() => {
    const state = controller.getSnapshot();
    if (state) setKind(state.values.kind === 'split' ? 'normal' : 'split');
  }, [controller, setKind]);

  /**
   * The ⋯ and right-click menus while composing: Split / Normal on the stage photo (alone or as part of the selection)
   * goes through the machine so the editor follows; the workspace handles every other photo (it skips the stage photo).
   */
  const menu = useCallback(
    (action: PhotoMenuAction, photo: Photo) => {
      if (action === 'split' || action === 'normal') {
        const activeId = activeRef.current.id;
        const { selection } = tiles;
        if (photo.id === activeId || (selection.has(photo.id) && selection.has(activeId))) setKind(action);
      }
      onMenu(action, photo);
    },
    [onMenu, setKind, tiles],
  );

  // NE17 (book `10K` §Design 1, MC-ND13 §2, §7): the four points. Only a natively developed photo takes them.
  const native = developView?.source === 'native' && active.id >= 0;
  const [placing, setPlacingState] = useState<Placing | null>(null);
  const placingRef = useRef(placing);
  placingRef.current = placing;
  const setPlacing = useCallback((next: Placing | null) => { placingRef.current = next; setPlacingState(next); }, []);
  const shownPlacing = placing && placing.photoId === active.id ? placing : null;
  const storedPerspective = perspectiveOf(active.composition.perspective);
  const placeBox = shownPlacing?.source && stageBox ? frameBox({ left: 0, top: 0, width: stageBox.width, height: stageBox.height }, shownPlacing.source.w / shownPlacing.source.h) : null;
  const ordered = shownPlacing?.source ? orderAsSeen(shownPlacing.points, shownPlacing.source) : null;
  const placedValid = !!(shownPlacing?.source && ordered && validatePoints({ points: ordered, aspect: shownPlacing.aspect }, shownPlacing.source));
  const nativeRef = useRef(native);
  nativeRef.current = native;
  const togglePerspective = useCallback(() => {
    if (placingRef.current) return setPlacing(null);
    const subject = activeRef.current;
    if (!nativeRef.current || !controller.getSnapshot()) return;
    const stored = perspectiveOf(subject.composition.perspective);
    setPlacing({ photoId: subject.id, points: stored ? stored.points : DEFAULT_POINTS, aspect: stored?.aspect ?? 1, source: stored ? null : subject.composition.frame });
  }, [controller, setPlacing]);
  /** The answer of a perspective change: the stored row, then the editor comes to it (a `needs_review` proposal shows as 10D's). */
  const perspectiveSaved = useCallback((photoId: number, composition: Composition) => {
    patchPhoto(photoId, { composition });
    dispatchRef.current({ type: 'Saved', photoId, composition });
    if (placingRef.current?.photoId === photoId) setPlacing(null);
  }, [patchPhoto, setPlacing]);
  const revisionOf = useCallback((photoId: number) => (framingRef.current.stored(photoId) ?? activeRef.current.composition).revision, []);
  const applyPerspective = useCallback(() => {
    const now = placingRef.current;
    if (!now?.source) return;
    const points = orderAsSeen(now.points, now.source);
    if (!validatePoints({ points, aspect: now.aspect }, now.source)) return;
    perspectiveSet(now.photoId, points, now.aspect, revisionOf(now.photoId))
      .then(composition => perspectiveSaved(now.photoId, composition))
      .catch(error => toast.error(`Not saved: ${(error as Error)?.message ?? String(error)}`));
  }, [perspectiveSaved, revisionOf]);
  const clearPerspective = useCallback(() => {
    const now = placingRef.current;
    if (!now) return;
    perspectiveClear(now.photoId, revisionOf(now.photoId))
      .then(composition => perspectiveSaved(now.photoId, composition))
      .catch(error => toast.error(`Not cleared: ${(error as Error)?.message ?? String(error)}`));
  }, [perspectiveSaved, revisionOf]);
  const placingKeys = shownPlacing && {
    key: (key: string, shift: boolean) => {
      if (key === 'escape' || key === 'k') setPlacing(null);
      else if (key === 'enter') applyPerspective();
      else if (key in PLACING_ARROWS && placeBox) {
        const index = Number((document.activeElement as HTMLElement | null)?.closest?.('.perspective-handle')?.getAttribute('data-index') ?? NaN);
        const now = placingRef.current;
        if (!now || !Number.isInteger(index)) return;
        const [dx, dy] = PLACING_ARROWS[key].map(v => v * (shift ? 10 : 1));
        setPlacing({ ...now, points: movedPoint(now.points, index, dx, dy, placeBox) });
      }
    },
  };

  // SC9 (book `10L` §Design, §What the photographer gets 4): the clean-up block, Show clean-up (H) and Mark roller.
  const cleanupView = useCleanupView(active.id);
  const condition = active.classification === 'condition';
  const kinds = (useWindowQuery({ ...reads.studio(), enabled: native }).data?.roller_kinds ?? []).filter(kind => kind.role === 'roller');
  const cleanupAble = native && !condition && cleanupView !== undefined;
  const [showCleanup, setShowCleanup] = useState(false);
  const toggleCleanup = useCallback(() => setShowCleanup(value => !value), []);
  const [marking, setMarkingState] = useState<Marking | null>(null);
  const markingRef = useRef(marking);
  markingRef.current = marking;
  const setMarking = useCallback((next: Marking | null) => { markingRef.current = next; setMarkingState(next); }, []);
  const shownMarking = marking && marking.photoId === active.id ? marking : null;
  const marks = useMarks(active.id);
  const markBox = shownMarking?.source && stageBox ? frameBox({ left: 0, top: 0, width: stageBox.width, height: stageBox.height }, shownMarking.source.w / shownMarking.source.h) : null;
  const toggleMarking = () => {
    if (markingRef.current) return setMarking(null);
    if (!cleanupAble || kinds.length === 0) return;
    setPlacing(null);
    setMarking({ photoId: active.id, kindId: kinds.length === 1 ? kinds[0].id : null, source: active.composition.perspective ? null : active.composition.frame });
  };
  const mark = (box: MarkBox) => {
    const now = markingRef.current;
    if (!now || now.kindId === null) return;
    const photoId = now.photoId;
    cleanupMarkRoller(photoId, now.kindId, box).then(answer => marksAnswered(photoId, answer), error => toast.error(`Not marked: ${(error as Error)?.message ?? String(error)}`));
  };
  const unmark = (index: number) => {
    const photoId = active.id;
    cleanupUnmark(photoId, index).then(answer => marksAnswered(photoId, answer), error => toast.error(`Not removed: ${(error as Error)?.message ?? String(error)}`));
  };
  const markingKeys = shownMarking && { key: (key: string) => { if (key === 'escape') setMarking(null); } };
  const stageCleanup = showCleanup && cleanupAble && cleanupView.enabled && !shownPlacing && !shownMarking
    ? { found: cleanupView.found, reasons: cleanupView.status === 'check' ? cleanupView.reasons : [] }
    : null;

  const copy = () => { const current = controller.getSnapshot(); if (current) copyComposition(current.values); };
  const paste = () => { const current = controller.getSnapshot(); const clip = clipboardComposition(); if (current && clip) controller.dispatch({ type: 'SetValues', values: refitClipboard(clip, current.frame), cause: 'paste' }); };
  useComposeKeys({ controller, onToggleTools: tools.toggleHidden, onReset: reset, onStepPhoto: stepPhoto, onToggleKind: toggleKind,
    onCopy: copy, onPaste: paste, onToggleMeter: () => setMeter(value => !value), onLoupe: setLoupeHeld,
    onCycleOverlay: prefs.cycleOverlay, onToggleBrowser: () => setBrowserFolded(value => !value),
    onTogglePerspective: togglePerspective, onToggleCleanup: toggleCleanup, placing: placingKeys || markingKeys });

  return (
    <>
      <ToolsPanel
        hidden={tools.hidden}
        isOpen={tools.isOpen}
        onToggle={tools.toggleSection}
        onToggleHidden={tools.toggleHidden}
        sections={[
          {
            id: 'composition',
            title: 'Composition',
            content: state ? <CompositionSection photo={active} state={state} controller={controller} onReset={reset} onDone={done} overlay={prefs.overlay} onOverlay={prefs.setOverlay} straightenGrid={prefs.straightenGrid} onStraightenGrid={prefs.setStraightenGrid} onStraightening={setStraightening}
              perspective={{ native, placing: shownPlacing !== null, hasPerspective: storedPerspective !== null, aspect: shownPlacing?.aspect ?? storedPerspective?.aspect ?? 1, valid: placedValid,
                onToggle: togglePerspective, onAspect: aspect => { const now = placingRef.current; if (now) setPlacing({ ...now, aspect }); }, onClear: clearPerspective, onApply: applyPerspective }} /> : null,
          },
          {
            id: 'look',
            title: 'Look',
            summary: <LookSummary view={developView} />,
            // Until NE10's looks list the picker offers the photo's own look (handoff NE9, deviation 1).
            content: developView ? <LookSection view={developView} looks={[]} nativeShown={nativeShown} tag={sourceTag} others={copyTargets}
              cleanup={<CleanupBlock photoId={active.id} cleanup={cleanupView} native={native} condition={condition} showing={showCleanup} onShowChanges={toggleCleanup}
                marking={shownMarking !== null} onMarkRoller={toggleMarking} canMark={kinds.length > 0} />} /> : null,
          },
        ]}
      />
      <div className="stage-column">
        <Stage
          photos={photos}
          active={active}
          mode={mode}
          onToggleMode={() => undefined}
          onStep={delta => stepPhoto(delta < 0 ? -1 : 1)}
          onAction={() => undefined}
          onMenu={menu}
          onItemCard={onItemCard}
          compose={{
            onDone: done,
            toolbar: <EditorToolbar onRevert={() => controller.dispatch({ type: 'KeyEsc' })} loupe={loupePinned} onLoupe={() => setLoupePinned(value => !value)} snap={prefs.snap} onSnap={() => prefs.setSnap(!prefs.snap)} onCopy={copy} onPaste={paste} canPaste={clipboard !== null} sourceTag={sourceTag}
              cleanup={{ on: showCleanup, onToggle: toggleCleanup, available: cleanupAble && cleanupView.enabled }} />,
            children: <>
              <ComposeStage photo={shown} stageBox={stageBox} state={state} stageRef={stageRef} imageRef={imageRef} hint={hint} onPointer={setPointer} overlay={prefs.overlay} straightenGrid={prefs.straightenGrid && straightening} placing={shownPlacing !== null || shownMarking !== null} cleanup={stageCleanup} />
              {shownPlacing && stageBox && placePicture && (
                <PerspectivePlace stage={stageBox} src={placePicture.src} source={shownPlacing.source} box={placeBox} points={shownPlacing.points} outline={ordered ?? shownPlacing.points} valid={placedValid} loupe={loupeHeld || loupePinned}
                  onSource={source => { const now = placingRef.current; if (now && !now.source) setPlacing({ ...now, source }); }}
                  onPoints={points => { const now = placingRef.current; if (now) setPlacing({ ...now, points }); }} />
              )}
              {shownMarking && stageBox && placePicture && (
                <MarkRollerLayer stage={stageBox} src={placePicture.src} source={shownMarking.source} box={markBox} kinds={kinds} kindId={shownMarking.kindId} marks={marks}
                  onSource={source => { const now = markingRef.current; if (now && !now.source) setMarking({ ...now, source }); }}
                  onKind={kindId => { const now = markingRef.current; if (now) setMarking({ ...now, kindId }); }}
                  onMark={mark} onUnmark={unmark} onDone={() => setMarking(null)} />
              )}
              {!shownPlacing && !shownMarking && (loupeHeld || loupePinned) && state && loupePicture && <Loupe picture={loupePicture} pointer={pointer} state={state} perspective={shown.composition.perspective} />}
              {meter && <FrameMeter controller={controller} />}
            </>,
          }}
        />
        {children}
      </div>
      {browserFolded ? <FoldedStrip photos={photos} onUnfold={() => setBrowserFolded(false)} onOpen={pick} sessionsOpen={sessionsOpen} onToggleSessions={onToggleSessions} {...tiles} onMenu={menu} /> : <PhotoPanel photos={photos} onFold={() => setBrowserFolded(true)} onImport={() => pickAndImport()} onOpen={pick} sessionsOpen={sessionsOpen} onToggleSessions={onToggleSessions} {...tiles} onMenu={menu} />}
    </>
  );
}
