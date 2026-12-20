import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type DevelopSourceDto, type DevelopViewDto_Deserialize } from './bindings';
import { unwrap } from './sessions';

/** NE5 (master plan §4.8): where a photo's pixels come from (MC-ND14). */
export type DevelopSource = DevelopSourceDto;
/** NE5: the photo's own source and its two Adjusted renderings (the native one only while current, MC-ND10 §2). */
export type DevelopView = DevelopViewDto_Deserialize;

/** `develop_get` (READ, `qk.develop(photoId)`). */
export async function developGet(photoId: number): Promise<DevelopView> { return unwrap(await commands.developGet(photoId)); }

/** `develop_changed {photo_id}`: the photo's native rendering changed (the bridge invalidates `qk.develop(id)`). */
export async function onDevelopChanged(handler: (photoId: number) => void): Promise<UnlistenFn> {
  return listen<{ photo_id: number }>('develop_changed', event => handler(event.payload.photo_id));
}
