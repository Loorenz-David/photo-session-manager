import { toast } from 'sonner';
import type { RunAction } from '@/lib/measuring/run';
import { addToRunLane, type RunLaneTransport } from '@/lib/measuring/useRunLane';
import { measuringChanged } from '@/lib/query/bridge';
import {
  measuringBack, measuringChoose, measuringContinue, measuringCount, measuringDone, type MeasuringSnapshot, measuringStartOver, measuringType,
} from '@/services/measuring';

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
 * DS13 (10I MC-MT19): the names a refused Open session gives (`values_missing`, its `labels`), or `null` for any other
 * refusal.
 */
export function refusedNames(error: unknown): string | null {
  if (errorCode(error) !== 'values_missing') return null;
  const labels = (error as { data?: Record<string, string> }).data?.labels;
  return typeof labels === 'string' && labels !== '' ? labels : null;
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

/** MTC3: one run action sent to the Mac's command (the lane's request id is not carried: the Mac's commands take none). */
export function sendRunAction(runId: number, action: RunAction): Promise<MeasuringSnapshot> {
  switch (action.kind) {
    case 'choose': return measuringChoose(runId, action.key, action.entry);
    case 'type': return measuringType(runId, action.key, action.entry, action.text);
    case 'count': return measuringCount(runId, action.key, action.count);
    case 'continue': return measuringContinue(runId);
    case 'back': return measuringBack(runId);
    case 'done': return measuringDone(runId);
    case 'start_over': return measuringStartOver(runId);
  }
}

/**
 * MTC3 (book 10I §Corrections 7): the popup's lane transport for run `runId` (`useRunLane`): the answer is kept as the
 * `measuring_changed` message is; a refusal is a toast with the backend's text (the lane puts the stored state back).
 */
export function macRunTransport(runId: number): RunLaneTransport {
  return {
    send: action => sendRunAction(runId, action),
    keep: measuringChanged,
    refused: (_, error) => { toast.error(errorText(error)); },
  };
}

/**
 * MTC3: a run action of the popup, through the run's lane (`measuring:<run_id>`, kept by `DimensionsStep`) so it shows
 * at once; without a lane in use (Properties) it is sent as before (`runAction`).
 */
export function runLaneAction(runId: number, action: RunAction): void {
  if (!addToRunLane(runId, action)) void runAction(() => sendRunAction(runId, action));
}
