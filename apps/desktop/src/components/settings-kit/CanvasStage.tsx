import type { CSSProperties, ReactNode } from 'react';
import { PrimaryButton } from './buttons';

/** A visual work area: the rounded, chequered stage with its tools at the top right and a hint line at the bottom
 *  left. `ready` shows the `children` (sized from `aspect` so the drawing is always fully visible, LY); `generating` a spinner with
 *  a title and the cost line; `failed` the reason and "Try again"; `empty` only the hint. */
export function CanvasStage({ state, hint, title, costLine, reason, onRetry, tools, children, aspect }: {
  state: 'empty' | 'generating' | 'failed' | 'ready';
  /** The drawing's width ÷ height (the default is the design's 800 × 520); wider than 1.8:1 gets the wider limit (LY). */
  aspect?: number;
  hint?: string;
  title?: string;
  costLine?: string;
  reason?: string;
  onRetry?: () => void;
  tools?: ReactNode;
  children?: ReactNode;
}) {
  const sized = aspect && Number.isFinite(aspect) && aspect > 0
    ? { '--sk-canvas-aspect': String(aspect), ...(aspect > 1.8 ? { '--sk-canvas-max': '1080px' } : {}) } as CSSProperties : undefined;
  return <div className="sk-canvas-stage" data-state={state} style={sized}>
    {state === 'ready' && <>
      <div className="sk-canvas-frame">{children}</div>
      {tools !== undefined && <div className="sk-canvas-tools">{tools}</div>}
    </>}
    {state === 'generating' && <div className="sk-canvas-message" role="status">
      <span className="sk-canvas-spinner" aria-hidden="true" />
      {title && <p className="sk-canvas-title">{title}</p>}
      {costLine && <p className="sk-canvas-cost">{costLine}</p>}
    </div>}
    {state === 'failed' && <div className="sk-canvas-message">
      {reason && <p className="sk-canvas-reason" role="alert">{reason}</p>}
      {onRetry && <PrimaryButton onClick={onRetry}>Try again</PrimaryButton>}
    </div>}
    {(state === 'ready' || state === 'empty') && hint && <p className="sk-canvas-hint">{hint}</p>}
  </div>;
}
