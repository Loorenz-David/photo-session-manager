import { QuietButton } from './buttons';
import type { SaveState, SaveStatusHandle } from './useSaveStatus';

const TEXT: Record<SaveState, string> = { idle: '', saving: 'Saving…', saved: 'Saved', undone: 'Undone', failed: 'Not saved' };

/** The page header's save status (§4.9 texts). Red only for a failed save, which also offers `Retry`. */
export function SaveStatus({ save }: { save: Pick<SaveStatusHandle, 'status' | 'retry'> }) {
  return <span className="sk-save-status" data-state={save.status}>
    <span role="status" className="sk-save-text">
      {save.status !== 'idle' && <span className="sk-save-dot" aria-hidden="true" />}
      {TEXT[save.status]}
    </span>
    {save.status === 'failed' && save.retry && <QuietButton onClick={save.retry}>Retry</QuietButton>}
  </span>;
}
