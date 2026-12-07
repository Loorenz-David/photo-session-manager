import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type HistoryOutcomeDto_Serialize, type HistoryStateDto_Serialize } from './bindings';
import { unwrap } from './sessions';

export type HistoryState = HistoryStateDto_Serialize;
export type HistoryOutcome = HistoryOutcomeDto_Serialize;
export type HistoryChanged = HistoryState & { session_id: number };
export type EditMenuEvent = { action: 'undo' | 'redo' };

export async function historyGet(sessionId: number): Promise<HistoryState> {
  return unwrap(await commands.historyGet(sessionId));
}
/** IA11: undo and redo answer the session's revision; `requestId` (IA3) makes a repeat act once. */
export async function historyUndo(sessionId: number, requestId?: string): Promise<HistoryOutcome> {
  return unwrap(await commands.historyUndo(sessionId, requestId ?? null));
}
export async function historyRedo(sessionId: number, requestId?: string): Promise<HistoryOutcome> {
  return unwrap(await commands.historyRedo(sessionId, requestId ?? null));
}
export async function editMenuSet(undo: string | null, redo: string | null): Promise<void> {
  unwrap(await commands.editMenuSet(undo, redo));
}
export async function onHistoryChanged(handler: (state: HistoryChanged) => void): Promise<UnlistenFn> {
  return listen<HistoryChanged>('history_changed', event => handler(event.payload));
}
export async function onEditMenu(handler: (event: EditMenuEvent) => void): Promise<UnlistenFn> {
  return listen<EditMenuEvent>('edit_menu', event => handler(event.payload));
}
