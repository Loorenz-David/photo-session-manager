/**
 * MG1 (book 09D §4; `master_plan_manager.md` §4.6): Settings → Manager. The key goes in through `workKeySet` and never
 * comes back: the window only learns `key_stored`. `workSettingsGet` is a READ (through `lib/query`, key
 * `['work','settings']`); Test connection and the two lists are ON_DEMAND (fresh each time, never kept).
 */
import {
  commands,
  type PauseReasonDto,
  type PhotographerDto,
  type WorkSettingsDto_Serialize,
  type WorkSettingsPatchDto_Deserialize,
  type WorkTestDto_Serialize,
} from './bindings';
import { unwrap } from './sessions';

export type WorkSettings = WorkSettingsDto_Serialize;
export type WorkSettingsPatch = WorkSettingsPatchDto_Deserialize;
export type WorkTest = WorkTestDto_Serialize;
export type ManagerPhotographer = PhotographerDto;
export type ManagerPauseReason = PauseReasonDto;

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
