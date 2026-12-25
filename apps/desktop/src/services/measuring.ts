import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type SequenceDto, type SequenceFromDto, type MeasuringDrawingsDto_Deserialize, type MeasuringPropertiesDto, type MeasuringRunDto, type MeasuringSnapshotDto, type MeasuringStepDto, type TapeCandidateDto, type TapeStateDto } from './bindings';
import { unwrap } from './sessions';

/** MC-MT11's snapshot and MC-MT5's tape state: the generated mirrors of the Rust types. */
export type MeasuringSnapshot = MeasuringSnapshotDto;
export type RunView = MeasuringRunDto;
export type StepView = MeasuringStepDto;
export type TapeState = TapeStateDto;
export type TapeCandidate = TapeCandidateDto;
export type MeasuringProperties = MeasuringPropertiesDto;
/** MTC1's one read of the run's drawings: every view's example drawing (file, its size) and the lines placed on it. */
export type MeasuringDrawings = MeasuringDrawingsDto_Deserialize;
export type MeasuringViewDrawing = MeasuringDrawings['views'][number];
/** DS12 (10I MC-MT15): what starts the sequence, and where it goes (`session`: nothing to ask, no run). */
export type SequenceFrom = SequenceFromDto;
export type Sequence = SequenceDto;

export async function measuringGet(): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringGet()); }
export async function measuringOpen(sessionId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringOpen(sessionId)); }
/** DS12 (10I MC-MT15, MC-MT20): New session's sequence, or "Dimensions to take", for a session that exists. */
export async function sessionSequenceBegin(sessionId: number, from: SequenceFrom): Promise<Sequence> { return unwrap(await commands.sessionSequenceBegin(sessionId, from)); }
export async function measuringClose(runId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringClose(runId)); }
export async function measuringWindowLoaded(): Promise<void> { unwrap(await commands.measuringWindowLoaded()); }
export async function measuringContinue(runId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringContinue(runId)); }
export async function measuringBack(runId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringBack(runId)); }
export async function measuringChoose(runId: number, key: string, entry: number | null): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringChoose(runId, key, entry)); }
export async function measuringType(runId: number, key: string, entry: number | null, text: string): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringType(runId, key, entry, text)); }
export async function measuringCount(runId: number, key: string, count: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringCount(runId, key, count)); }
export async function measuringDone(runId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringDone(runId)); }
export async function measuringProperties(sessionId: number): Promise<MeasuringProperties> { return unwrap(await commands.measuringProperties(sessionId)); }
export async function measuringFieldSet(runId: number, key: string, value: unknown): Promise<MeasuringProperties> { return unwrap(await commands.measuringFieldSet(runId, key, value)); }
export async function measuringItemTypeSet(runId: number, itemType: string): Promise<MeasuringProperties> { return unwrap(await commands.measuringItemTypeSet(runId, itemType)); }
/** MTC2 (10I §Corrections 1–2): the run's drawings, read once per run (`qk.measuringDrawings`). */
export async function measuringDrawingsGet(runId: number): Promise<MeasuringDrawings> { return unwrap(await commands.measuringDrawingsGet(runId)) as MeasuringDrawings; }
/** MTC2 (10I §Corrections 8): Start over — every dimension cleared as one history step, the run on its first step. */
export async function measuringStartOver(runId: number): Promise<MeasuringSnapshot> { return unwrap(await commands.measuringStartOver(runId)); }
export async function tapeGet(): Promise<TapeState> { return unwrap(await commands.tapeGet()); }
export async function tapeCandidates(): Promise<TapeCandidate[]> { return unwrap(await commands.tapeCandidates()); }
export async function tapeScan(on: boolean): Promise<void> { unwrap(await commands.tapeScan(on)); }
export async function tapeReconnect(): Promise<void> { unwrap(await commands.tapeReconnect()); }
export async function tapeChoose(deviceId: string, name: string): Promise<TapeState> { return unwrap(await commands.tapeChoose(deviceId, name)); }
export async function tapeForget(): Promise<TapeState> { return unwrap(await commands.tapeForget()); }
export async function tapeDevPress(lengthUm: number, stored: boolean): Promise<void> { unwrap(await commands.tapeDevPress(lengthUm, stored)); }
export async function onMeasuringChanged(handler: (snapshot: MeasuringSnapshot) => void): Promise<UnlistenFn> { return listen<MeasuringSnapshot>('measuring_changed', event => handler(event.payload)); }
export async function onTapeChanged(handler: (state: TapeState) => void): Promise<UnlistenFn> { return listen<TapeState>('tape_changed', event => handler(event.payload)); }
export async function onTapeCandidatesChanged(handler: (candidates: TapeCandidate[]) => void): Promise<UnlistenFn> { return listen<{ candidates: TapeCandidate[] }>('tape_candidates_changed', event => handler(event.payload.candidates)); }
