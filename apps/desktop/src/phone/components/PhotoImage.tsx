import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from 'react';
import { composedLayout } from '@/features/compose/composed';
import { PerspectiveLayer } from '@/features/compose/ComposedPicture';
import { type PhoneImage, previewUrl } from '../api';
import { composedOf } from '../state';

/** A preview that failed to load is asked for again this long after, this many times (plan LV6 point P3). */
const RETRY_MS = 2000;
const RETRIES = 3;

type Props = {
  token: string;
  image: PhoneImage;
  /** The picture's classes and inline style (the placeholder has its own look). */
  className: string;
  style?: CSSProperties;
  testId?: string;
  /** What the placeholder says, if anything (a dock or drawer tile shows its number tag beside it). */
  children?: ReactNode;
};

/**
 * A photo's preview, never a broken image (master_plan_live §5 PH6a, finding F7). The Mac is asked
 * only once it says the preview exists (`image.preview` is a string); until then, and whenever the
 * picture fails to load, a placeholder with the loading cue shows instead. A failed load is tried
 * again three times, two seconds apart, then the placeholder stops moving (`data-gave-up`); a new
 * `preview` value starts over (PH7 v1.3: a new `revision` alone changes nothing here).
 *
 * LV-D21 (6), PH6c, 10D §The result is shown: a photo with a composition is drawn as composed — the
 * Mac's full-frame preview turned and flipped, straightened, and placed so that only the framed
 * part shows (`composedLayout`, the Mac's own layout; display only, H3). The composed picture
 * covers whatever box it is given (the Preview's viewport has its ratio; a square tile is covered);
 * a split shows its middle line. A photo without one is drawn as before.
 *
 * NE17 (MC-ND13 §5): a photo with a perspective is drawn through it (the Mac's layer) before the turns.
 *
 * CR6 SW2: while the picture downloads (until the `load` of the `<img>` rendered for the current
 * preview and attempt) the placeholder covers it, without text. A later preview of a photo that has
 * already shown a picture in this component instance shows no placeholder: the old picture stays
 * until the new one has loaded.
 */
export function PhotoImage({ token, image, className, style, testId, children }: Props) {
  const key = `${image.photo_id}:${image.preview}`;
  const [load, setLoad] = useState({ key, attempt: 0, failed: false, loaded: false });
  // The photos that have shown a picture in this instance (SW2: a new version of one is not a wait).
  const shown = useRef(new Set<number>());
  // CR14 QP8: the picture last loaded here was a quick picture: the sweep stays over it until the next one has loaded.
  const lastQuick = useRef(false);
  // What the Mac serves changed: whatever happened to the earlier picture no longer counts.
  const now = load.key === key ? load : { key, attempt: 0, failed: false, loaded: false };
  const waiting = now.failed && now.attempt < RETRIES;
  useEffect(() => {
    if (!waiting) return undefined;
    const timer = setTimeout(() => setLoad({ key, attempt: now.attempt + 1, failed: false, loaded: false }), RETRY_MS);
    return () => clearTimeout(timer);
  }, [waiting, key, now.attempt]);

  const src = previewUrl(token, image, now.attempt);
  // LV-D21 (1), plan point P3: a picture that failed every retry is not on its way; its placeholder is plain grey.
  if (src === null || now.failed) return <div className="ph-photo-wait" data-testid="photo-wait" data-gave-up={(now.failed && !waiting) || undefined}>{children}</div>;
  const onError = () => setLoad({ key, attempt: now.attempt, failed: true, loaded: false });
  const onLoad = () => {
    shown.current.add(image.photo_id);
    lastQuick.current = image.quick === true;
    setLoad({ key, attempt: now.attempt, failed: false, loaded: true });
  };
  // SW2: the download is a wait too, the first time this photo is drawn here.
  const downloading = !now.loaded && !shown.current.has(image.photo_id)
    ? <div className="ph-photo-wait" data-testid="photo-wait" /> : null;
  // CR14 QP8: over a quick picture the sweep runs with no base, until Capture One's picture has loaded.
  const over = !downloading && (image.quick === true || (lastQuick.current && !now.loaded))
    ? <div className="ph-photo-wait" data-testid="photo-wait" data-over="" /> : null;
  const composed = composedOf(image);
  if (!composed) return <>
    <img className={className} style={style} data-testid={testId} alt="" draggable={false} src={src} onError={onError} onLoad={onLoad} />
    {downloading}
    {over}
  </>;
  const layout = composedLayout(composed.values, composed.frame);
  return <>
    <div className={`${className} ph-composed`} style={{ ...style, '--ph-composed-ratio': layout.ratioValue } as CSSProperties} data-testid={testId}>
      <div className="ph-composed-box">
        <div className="ph-composed-frame" data-testid="composed-frame" style={{ ...layout.frame, transform: layout.rotate }}>
          {composed.perspective
            ? <PerspectiveLayer perspective={composed.perspective} frame={composed.frame} turns={composed.values.quarter_turns} flip={composed.values.flip}>
              <img alt="" draggable={false} src={src} data-swapped={layout.swapped || undefined} style={{ transform: layout.imageTransform }} onError={onError} onLoad={onLoad} />
            </PerspectiveLayer>
            : <img alt="" draggable={false} src={src} data-swapped={layout.swapped || undefined} style={{ transform: layout.imageTransform }} onError={onError} onLoad={onLoad} />}
        </div>
        {composed.values.kind === 'split' && <span className="ph-composed-split" aria-hidden />}
      </div>
    </div>
    {downloading}
    {over}
  </>;
}

/**
 * CR14 QP3, QP7: the picture of a shot on its way: the Mac's quick picture, or the phone's own last frame (an object
 * URL). The same `<img>` keeps the phone's frame until the Mac's picture has loaded (a browser keeps an `<img>`'s old
 * picture until the new `src` is available); the object URL is then revoked, and also when the tile stops waiting.
 */
export function WaitingImage({ src, className }: { src: string; className: string }) {
  const local = useRef<string | null>(null);
  if (src.startsWith('blob:')) local.current = src;
  useEffect(() => () => {
    if (local.current) URL.revokeObjectURL(local.current);
    local.current = null;
  }, []);
  const onLoad = () => {
    if (local.current && local.current !== src) {
      URL.revokeObjectURL(local.current);
      local.current = null;
    }
  };
  return <img className={className} alt="" draggable={false} src={src} onLoad={onLoad} />;
}
