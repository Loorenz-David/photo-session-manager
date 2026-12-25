import type { MeasuringProperties, MeasuringSnapshot, TapeState } from '@/services/measuring';

type Run = NonNullable<MeasuringSnapshot['run']>;
type Step = Run['steps'][number];

/** One guide step (MC-MT11's shape), available and empty unless told otherwise. */
export function stepOf(partial: Partial<Step> & { index: number; label: string }): Step {
  return {
    dimension_id: 100 + partial.index, key: partial.label.toLowerCase().replace(/ /g, '_'), hint: null, required: false, blocks: false, kind: 'decimal',
    available: true, reason: null, value: null, entries: null, count: null, count_key: null, drawing: null, measured: false,
    chooses_set: false, late: false, ...partial,
  };
}

/** MC-MT11's whole snapshot, a run viewed by the Mac on Properties unless told otherwise. */
export function snapshotOf(partial: { rev?: number; run?: Partial<Run> | null; closed?: MeasuringSnapshot['closed'] } = {}): MeasuringSnapshot {
  const run: Run | null = partial.run === null ? null : {
    run_id: 3, session_id: 7, item_id: 70, header: { item_type: 'Dining table', id_line: '4412' }, origin: 'tool', page: 'properties', phase: null, position: null,
    steps: [], empty_count: 0, blocking: [], last_write: null, notice: null, views: { mac: true, phones: [] }, drawings_rev: 0, ...partial.run,
  };
  return { rev: partial.rev ?? 1000, run, closed: partial.closed ?? null };
}

export function tapeOf(partial: Partial<TapeState> = {}): TapeState {
  return { status: 'connected', battery: 82, name: 'T1M', device_id: 'a1b2c3d4e5f60708', note: null, text: 'Connected', ...partial } as TapeState;
}

export function propertiesOf(partial: Partial<MeasuringProperties> = {}): MeasuringProperties {
  return { item_type: 'table', fields: [], item_types: ['table', 'chair'], ...partial } as MeasuringProperties;
}
