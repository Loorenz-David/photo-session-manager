import { toast } from 'sonner';
import { cleanupSetEnabled, cleanupSetEvening, type CleanupView } from '@/services/studio';
import { cleanupAnswered, summaryText } from './useCleanup';

type Props = {
  photoId: number;
  /** The photo's clean-up as decided (`undefined` while it is read). */
  cleanup: CleanupView | undefined;
  /** The photo is natively developed (clean-up exists only then). */
  native: boolean;
  /** The photo is a Condition photo (never cleaned). */
  condition: boolean;
  /** Show changes / Show clean-up (H) is on. */
  showing: boolean;
  onShowChanges: () => void;
  /** Mark roller mode is on. */
  marking: boolean;
  onMarkRoller: () => void;
  /** The active set has a roller kind to mark with. */
  canMark: boolean;
};

const failed = (what: string) => (error: unknown) => toast.error(`${what}: ${(error as Error)?.message ?? String(error)}`);

function Switch({ label, on, disabled, onChange }: { label: string; on: boolean; disabled: boolean; onChange: (on: boolean) => void }) {
  return <button type="button" role="switch" className="cleanup-switch" aria-label={label} aria-checked={on} data-on={on || undefined} disabled={disabled} onClick={() => onChange(!on)}>
    <span className="cleanup-switch-knob" aria-hidden />
  </button>;
}

/**
 * SC9 Task 1 (book `10L` §Design, §What the photographer gets 4, SR14; `10K_editor.dc.html`): the clean-up block of the
 * open Look section — the summary, the Clean-up switch, Show changes, Mark roller and the Even background line with the
 * photo's own switch ("Use the studio setting" while the photo overrides the set). A Condition photo and a Capture One
 * photo show it with every control disabled.
 */
export function CleanupBlock({ photoId, cleanup, native, condition, showing, onShowChanges, marking, onMarkRoller, canMark }: Props) {
  const able = native && !condition && cleanup !== undefined;
  const summary = cleanup || condition || !native
    ? summaryText({ enabled: cleanup?.enabled ?? false, status: cleanup?.status ?? null, reasons: cleanup?.reasons ?? [], found: cleanup?.found ?? [], evening: cleanup?.evening ?? false, condition, native })
    : '';
  const override = cleanup?.even_override ?? null;
  return (
    <div className="cleanup-block" aria-label="Clean-up" role="group">
      <div className="cleanup-head">
        <span className="cleanup-title">Clean-up</span>
        <Switch label="Clean-up" on={able && cleanup.enabled} disabled={!able}
          onChange={on => { cleanupSetEnabled(photoId, on).then(cleanupAnswered, failed('Clean-up not changed')); }} />
      </div>
      <span className="cleanup-summary" data-testid="cleanup-summary">{summary}</span>
      <div className="cleanup-actions">
        <button type="button" className="compose-tool" aria-pressed={showing} data-on={showing || undefined} disabled={!able} onClick={onShowChanges}>Show changes</button>
        <button type="button" className="compose-tool" aria-pressed={marking} data-on={marking || undefined} disabled={!able || !canMark}
          title={able && !canMark ? 'Add a roller kind in Settings › Studio set first' : undefined} onClick={onMarkRoller}>Mark roller</button>
      </div>
      <div className="cleanup-even">
        <span className="cleanup-even-label">Even background <span className="cleanup-even-source">· {override === null ? 'studio setting' : 'this photo'}</span></span>
        <Switch label="Even background" on={cleanup?.evening ?? false} disabled={!able}
          onChange={on => { cleanupSetEvening(photoId, on).then(cleanupAnswered, failed('Even background not changed')); }} />
      </div>
      {able && override !== null && (
        <button type="button" className="cleanup-link" onClick={() => { cleanupSetEvening(photoId, null).then(cleanupAnswered, failed('Even background not changed')); }}>
          Use the studio setting
        </button>
      )}
    </div>
  );
}
