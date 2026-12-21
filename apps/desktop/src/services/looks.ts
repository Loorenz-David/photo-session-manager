/**
 * NE10 (master plan §4.8; book `10K` §Design 4, MC-ND7; `10M` MC-ND8 §1, §4, MC-ND17): Settings › Looks. Three reads
 * (through `lib/query` only: `qk.looks()`, `qk.look(id)`, `qk.baselines()`; `looks_changed` invalidates the looks) and
 * the look writes. Each write answers the look as `looksList` shows it and is announced by `looks_changed`.
 */
import {
  commands,
  type BaselineDto_Serialize,
  type ChartResultDto,
  type DevelopChangesDto,
  type DevelopLayerDto,
  type LookDetailDto_Serialize,
  type LookViewDto_Serialize,
} from './bindings';
import { unwrap } from './sessions';

/**
 * One look: its newest revision (`rev`, three layers), `matched` (`none`, `fitted`, `fitted_on_earlier_version` = "Fitted
 * on an earlier version of this look"), where it is used (template shots, rules, Settings; how many photos) and its
 * reference photo.
 */
export type LookView = LookViewDto_Serialize;
/** A look with its reference photo: the Original and the addresses of Before / After (`develop_rendered` follows). */
export type LookDetail = LookDetailDto_Serialize;
/** One camera's newest baseline (the Camera baseline card). */
export type Baseline = BaselineDto_Serialize;
/** NE18: one chart measurement (ΔE2000 mean, max and per patch), held under `token` until confirmed. */
export type ChartResult = ChartResultDto;
/** NE18: the outer corners of the chart's 24-patch area as fractions of the photo: patch 1, 6, 24, 19 as seen. */
export type ChartCorners = [[number, number], [number, number], [number, number], [number, number]];

/** `looks_list` (READ, `qk.looks()`): every look not removed. */
export async function looksList(): Promise<LookView[]> { return unwrap(await commands.looksList()); }

/** `look_get` (READ, `qk.look(id)`): the look and its reference photo's Before / After, rendered on the lane. */
export async function lookGet(id: number): Promise<LookDetail> { return unwrap(await commands.lookGet(id)); }

/** `baselines_list` (READ, `qk.baselines()`): each camera's newest baseline. */
export async function baselinesList(): Promise<Baseline[]> { return unwrap(await commands.baselinesList()); }

/** `look_create` (ACTION): a new look, empty or holding look `from`'s layers. */
export async function lookCreate(name: string, from: number | null): Promise<LookView> { return unwrap(await commands.lookCreate(name, from)); }

/** `look_rename` (ACTION): the name only; nothing re-renders. */
export async function lookRename(id: number, name: string): Promise<LookView> { return unwrap(await commands.lookRename(id, name)); }

/** `look_save` (ACTION): `changes` on `layer` as a new revision (`matched` kept); the photos following it re-render. */
export async function lookSave(id: number, layer: DevelopLayerDto, changes: DevelopChangesDto): Promise<LookView> {
  return unwrap(await commands.lookSave(id, layer, changes));
}

/** `look_duplicate` (ACTION): "<name> copy". */
export async function lookDuplicate(id: number): Promise<LookView> { return unwrap(await commands.lookDuplicate(id)); }

/** `look_remove` (ACTION): refused with `look_in_use` while a template shot, a rule, Settings or a photo names it. */
export async function lookRemove(id: number): Promise<void> { unwrap(await commands.lookRemove(id)); }

/** `look_set_reference` (ACTION): the photo Before / After and Match use (`null` clears it). */
export async function lookSetReference(id: number, photoId: number | null): Promise<LookView> {
  return unwrap(await commands.lookSetReference(id, photoId));
}

/** `look_match` (ACTION, MC-ND17): Match to an approved picture of the reference photo; `not_same_photo` refuses another photo. */
export async function lookMatch(id: number, approvedPath: string): Promise<LookView> { return unwrap(await commands.lookMatch(id, approvedPath)); }

/** `look_clear_match` (ACTION): a new revision without `matched`. */
export async function lookClearMatch(id: number): Promise<LookView> { return unwrap(await commands.lookClearMatch(id)); }

/**
 * `chart_measure` (ACTION, NE18, MC-ND16 §A): measures the chart in the photo (`edition` `"2014"`); nothing is stored.
 * `perspective_invalid` for unusable corners.
 */
export async function chartMeasure(photoId: number, corners: ChartCorners, edition: string): Promise<ChartResult> {
  return unwrap(await commands.chartMeasure(photoId, corners, edition));
}

/** `chart_confirm` (ACTION, NE18): the measurement becomes the camera's new baseline; announced by `looks_changed`. */
export async function chartConfirm(token: string): Promise<Baseline> { return unwrap(await commands.chartConfirm(token)); }
