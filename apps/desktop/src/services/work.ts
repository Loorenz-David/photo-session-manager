/**
 * MG1 (book 09D §4; `master_plan_manager.md` §4.6): Settings → Manager. The key goes in through `workKeySet` and never
 * comes back: the window only learns `key_stored`. `workSettingsGet` is a READ (through `lib/query`, key
 * `['work','settings']`); Test connection and the two lists are ON_DEMAND (fresh each time, never kept).
 */
import {
  commands,
  type CorrectionDto_Serialize,
  type FoldDto,
  type FoldInputDto_Deserialize,
  type ItemDto_Serialize,
  type SupplierImageDto,
  type SupplierPickInputDto_Deserialize,
  type PauseReasonDto,
  type PhotographerDto,
  type SupplierSearchDto_Serialize,
  type WorkSettingsDto_Serialize,
  type WorkSettingsPatchDto_Deserialize,
  type WorkStateDto_Serialize,
  type WorkItemDto,
  type WorkTestDto_Serialize,
} from './bindings';
import { unwrap } from './sessions';

export type WorkSettings = WorkSettingsDto_Serialize;
export type WorkSettingsPatch = WorkSettingsPatchDto_Deserialize;
export type WorkTest = WorkTestDto_Serialize;
export type ManagerPhotographer = PhotographerDto;
export type ManagerPauseReason = PauseReasonDto;
export type WorkState = WorkStateDto_Serialize;
export type SupplierSearch = SupplierSearchDto_Serialize;
export type SupplierFoldInput = FoldInputDto_Deserialize;
export type SupplierFold = FoldDto;
export type SupplierPick = SupplierPickInputDto_Deserialize;
export type SupplierImage = SupplierImageDto;
export type WorkItem = WorkItemDto;
export type Correction = CorrectionDto_Serialize;

export async function workSettingsGet(): Promise<WorkSettings> {
  return unwrap(await commands.workSettingsGet());
}
export async function workSettingsSave(patch: WorkSettingsPatch): Promise<WorkSettings> {
  return unwrap(await commands.workSettingsSave(patch));
}
export async function workKeySet(key: string): Promise<WorkSettings> {
  return unwrap(await commands.workKeySet(key));
}
export async function workKeyClear(): Promise<WorkSettings> {
  return unwrap(await commands.workKeyClear());
}
export async function workTest(): Promise<WorkTest> {
  return unwrap(await commands.workTest());
}
export async function workWorkers(): Promise<ManagerPhotographer[]> {
  return unwrap(await commands.workWorkers());
}
export async function workPauseReasons(workerId: string): Promise<ManagerPauseReason[]> {
  return unwrap(await commands.workPauseReasons(workerId));
}
export async function workPhotographerSet(workerId: string | null): Promise<WorkSettings> {
  return unwrap(await commands.workPhotographerSet(workerId));
}

/** MG3: what the time indicator shows (a READ, key `['work','state']`; `work_changed` marks it changed). */
export async function workState(): Promise<WorkState> {
  return unwrap(await commands.workState());
}
/** MG3 (WR.1): the window's own capture target (`null`: none or Unassigned). Only recorded; nothing waits on Manager. */
export async function workTargetReport(sessionId: number | null): Promise<void> {
  unwrap(await commands.workTargetReport(sessionId));
}
/** MG3 (WR.2): the photographer touched the window (a key, a pointer or the wheel). */
export async function workInput(): Promise<void> {
  unwrap(await commands.workInput());
}
/** MG3: Continue (stopped in Manager) or Track here (continued on another device); one command (D3). */
export async function workContinue(): Promise<void> {
  unwrap(await commands.workContinue());
}
/** MG4 (MC-MG15 §4): Try again after Manager couldn't start. Only recorded; the backend sends the wake. */
export async function workWakeRetry(): Promise<void> {
  unwrap(await commands.workWakeRetry());
}
/** MG4 (MC-MG15 §2): Settings → Manager closed; Test connection stops waiting for Manager to wake. */
export async function workTestStop(): Promise<void> {
  unwrap(await commands.workTestStop());
}

/**
 * MG6 (09D §5, D11): Manager's items for the New session box's text (ON_DEMAND: only the asking dialog shows it). Under 3
 * characters it asks nothing (`hits: []`); `waking` means Manager is starting and `work_search_ready` follows. No hit
 * carries an address (`has_preview` / `has_swatch` only).
 */
export async function searchItemsSupplier(query: string): Promise<SupplierSearch> {
  return unwrap(await commands.itemsSearchSupplier(query));
}
/** MG6 (MC-MG15 §2): the New session dialog closed; its kept answer and images are dropped, a wait for Manager ends. */
export async function searchItemsSupplierStop(): Promise<void> {
  unwrap(await commands.itemsSearchSupplierStop());
}
/**
 * MG6 (MC-MG14 §2): which Manager hits fold into the box's Mac and shop rows (each row under the window's own key); the
 * rule lives once, in Rust. Pure: no call to Manager.
 */
export async function foldItemsSupplier(input: SupplierFoldInput): Promise<SupplierFold> {
  return unwrap(await commands.itemsSupplierFold(input));
}
/**
 * MG6 (MC-MG14 §4): a Manager hit's preview or swatch as a `data:` URL from the Mac's memory (`null` when the query is no
 * longer the kept one, or there is no image). Never a remote address.
 */
export async function itemsSupplierImage(query: string, supplierId: string, which: SupplierImage): Promise<string | null> {
  return unwrap(await commands.itemsSupplierImage(query, supplierId, which));
}
/** MG6 (MC-MG14 §3, card 5): pick a Manager hit — reuse, adopt or create the item, then its Manager link and barcode. */
export async function itemPickSupplier(input: SupplierPick): Promise<ItemDto_Serialize> {
  return unwrap(await commands.itemPickSupplier(input));
}

/** MG6 (09D §8): whether the session's ⋯ menu offers "Time on this item was wrong…" (a READ, key `['work','item',sessionId]`). */
export async function workItem(sessionId: number): Promise<WorkItem> {
  return unwrap(await commands.workItem(sessionId));
}
/** MG6 (09D §8): "Mark time as wrong" pressed: `done`, `no_time`, `waking`, `failed`, or `idle` (not answered yet). */
export async function workCorrect(sessionId: number): Promise<Correction> {
  return unwrap(await commands.workCorrect(sessionId));
}
/** MG6: the correction's state, after `work_changed` (fresh each time; only the dialog shows it). */
export async function workCorrectionGet(sessionId: number): Promise<Correction> {
  return unwrap(await commands.workCorrectionGet(sessionId));
}
/** MG6 (MC-MG15 §2): the correction dialog closed; nothing more is sent for it. */
export async function workCorrectionStop(sessionId: number): Promise<void> {
  unwrap(await commands.workCorrectionStop(sessionId));
}
