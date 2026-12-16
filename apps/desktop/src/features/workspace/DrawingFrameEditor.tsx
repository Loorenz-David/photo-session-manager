import { useCallback, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';
import type { Composition, CompositionValues } from '@/services/compositions';
import { illustrationFrameClear, illustrationFrameSet, illustrationUrl, type DrawingFrame } from '@/services/illustrations';
import { ComposeFrame } from '@/features/compose/ComposeFrame';
import { drawnBox } from '@/features/compose/ComposeStage';
import { CompositionSection } from '@/features/compose/CompositionSection';
import { EditorToolbar } from '@/features/compose/EditorToolbar';
import type { EditorPicture } from '@/features/compose/editorPicture';
import type { Box } from '@/features/compose/geometry';
import { Handles } from '@/features/compose/Handles';
import { Loupe } from '@/features/compose/Loupe';
import { sameValues, type ComposeState } from '@/features/compose/machine';
import { refit } from '@/features/compose/refit';
import { clipboardComposition, copyComposition, refitClipboard, useClipboardComposition } from '@/features/compose/useClipboardComposition';
import { useComposeGesture } from '@/features/compose/useComposeGesture';
import { useComposePrefs } from '@/features/compose/useComposePrefs';
import { FRAME_WORDS } from './drawingWords';
import '@/features/compose/compose.css';

/** L9: what a drawing opens with when no framing is stored: the drawing as drawn, whole. */
export const UNFRAMED: CompositionValues = { kind: 'normal', shape: 'original', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: { x: 0, y: 0, w: 1, h: 1 } };

/** The opening values: the stored framing (CompositionValues JSON) or `UNFRAMED`. */
export function openingValues(frame: DrawingFrame): CompositionValues {
  if (frame.framing === null) return UNFRAMED;
  const stored = JSON.parse(frame.framing) as CompositionValues;
  return { ...stored, straighten: stored.straighten ?? 0 };
}

/** The `Composition`-shaped value the photo tool's machine opens on: the values on a frame of the layer's width × height. */
function asComposition(id: number, frame: DrawingFrame, values: CompositionValues): Composition {
  return {
    photo_id: id, ...values, frame: { w: frame.width, h: frame.height }, frame_source: null,
    origin: frame.framing === null ? 'default' : 'user', revision: 0, state: 'ok', review_reason: null, updated_at: 0,
  };
}

/** The JSON `illustration_frame_set` takes (the engine's `straighten` is a number, never null). */
export function framingJson(values: CompositionValues): string {
  return JSON.stringify({ ...values, straighten: values.straighten ?? 0 });
}

const sameBox = (a: Box | null, b: Box) => a !== null && a.left === b.left && a.top === b.top && a.width === b.width && a.height === b.height;

type DrawingFrameEditorProps = {
  /** The drawing's illustration id. */
  id: number;
  /** The card's name ("Front"), for the stage's label. */
  name: string;
  /** Cancel, or Reset with no framing stored: nothing was sent. */
  onCancel: () => void;
  /** After Done or Reset stored (or cleared) a framing: the drawing was recomposed. */
  onDone: () => void;
};

/**
 * UCe (08D §28.5, FR.1, L8–L9): the framing tool on a drawing: the unframed drawing layer (`drawing_path` from
 * `illustrationFrameGet`) on a stage the size of the large view, driven by the photo tool's machine, gesture, frame,
 * handles, controls (Shape, Rotate and flip, straighten) and toolbar, with no lines. The machine's saves are held:
 * **Done** sends the last values once (nothing when they equal the opening ones), **Cancel** sends nothing, the
 * section's **Reset framing** clears a stored framing at once and closes.
 */
export function DrawingFrameEditor({ id, name, onCancel, onDone }: DrawingFrameEditorProps) {
  const query = useWindowQuery({ ...reads.drawingFrame(id), refetchOnMount: 'always' });
  // The framing and the layer as read at this open (a later answer while the tool is open does not move the frame).
  const [opened, setOpened] = useState<DrawingFrame | null>(null);
  if (opened === null && query.data && !query.isFetching) setOpened(query.data);
  if (opened === null) {
    return (
      <div className="drawing-frame" role="group" aria-label="Frame">
        <p className="dimension-stage-empty">{query.error ? (query.error as { message?: string }).message ?? String(query.error) : 'Loading…'}</p>
        <div className="dimension-stage-actions"><button type="button" onClick={onCancel}>{FRAME_WORDS.cancel}</button></div>
      </div>
    );
  }
  return <FrameTool id={id} name={name} frame={opened} onCancel={onCancel} onDone={onDone} />;
}

function FrameTool({ id, name, frame, onCancel, onDone }: DrawingFrameEditorProps & { frame: DrawingFrame }) {
  const stageRef = useRef<HTMLDivElement>(null);
  const imageRef = useRef<HTMLDivElement>(null);
  const [stageBox, setStageBox] = useState<Box | null>(null);
  const [pointer, setPointer] = useState({ x: 0, y: 0 });
  const [loupe, setLoupe] = useState(false);
  const [straightening, setStraightening] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const prefs = useComposePrefs();
  const clipboard = useClipboardComposition();
  const opening = useMemo(() => openingValues(frame), [frame]);
  const subject = useMemo(() => ({ id, composition: asComposition(id, frame, opening) }), [id, frame, opening]);
  /** The machine's last saved values (its `Save` effects are held here until Done). */
  const held = useRef<CompositionValues>(opening);
  const finishing = useRef(false);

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

  const settle = useCallback(async (action: () => Promise<void>) => {
    if (finishing.current) return;
    finishing.current = true;
    setBusy(true);
    setError(null);
    try {
      await action();
      // L15: the stored framing and the drawing's points changed: read again at the next open.
      await windowClient().invalidateQueries({ queryKey: qk.drawingFrame(id), exact: true, refetchType: 'none' });
      await windowClient().invalidateQueries({ queryKey: qk.points(id), exact: true, refetchType: 'none' });
      onDone();
    } catch (cause) {
      finishing.current = false;
      setBusy(false);
      setError(cause instanceof Error ? cause.message : (cause as { message?: string }).message ?? String(cause));
    }
  }, [id, onDone]);

  /** Done (and Return): the last values once; nothing when they are the opening ones. */
  const finish = useCallback(() => {
    const values = held.current;
    if (sameValues(values, opening)) {
      onCancel();
      return;
    }
    void settle(() => illustrationFrameSet(id, framingJson(values)));
  }, [id, onCancel, opening, settle]);

  const controller = useComposeGesture({
    stageRef, imageRef, photo: subject, stageBox, snapEnabled: prefs.snap,
    onSave: (_id, values) => { held.current = values; },
    onExit: finish,
    onSwitch: () => undefined,
  });
  const state: ComposeState | null = useSyncExternalStore(controller.subscribe, controller.getSnapshot);

  /** The section's Reset framing: a stored framing cleared at once; with none stored the tool just closes. */
  const reset = () => {
    if (frame.framing === null) onCancel();
    else void settle(() => illustrationFrameClear(id));
  };
  const done = () => {
    // A gesture still under way is committed first (its `Save` reaches `held`), then Exit runs `finish`.
    controller.dispatch({ type: 'KeyReturn' });
  };
  const copy = () => { const current = controller.getSnapshot(); if (current) copyComposition(current.values); };
  const paste = () => {
    const current = controller.getSnapshot();
    const clip = clipboardComposition();
    if (!current || !clip) return;
    // A drawing is framed whole (FR.1: kind `normal`): a copied Split comes as Normal.
    const values = refitClipboard(clip, current.frame);
    controller.dispatch({ type: 'SetValues', values: values.kind === 'split' ? refit(values, { kind: 'kind', to: 'normal' }, current.frame) : values, cause: 'paste' });
  };

  const values = state?.values ?? opening;
  const turns = values.quarter_turns;
  const src = illustrationUrl(frame.drawing_path);
  const transform = `rotate(${turns * 90}deg) scaleX(${values.flip === 'horizontal' ? -1 : 1})`;
  const picture: EditorPicture = { src, transform, swapped: turns % 2 === 1, camera: false };
  return (
    <div className="drawing-frame" role="group" aria-label="Frame">
      <aside className="tools-panel drawing-frame-tools" aria-label="Framing tools">
        <div className="tools-panel-head"><span className="tools-panel-title">{FRAME_WORDS.frame}</span></div>
        <div className="tools-section-body">
          <EditorToolbar onRevert={() => controller.dispatch({ type: 'KeyEsc' })} loupe={loupe} onLoupe={() => setLoupe(value => !value)} snap={prefs.snap} onSnap={() => prefs.setSnap(!prefs.snap)} onCopy={copy} onPaste={paste} canPaste={clipboard !== null} />
        </div>
        <div className="tools-section-body">
          {state && <CompositionSection state={state} controller={controller} onReset={reset} onDone={done} overlay={prefs.overlay} onOverlay={prefs.setOverlay} straightenGrid={prefs.straightenGrid} onStraightenGrid={prefs.setStraightenGrid} onStraightening={setStraightening} resetLabel={FRAME_WORDS.reset} />}
          {error && <p role="alert">{error}</p>}
        </div>
        <div className="dimension-stage-actions">
          <button type="button" disabled={busy} onClick={onCancel}>{FRAME_WORDS.cancel}</button>
        </div>
      </aside>
      <div className="drawing-frame-stage" aria-busy={busy || undefined}>
        <div ref={stageRef} className="compose-stage" aria-label={`Frame ${name}`} onPointerMove={event => { const box = event.currentTarget.getBoundingClientRect(); setPointer({ x: event.clientX - box.left, y: event.clientY - box.top }); }}>
          <div ref={imageRef} className="compose-image" data-turned={turns % 2 === 1 || undefined}>
            <img key={src} className="checker" src={src} alt={`${name} drawing to frame`} draggable={false} data-swapped={picture.swapped || undefined} style={{ transform }} />
          </div>
          {state && stageBox && (
            <ComposeFrame width={stageBox.width} height={stageBox.height} frameBox={drawnBox(state)} kind="normal" guides={state.guides} overlay={prefs.overlay} straightenGrid={prefs.straightenGrid && straightening}>
              <Handles box={drawnBox(state)} />
            </ComposeFrame>
          )}
        </div>
        {loupe && state && <Loupe picture={picture} pointer={pointer} state={state} />}
      </div>
    </div>
  );
}
