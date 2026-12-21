import type { RefObject } from 'react';
import { valuesOf } from '@/services/compositions';
import type { Photo } from '@/services/photos';
import { ComposeFrame } from './ComposeFrame';
import { PerspectiveLayer } from './ComposedPicture';
import { editorPicture } from './editorPicture';
import { CAMERA_PREVIEW_NOTE } from '@/services/compositions';
import { allowanceOf, type Box } from './geometry';
import { Handles } from './Handles';
import { allowanceFor, type ComposeState } from './machine';
import { OutsideRegion } from './OutsideRegion';
import type { OverlayKind } from './useComposePrefs';
import { CleanupOverlay, CleanupReasons } from './CleanupOverlay';
import type { CleanupView } from '@/services/studio';

type ComposeStageProps = {
  photo: Photo;
  stageBox: Box | null;
  /** The machine's published state (null until the stage is measured). */
  state: ComposeState | null;
  stageRef: RefObject<HTMLDivElement | null>;
  imageRef: RefObject<HTMLDivElement | null>;
  /** The first-time line (10D: "Crops made in Capture One are not used."). */
  hint: boolean;
  onPointer?: (point: { x: number; y: number }) => void;
  overlay?: OverlayKind;
  straightenGrid?: boolean;
  /** NE17: the four points are being placed (the framing's frame and handles are hidden). */
  placing?: boolean;
  /** SC9: Show clean-up (H) is on: the photo's changed regions and, for a Check clean-up photo, its reasons. */
  cleanup?: Pick<CleanupView, 'found' | 'reasons'> | null;
};

/** NE17 (MC-ND13 §7): the notice of a natively developed photo whose geometry changed (its perspective, its source or its decoder). */
export const NATIVE_REVIEW_TEXT = 'The photo’s geometry changed — check the framing and press Return';

/** The Re-frame notice (MC-27 §Revisions); NE17: a native photo's says what changed without naming Capture One. */
export function reviewText(reason: string | null, native = false): string {
  if (native && reason === 'geometry') return NATIVE_REVIEW_TEXT;
  return reason === 'geometry' ? 'Changed in Capture One: straighten here instead' : 'Capture One changed this photo’s frame — check the framing and press Return';
}

/** During a trim the overlay draws the trimmed rect inside the fixed frame box; otherwise the frame box itself (UCe: the drawing's framing tool draws it too). */
export function drawnBox(state: ComposeState): Box {
  const box = state.view.frameBox;
  if (state.phase.kind !== 'trimming') return box;
  const start = state.phase.startRect;
  const live = state.live;
  return {
    left: box.left + (live.x - start.x) * state.view.width,
    top: box.top + (live.y - start.y) * state.view.height,
    width: live.w * state.view.width,
    height: live.h * state.view.height,
  };
}

/**
 * The editor's stage (10D §What the photographer sees): the frame stays centred, the 2560 px adjusted preview moves
 * under it. The preview wrapper's size and transform are written by `useComposeGesture` (once per animation frame),
 * never through React, so a gesture never waits for a render; the inner image carries the turn and flip; the overlay
 * carries the frame, the handles and, while composing a `needs_review` photo, the Re-frame banner.
 */
export function ComposeStage({ photo, stageBox, state, stageRef, imageRef, hint, onPointer, overlay, straightenGrid, placing = false, cleanup = null }: ComposeStageProps) {
  const values = state?.values ?? valuesOf(photo.composition);
  const turns = values?.quarter_turns ?? 0;
  const flipped = values?.flip === 'horizontal';
  const review = photo.composition.state === 'needs_review';
  const picture = editorPicture(photo, { quarter_turns: turns, flip: flipped ? 'horizontal' : 'none' });
  const perspective = photo.composition.perspective ?? null;
  const frame = state?.frame ?? photo.composition.frame;
  // SC12: the room past the photo's edge the framing on screen may use (drawn beside the picture, moving with it).
  const allowance = state ? allowanceFor(state) : allowanceOf(photo.composition);
  const img = picture && (
    <img
      key={picture.src}
      src={picture.src}
      alt=""
      draggable={false}
      data-swapped={picture.swapped || undefined}
      style={{ transform: picture.transform }}
    />
  );
  const image = picture && img && cleanup ? <>{img}<CleanupOverlay found={cleanup.found} swapped={picture.swapped} transform={picture.transform} turns={turns} flipped={flipped} /></> : img;
  return (
    <div ref={stageRef} className="compose-stage" aria-label="Compose" onPointerMove={event => { const box = event.currentTarget.getBoundingClientRect(); onPointer?.({ x: event.clientX - box.left, y: event.clientY - box.top }); }}>
      <div ref={imageRef} className="compose-image" data-turned={turns % 2 === 1 || undefined}>
        {perspective && frame && image ? <PerspectiveLayer perspective={perspective} frame={frame} turns={turns} flip={flipped ? 'horizontal' : 'none'}>{image}</PerspectiveLayer> : image}
        {picture && <OutsideRegion allowance={allowance} />}
      </div>
      {state && stageBox && !placing && (
        <ComposeFrame width={stageBox.width} height={stageBox.height} frameBox={drawnBox(state)} kind={state.values.kind} guides={state.guides} overlay={overlay} straightenGrid={straightenGrid}>
          <Handles box={drawnBox(state)} />
        </ComposeFrame>
      )}
      {cleanup && <CleanupReasons reasons={cleanup.reasons} />}
      {review && (
        <p className="compose-review" role="status">
          {reviewText(photo.composition.review_reason, photo.composition.frame_source === 'native' || perspective !== null)}
        </p>
      )}
      {picture?.camera && <p className="compose-camera-note" role="status">{CAMERA_PREVIEW_NOTE}</p>}
      {hint && (
        <p className="compose-hint" role="status">
          Crops made in Capture One are not used.
        </p>
      )}
    </div>
  );
}
