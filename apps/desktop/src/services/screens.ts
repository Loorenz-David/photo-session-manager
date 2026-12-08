import { commands } from './bindings';

/** A screen reports its first data-bearing render without waiting for the Mac. */
export function screenShown(
  screen: 'sessions' | 'session' | 'details',
  id: number | null,
  ms: number,
  from: 'kept' | 'read',
): void {
  try {
    void commands.screenShown(screen, id, Math.max(0, Math.round(ms)), from).catch(() => undefined);
  } catch {
    // Reporting never delays or breaks a screen.
  }
}
