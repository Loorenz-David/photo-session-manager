import { useState, type ReactNode } from 'react';
import { CanvasStage, Menu, PrimaryButton, QuietButton, Segmented } from '@/components/settings-kit';
import type { GuideShot } from '@/services/dimensionGuide';
import { illustrationUrl } from '@/services/illustrations';
import { previewUrl } from '@/services/sessions';
import type { ExampleSource, ViewExample } from '@/services/viewSetup';
import { exampleReason, shotLabel, sourceWords, type GuideView } from './words';

/** What the stage shows of a ready example: the drawing with its lines, or the shot's photo (VA-D8 (b)). */
export type Showing = 'drawing' | 'shot';

const HINT = 'Drag across the drawing where a measurement belongs. Rough is fine.';

/**
 * The Views page's stage (book 08E VA-D7–VA-D9, VA-D19; master_plan_settings.md §4.9, §5 EX): the view's example
 * drawing in each of its states. Making: the spinner with what it costs. Failed: the reason and "Try again". Ready:
 * the drawing in a box of exactly its shape (`aspect`), the page's line layer over it (`children`), and the tools:
 * what the check noted, "Redraw example · about 3¢", the page's own tools, "Drawing / Shot". No example yet (a view
 * made before example drawings, or a shot never drawn): the shot's photo with "Make the example drawing (about 3¢)"
 * and the free drawings on offer; nothing is made by itself (EX.6).
 */
export function ViewCanvas({ view, shot, example, sources, aspect, showing, onShowing, onMake, onUse, tools, children, boxRef, drawable = false, onBoxPointerDown }: {
  view: GuideView;
  /** The view's shot, or `null` when it has none. */
  shot: GuideShot | null;
  /** The example of the view's shot: `undefined` while it is read, `null` when there is none. */
  example: ViewExample | null | undefined;
  /** EX.2: the free drawings this view could use (asked only while it has no example). */
  sources: readonly ExampleSource[];
  /** The drawing's width ÷ height. */
  aspect?: number;
  showing: Showing;
  onShowing: (showing: Showing) => void;
  /** Make, Redraw and Try again: the paid call (EX.4). */
  onMake: () => void;
  onUse: (source: ExampleSource) => void;
  /** The page's own tools, between Redraw and Drawing / Shot ("As published"). */
  tools?: ReactNode;
  /** The line layer, over the drawing. */
  children?: ReactNode;
  /** The drawing's box: pointer positions and the layer's size come from it. */
  boxRef?: (box: HTMLDivElement | null) => void;
  /** The box takes a drag as a new line (the crosshair). */
  drawable?: boolean;
  onBoxPointerDown?: (event: React.PointerEvent<HTMLDivElement>) => void;
}) {
  // The photo's own shape, when the photo is what the box holds.
  const [photoAspect, setPhotoAspect] = useState<number | undefined>(undefined);
  const photo = shot?.example_path
    ? <img className="sk-views-drawing sk-views-photo" src={previewUrl(shot.example_path)} alt={`${shotLabel(shot)} example photo`} draggable={false}
      onLoad={event => { const image = event.currentTarget; if (image.naturalWidth > 0 && image.naturalHeight > 0) setPhotoAspect(image.naturalWidth / image.naturalHeight); }} />
    : null;

  if (!shot) return <CanvasStage state="empty" hint="This view has no shot yet. Choose its shot in the header." />;
  if (example === undefined) return <CanvasStage state="empty" />;
  if (example === null) return <CanvasStage state="ready" aspect={photoAspect}
    tools={<>
      <PrimaryButton onClick={onMake}>Make the example drawing (about 3¢)</PrimaryButton>
      <Menu trigger="Use a drawing from a recent piece" items={sources.map((source, index) => ({ id: String(index), label: sourceWords(source) }))}
        onSelect={id => { const source = sources[Number(id)]; if (source) onUse(source); }}
        caption={sources.length === 0 ? 'No recent piece has a drawing from this shot yet.' : undefined} />
    </>}>
    <div className="sk-views-box">{photo}</div>
  </CanvasStage>;
  if (example.state === 'generating') return <CanvasStage state="generating" title="Making the example drawing…" costLine="About 3¢" />;
  if (example.state !== 'ready') return <CanvasStage state="failed" reason={`The example drawing could not be made: ${exampleReason(example.reason)}`} onRetry={onMake} />;

  const drawing = showing === 'drawing';
  return <CanvasStage state="ready" aspect={drawing ? aspect : photoAspect ?? aspect} hint={drawing ? HINT : undefined}
    tools={<>
      {example.reason && <span className="sk-canvas-note">The check noted: {example.reason}</span>}
      <QuietButton onClick={onMake}>Redraw example · about 3¢</QuietButton>
      {tools}
      <Segmented aria-label="Show" value={showing} options={[{ value: 'drawing', label: 'Drawing' }, { value: 'shot', label: 'Shot' }]} onChange={onShowing} />
    </>}>
    {drawing
      ? <div className="sk-views-box" ref={boxRef} data-testid="view-canvas" data-drawable={drawable ? 'true' : undefined} onPointerDown={onBoxPointerDown}>
        {example.drawing_path && <img className="sk-views-drawing" src={illustrationUrl(example.drawing_path)} alt={`${view.name} example drawing`} draggable={false} />}
        {children}
      </div>
      : <div className="sk-views-box">{photo}</div>}
  </CanvasStage>;
}
