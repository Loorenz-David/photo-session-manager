import { reads, useWindowQuery } from '@/lib/query';
import { measuringWindowLoaded } from '@/services/measuring';
import { MeasuringPopup } from './MeasuringPopup';

/**
 * MT2·U1 (`master_plan_tape.md` §4.7, MC-MT6, MC-MT11): mounted once in `App`. The popup shows while the window's kept
 * snapshot has a run that the Mac views (`views.mac`), so it follows the Mac view the backend holds: opened by the tape
 * button, closed by ×, Done, a session switch or any other close (the snapshot's `run` empties; nothing is toasted).
 */
export function MeasuringHost() {
  const run = useWindowQuery(reads.measuring()).data?.run ?? null;
  if (!run || !run.views.mac) return null;
  return <MeasuringPopup key={run.run_id} run={run} />;
}

let windowLoadedSent = false;

/**
 * MC-MT6 (inventory decision): a window that loads detaches a Mac view left by an earlier load. Told once per load of
 * the window's script, however often `App` mounts (React's StrictMode mounts it twice in development).
 */
export function measuringWindowLoadedOnce(): void {
  if (windowLoadedSent) return;
  windowLoadedSent = true;
  measuringWindowLoaded().catch(() => undefined);
}
