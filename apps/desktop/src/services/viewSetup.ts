import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import {
  commands, type ConfirmedDto_Serialize, type DraftPatchDto_Deserialize, type ExampleLineDto_Serialize, type ExampleSourceDto_Deserialize,
  type ExampleSourceDto_Serialize, type LineDraftDto_Serialize, type NewDraftDto_Deserialize, type OutlineDto, type ViewExampleDto_Serialize,
  type AssistantStatusDto, type SetupAnswerDto_Deserialize,
  type TryCandidateDto, type TryResultDto, type CrossingDto,
} from './bindings';
import { unwrap } from './sessions';

/** VA3a (master_plan_settings.md §4.6): a view's example drawing (EX), its free sources, its outline (SN), the guide's
 *  lines on it (OE) and the line drafts (DR), as the Views page reads and writes them. */
export type ViewExample = ViewExampleDto_Serialize;
export type ExampleSource = ExampleSourceDto_Serialize;
export type Outline = OutlineDto;
export type ExampleLine = ExampleLineDto_Serialize;
export type LineDraft = LineDraftDto_Serialize;
export type NewDraft = NewDraftDto_Deserialize;
export type DraftPatch = DraftPatchDto_Deserialize;
export type Confirmed = ConfirmedDto_Serialize;
export type AssistantStatus = AssistantStatusDto;
export type SetupAnswer = SetupAnswerDto_Deserialize;
export type TryCandidate = TryCandidateDto;
export type TryResult = TryResultDto;
/** XG8 (CR40): two lines that cross on a drawing, the one whose guide lines are cut first. */
export type Crossing = CrossingDto;

export async function viewExampleGet(viewId: number, containerId: number) { return unwrap(await commands.viewExampleGet(viewId, containerId)); }
export async function viewExampleSources(itemType: string, viewId: number | null, containerId: number) { return unwrap(await commands.viewExampleSources(itemType, viewId, containerId)); }
export async function viewExampleMake(viewId: number, containerId: number) { return unwrap(await commands.viewExampleMake(viewId, containerId)); }
export async function viewExampleUse(viewId: number, containerId: number, source: ExampleSourceDto_Deserialize) { return unwrap(await commands.viewExampleUse(viewId, containerId, source)); }
export async function viewExampleOutline(viewId: number, containerId: number) { return unwrap(await commands.viewExampleOutline(viewId, containerId)); }
export async function viewLinesOnExample(viewId: number, setId: number | null) { return unwrap(await commands.viewLinesOnExample(viewId, setId)); }
export async function viewExampleCrossings(viewId: number, setId: number | null) { return unwrap(await commands.viewExampleCrossings(viewId, setId)); }
export async function viewExampleRender(viewId: number, setId: number | null, highlight: number | null) { return unwrap(await commands.viewExampleRender(viewId, setId, highlight)); }
export async function viewDrafts(viewId: number, setId: number | null) { return unwrap(await commands.viewDrafts(viewId, setId)); }
export async function viewDraftAdd(viewId: number, setId: number | null, draft: NewDraftDto_Deserialize) { return unwrap(await commands.viewDraftAdd(viewId, setId, draft)); }
export async function viewDraftUpdate(id: number, patch: DraftPatchDto_Deserialize) { return unwrap(await commands.viewDraftUpdate(id, patch)); }
export async function viewDraftRemove(id: number) { unwrap(await commands.viewDraftRemove(id)); }
export async function viewDraftConfirm(id: number) { return unwrap(await commands.viewDraftConfirm(id)); }
export async function viewLineMove(viewId: number, setId: number | null, dimensionId: number, a: { x: number; y: number; words?: string | null }, b: { x: number; y: number; words?: string | null }) { return unwrap(await commands.viewLineMove(viewId, setId, dimensionId, a, b)); }
export async function viewAssistantStatus() { return unwrap(await commands.viewAssistantStatus()); }
export async function viewSetupAsk(draftId: number) { return unwrap(await commands.viewSetupAsk(draftId)); }
export async function viewSetupAnswer(draftId: number, answer: SetupAnswer) { return unwrap(await commands.viewSetupAnswer(draftId, answer)); }
export async function viewSetupByHand(draftId: number) { return unwrap(await commands.viewSetupByHand(draftId)); }
export async function viewSetupFix(viewId: number, setId: number | null, dimensionId: number, illustrationId: number, at: { x: number; y: number; words?: string | null }) { return unwrap(await commands.viewSetupFix(viewId, setId, dimensionId, illustrationId, at)); }
export async function viewTryCandidates(viewId: number, setId: number | null) { return unwrap(await commands.viewTryCandidates(viewId, setId)); }
export async function viewTryOn(viewId: number, setId: number | null, illustrationIds: number[]) { return unwrap(await commands.viewTryOn(viewId, setId, illustrationIds)); }

export async function onGuideExampleChanged(handler: (viewId: number, containerId: number) => void): Promise<UnlistenFn> {
  return listen<{ view_id: number; container_id: number }>('guide_example_changed', event => handler(event.payload.view_id, event.payload.container_id));
}
export async function onGuideDraftsChanged(handler: (viewId: number) => void): Promise<UnlistenFn> {
  return listen<{ view_id: number }>('guide_drafts_changed', event => handler(event.payload.view_id));
}
