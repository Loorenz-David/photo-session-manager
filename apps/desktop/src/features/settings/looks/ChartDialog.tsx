import { useCallback, useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { toast } from 'sonner';
import { Dialog, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { FourPointHandles, movedPoint } from '@/features/compose/FourPointHandles';
import type { Box } from '@/features/compose/geometry';
import { DEFAULT_POINTS, validatePoints, type Quad } from '@/features/compose/perspective';
import '@/features/compose/compose.css';
import { qk, reads, useWindowQuery, writeAnswer, windowClient } from '@/lib/query';
import type { Frame } from '@/services/compositions';
import { chartConfirm, chartMeasure, type Baseline, type ChartCorners, type ChartResult } from '@/services/looks';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { ChartPatches, deltaE, patchSquares } from './ChartPatches';

/** The chart edition measured against (MC-ND16 §A.3: the formulation sold since November 2014; the only one listed). */
export const CHART_EDITION = '2014';

/** M-ND2's target (10K): mean ΔE2000 ≤ 2.0 and max ≤ 4.0. */
const TARGET = { mean: 2.0, max: 4.0 };

/** The dialog's words (NE19 task 2, 3; the NE18 projection's notes on the instruction). */
export const CHART_TEXTS = {
  title: 'Calibrate from chart',
  choose: 'Choose the photo of the colour chart (a ColorChecker Classic shot under the studio light).',
  noSession: 'No session is open. Open the session with the chart photo to choose it.',
  noPhotos: 'This session has no photos yet.',
  developFirst: 'Develop it natively first',
  instruction: "Put the four corners on the chart's outer corners. Start at the brown patch (dark skin), then go clockwise.",
  instructionDetail: "The corners are those of the 24 colour patches, not the card's edge. The chart should fill a good part of the photo.",
  perspectiveInvalid: 'Those four points do not form a usable rectangle',
  perspectiveInvalidHint: 'If the chart is small in the photo, use a shot where it fills more of the frame.',
  within: 'Within the target (mean ≤ 2.0, max ≤ 4.0)',
  above: 'Above the target',
  measure: 'Measure',
  measuring: 'Measuring…',
  placeAgain: 'Place again',
  save: "Save as this camera's baseline",
  saved: 'Baseline saved. Unpublished photos of this camera follow it.',
};

type Step =
  | { kind: 'choose' }
  | { kind: 'place'; photo: Photo; preview: string | null }
  | { kind: 'result'; photo: Photo; preview: string | null; result: ChartResult };

/** A refusal's code (`ServiceError.code`), when it has one. */
function codeOf(error: unknown): string | null {
  const code = (error as { code?: unknown } | null)?.code;
  return typeof code === 'string' ? code : null;
}

/** The photo's small picture for the chooser: its thumbnail, else its previews. */
function thumbnailOf(photo: Photo): string | null {
  return photo.thumbnail_path ?? photo.adjusted_preview_path ?? photo.original_preview_path ?? photo.quick_preview_path ?? null;
}

/** A confirmed baseline replaces its camera's row in the card's kept list (or joins it). */
function baselineAnswered(saved: Baseline): void {
  const kept = windowClient().getQueryData<Baseline[]>(qk.baselines());
  if (!kept) return;
  const next = kept.some(b => b.camera_key === saved.camera_key)
    ? kept.map(b => (b.camera_key === saved.camera_key ? saved : b))
    : [...kept, saved].sort((a, b) => a.camera_key.localeCompare(b.camera_key));
  writeAnswer(qk.baselines(), next);
}

/**
 * Step 1: one photo of the open session. A native photo is chosen with a click; a Capture One photo is listed disabled
 * with "Develop it natively first" (MC-ND16 §A.2: the chart is measured on the native develop).
 */
function PhotoChoice({ photo, index, onChoose }: { photo: Photo; index: number; onChoose: (photo: Photo, preview: string | null) => void }) {
  const develop = useWindowQuery(reads.develop(photo.id)).data;
  const native = develop?.source === 'native';
  const picture = thumbnailOf(photo);
  const name = `Photo ${photo.position ?? index + 1}`;
  const preview = develop?.native_preview ?? photo.adjusted_preview_path ?? null;
  return <button type="button" role="listitem" className="sk-shot" aria-label={name} disabled={!native}
    style={native ? undefined : { cursor: 'default', opacity: 0.55 }}
    onClick={() => { if (native) onChoose(photo, preview); }}>
    <span className="sk-shot-photo" aria-hidden="true">{picture && <img src={previewUrl(picture)} alt="" />}</span>
    <span className="sk-shot-name">{name}</span>
    {develop !== undefined && !native && <span className="sk-shot-name">{CHART_TEXTS.developFirst}</span>}
  </button>;
}

function ChoosePhoto({ onChoose }: { onChoose: (photo: Photo, preview: string | null) => void }) {
  const active = useWindowQuery(reads.activeSession()).data;
  const sessionId = active?.id ?? null;
  const view = useWindowQuery({ ...reads.sessionView(sessionId ?? 0), enabled: sessionId !== null }).data;
  const photos = view?.photos ?? [];
  return <>
    <p className="sk-dialog-note">{CHART_TEXTS.choose}</p>
    {active === null && <p className="sk-dialog-note">{CHART_TEXTS.noSession}</p>}
    {sessionId !== null && view !== undefined && photos.length === 0 && <p className="sk-dialog-note">{CHART_TEXTS.noPhotos}</p>}
    {photos.length > 0 && <div className="sk-shot-grid" role="list" aria-label="Photos of this session">
      {photos.map((photo, index) => <PhotoChoice key={photo.id} photo={photo} index={index} onChoose={onChoose} />)}
    </div>}
  </>;
}

/** The largest box of the picture's proportions inside the stage, centred (the picture is drawn there). */
function fitBox(stage: { width: number; height: number }, source: Frame): Box | null {
  if (stage.width <= 0 || stage.height <= 0 || source.w <= 0 || source.h <= 0) return null;
  const scale = Math.min(stage.width / source.w, stage.height / source.h);
  const [width, height] = [source.w * scale, source.h * scale];
  return { left: (stage.width - width) / 2, top: (stage.height - height) / 2, width, height };
}

/**
 * Step 2: the chart photo's preview (the source frame scaled) with the four handles (NE17's control) and the 24
 * sampling squares that follow them. Handle 1 is patch 1 (dark skin), then clockwise: patch 6, 24, 19. The arrow keys
 * move the focused handle by a pixel (Shift: ten).
 */
function PlaceCorners({ preview, source, onSource, corners, onCorners }: {
  preview: string | null;
  /** The preview's size once it has loaded (kept by the dialog, so Place again needs no second load). */
  source: Frame | null;
  onSource: (source: Frame) => void;
  corners: Quad;
  onCorners: (corners: Quad) => void;
}) {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const [stage, setStage] = useState<{ left: number; top: number; width: number; height: number } | null>(null);
  const measure = useCallback(() => {
    const rect = stageRef.current?.getBoundingClientRect();
    if (rect) setStage({ left: rect.left, top: rect.top, width: rect.width, height: rect.height });
  }, []);
  useEffect(() => {
    measure();
    window.addEventListener('resize', measure);
    return () => window.removeEventListener('resize', measure);
  }, [measure]);
  const box = stage && source ? fitBox(stage, source) : null;
  const valid = source ? validatePoints({ points: corners, aspect: 1 }, source) : undefined;
  const keys = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const index = Number((document.activeElement as HTMLElement | null)?.dataset.index);
    if (!box || !Number.isInteger(index) || index < 0 || index > 3) return;
    const step = event.shiftKey ? 10 : 1;
    const delta = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[event.key];
    if (!delta) return;
    event.preventDefault();
    onCorners(movedPoint(corners, index, delta[0], delta[1], box) as Quad);
  };
  return <>
    <p className="sk-dialog-note">{CHART_TEXTS.instruction}</p>
    <p className="sk-dialog-note">{CHART_TEXTS.instructionDetail}</p>
    <div ref={stageRef} className="chart-stage" aria-label="Chart photo" onKeyDown={keys}
      style={{ position: 'relative', width: '100%', height: 320, overflow: 'hidden', borderRadius: 8, background: 'var(--sk-stage)', touchAction: 'none', userSelect: 'none' }}>
      {preview && <img src={previewUrl(preview)} alt="" draggable={false}
        style={{ position: 'absolute', maxWidth: 'none', pointerEvents: 'none', visibility: box ? undefined : 'hidden', ...(box ?? {}) }}
        onLoad={event => {
          const image = event.currentTarget;
          if (image.naturalWidth > 0 && image.naturalHeight > 0) onSource({ w: image.naturalWidth, h: image.naturalHeight });
          measure();
        }} />}
      {box && stage && <>
        <svg className="perspective-lines chart-squares" aria-hidden>
          {patchSquares(corners).map((square, n) => <polygon key={n} className="chart-square" data-patch={n + 1}
            points={square.map(([x, y]) => `${box.left + x * box.width},${box.top + y * box.height}`).join(' ')}
            style={{ fill: 'none', stroke: 'var(--color-bg)', strokeWidth: 1, filter: 'drop-shadow(0 0 1px var(--color-text))' }} />)}
        </svg>
        <FourPointHandles box={box} points={corners} onChange={points => onCorners(points as Quad)} valid={valid} origin={stage} />
      </>}
    </div>
  </>;
}

/** Step 3: mean and max ΔE, the line against the target, and the 24 patches (MC-ND16 §A.5). */
function MeasureResult({ result }: { result: ChartResult }) {
  const within = result.mean !== null && result.max !== null && result.mean <= TARGET.mean && result.max <= TARGET.max;
  return <>
    <p className="sk-item-title" aria-label="Result">{`ΔE mean ${deltaE(result.mean)} · max ${deltaE(result.max)}`}</p>
    <p className="sk-dialog-note">{within ? CHART_TEXTS.within : CHART_TEXTS.above}</p>
    <ChartPatches result={result} />
    <p className="sk-dialog-note">Each patch: the chart's reference colour, then the measured one after calibration, and their ΔE.</p>
  </>;
}

/**
 * NE19 task 2, 3 (book `10K` §What the photographer gets 5, §Design 4; `10M` MC-ND16 §A.1, §A.5): **Calibrate from
 * chart**. (1) Choose the chart photo among the open session's native photos; (2) place the four corners on its
 * preview, the 24 sampling squares following them; (3) **Measure** (`chartMeasure`, nothing stored) shows mean and max
 * ΔE, the target line and the 24 patches; **Save as this camera's baseline** (`chartConfirm(token)`) saves it, closes
 * the dialog and says so; **Place again** returns to step 2. Closing without saving confirms nothing.
 */
export function ChartDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const [step, setStep] = useState<Step>({ kind: 'choose' });
  const [corners, setCorners] = useState<Quad>(DEFAULT_POINTS);
  const [source, setSource] = useState<Frame | null>(null);
  const [refusal, setRefusal] = useState<{ message: string; hint?: string } | null>(null);
  const [working, setWorking] = useState(false);
  useEffect(() => {
    if (!open) return;
    setStep({ kind: 'choose' });
    setCorners(DEFAULT_POINTS);
    setSource(null);
    setRefusal(null);
    setWorking(false);
  }, [open]);

  const choose = (photo: Photo, preview: string | null) => {
    setCorners(DEFAULT_POINTS);
    setSource(null);
    setRefusal(null);
    setStep({ kind: 'place', photo, preview });
  };
  const measure = async () => {
    if (step.kind !== 'place') return;
    setRefusal(null);
    setWorking(true);
    try {
      const result = await chartMeasure(step.photo.id, corners.map(([x, y]) => [x, y]) as ChartCorners, CHART_EDITION);
      setStep({ kind: 'result', photo: step.photo, preview: step.preview, result });
    } catch (error) {
      setRefusal(codeOf(error) === 'perspective_invalid'
        ? { message: CHART_TEXTS.perspectiveInvalid, hint: CHART_TEXTS.perspectiveInvalidHint }
        : { message: (error as Error).message });
      setStep({ kind: 'place', photo: step.photo, preview: step.preview });
    } finally {
      setWorking(false);
    }
  };
  const save = async () => {
    if (step.kind !== 'result') return;
    setRefusal(null);
    setWorking(true);
    try {
      const saved = await chartConfirm(step.result.token);
      baselineAnswered(saved);
      onOpenChange(false);
      toast.success(CHART_TEXTS.saved);
    } catch (error) {
      setRefusal({ message: (error as Error).message });
    } finally {
      setWorking(false);
    }
  };
  const placeAgain = () => {
    if (step.kind !== 'result') return;
    setRefusal(null);
    setStep({ kind: 'place', photo: step.photo, preview: step.preview });
  };

  const cancel = <QuietButton onClick={() => onOpenChange(false)}>Cancel</QuietButton>;
  const footer = step.kind === 'choose'
    ? cancel
    : step.kind === 'place'
      ? <>
        <QuietButton onClick={() => { setRefusal(null); setStep({ kind: 'choose' }); }}>Back</QuietButton>
        {cancel}
        <PrimaryButton disabled={working} onClick={() => { void measure(); }}>{working ? CHART_TEXTS.measuring : CHART_TEXTS.measure}</PrimaryButton>
      </>
      : <>
        <QuietButton onClick={placeAgain}>{CHART_TEXTS.placeAgain}</QuietButton>
        {cancel}
        <PrimaryButton disabled={working} onClick={() => { void save(); }}>{CHART_TEXTS.save}</PrimaryButton>
      </>;
  return <Dialog open={open} onOpenChange={onOpenChange} title={CHART_TEXTS.title} footer={footer}>
    {step.kind === 'choose' && <ChoosePhoto onChoose={choose} />}
    {step.kind === 'place' && <PlaceCorners preview={step.preview} source={source} onSource={setSource} corners={corners} onCorners={setCorners} />}
    {step.kind === 'result' && <MeasureResult result={step.result} />}
    {refusal && <div role="alert">
      <p className="sk-page-alert">{refusal.message}</p>
      {refusal.hint && <p className="sk-dialog-note">{refusal.hint}</p>}
    </div>}
  </Dialog>;
}
