import { Contrast, Loader2 } from 'lucide-react';
import type { SourceTag, ViewMode } from './useWorkspaceState';

type TogglePillProps = { mode: ViewMode; processing: boolean; onToggle: () => void; tag?: SourceTag | null };

/**
 * NE5 (book `10K` §Design 3): the source tag after "Adjusted": the rendering shown ("Native" or "Capture One"). With both
 * renderings it is a button that switches which one the window shows; with one it is plain text. Dimmed while Original
 * is shown (a click then does nothing).
 */
export function SourceTagView({ tag, dimmed = false }: { tag: SourceTag; dimmed?: boolean }) {
  const { label, onSwitch } = tag;
  if (!onSwitch) return <span className="source-tag" aria-disabled={dimmed || undefined}>{label}</span>;
  return (
    <button
      type="button"
      className="source-tag"
      aria-label={label === 'Native' ? 'Show the Capture One rendering' : 'Show the native rendering'}
      aria-disabled={dimmed || undefined}
      onClick={() => { if (!dimmed) onSwitch(); }}
    >
      {label}
    </button>
  );
}

/** Original/Adjusted pill (ch06): one per session view, Space toggles; a spinner while the adjusted render is pending. */
export function TogglePill({ mode, processing, onToggle, tag = null }: TogglePillProps) {
  return (
    <span className="toggle-pill-group">
      <button
        type="button"
        className="toggle-pill"
        aria-pressed={mode === 'original'}
        aria-label={mode === 'adjusted' ? 'Showing adjusted, switch to original (Space)' : 'Showing original, switch to adjusted (Space)'}
        onClick={onToggle}
      >
        {processing ? <Loader2 className="toggle-spinner" role="status" aria-label="Processing" /> : <Contrast aria-hidden />}
        <span>{mode === 'adjusted' ? 'Adjusted' : 'Original'}</span>
      </button>
      {tag && <SourceTagView tag={tag} dimmed={mode === 'original'} />}
    </span>
  );
}
