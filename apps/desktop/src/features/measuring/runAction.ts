import { toast } from 'sonner';
import { measuringChanged } from '@/lib/query/bridge';
import type { MeasuringSnapshot } from '@/services/measuring';

/** A refusal's text (a `CommandError` carries the backend's sentence as its message). */
export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A refusal's code (`run_changed`, `invalid_number`, …), when the error carries one. */
export function errorCode(error: unknown): string | null {
  const code = (error as { code?: unknown } | null)?.code;
  return typeof code === 'string' ? code : null;
}

/**
 * A run action (MC-MT6): its answer is the whole snapshot, kept the way the `measuring_changed` message is (the highest
 * `rev` wins, MC-MT11), so the popup shows the result at once; a refusal is a toast with the backend's text.
 */
export function runAction(call: () => Promise<MeasuringSnapshot>): Promise<boolean> {
  return call().then(
    snapshot => {
      measuringChanged(snapshot);
      return true;
    },
    error => {
      toast.error(errorText(error));
      return false;
    },
  );
}
