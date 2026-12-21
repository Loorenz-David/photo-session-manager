import { toast } from 'sonner';
import { StatusPill, Switch } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { readinessMarkLookApproved, type Readiness } from '@/services/develop';

/** The card's words (book `10K` ND12; master plan PC-9; plan NE15 Task 2). */
export const READINESS_TEXTS = {
  title: 'Ready to develop natively?',
  develops: 'Every photo develops',
  colour: 'Colour from the chart',
  speed: 'Speed on this Mac',
  look: 'Your look approved',
  approve: 'I compared about 30 items and approve the look',
  notCalibrated: 'Not calibrated yet',
  passed: 'Passed',
  notYet: 'Not yet',
  ready: 'Ready to switch',
  notReady: 'Not ready yet: ',
  noSwitch: 'The source never changes by itself: you switch it above.',
};

type Row = { key: string; name: string; passed: boolean; detail: string };

const ms = (value: number | null | undefined) => (value === null || value === undefined ? 'no data yet' : `${Math.round(value)} ms`);

/** The four rows of the report in the card's order (plan NE15 Task 2): M-ND1, M-ND2, M-ND4, M-ND3. */
export function readinessRows(report: Readiness): Row[] {
  const { nd1, nd2, nd3, nd4 } = report;
  const days = nd1.days_covered === 1 ? '1 day' : `${nd1.days_covered} days`;
  const colour = nd2.delta_e_mean === null || nd2.delta_e_mean === undefined || nd2.delta_e_max === null || nd2.delta_e_max === undefined
    ? READINESS_TEXTS.notCalibrated
    : `ΔE mean ${nd2.delta_e_mean.toFixed(1)} · max ${nd2.delta_e_max.toFixed(1)}`;
  return [
    { key: 'develops', name: READINESS_TEXTS.develops, passed: nd1.passed, detail: `${nd1.developed} developed · ${days} · ${nd1.failed} failed` },
    { key: 'colour', name: READINESS_TEXTS.colour, passed: nd2.passed, detail: colour },
    {
      key: 'speed', name: READINESS_TEXTS.speed, passed: nd4.passed,
      detail: `p95 · arrival ${ms(nd4.arrival_p95_ms)} · adjusting ${ms(nd4.interactive_p95_ms)} · output ${ms(nd4.output_p95_ms)}`,
    },
    { key: 'look', name: READINESS_TEXTS.look, passed: nd3.approved, detail: nd3.approved ? 'Approved' : 'Not approved yet' },
  ];
}

/** "Ready to switch", or "Not ready yet: " and the rows that have not passed, in the card's order. */
export function readinessSummary(rows: Row[]): string {
  const open = rows.filter(row => !row.passed).map(row => row.name.toLowerCase());
  return open.length === 0 ? READINESS_TEXTS.ready : `${READINESS_TEXTS.notReady}${open.join(', ')}`;
}

/**
 * NE15 Task 2 (10K ND12 "the app reports when M-ND1…M-ND4 pass"; master plan PC-9): the readiness report from
 * `readinessGet` beside the development source. Four rows with their state and figures, the owner's own approval mark
 * (`readinessMarkLookApproved`), and one summary line. Nothing here switches the source: the report never flips it.
 * Read again each time the card is shown (the counts move without a `readiness_changed`).
 */
export function ReadinessCard() {
  const report = useWindowQuery({ ...reads.readiness(), refetchOnMount: 'always' }).data;
  const approve = (on: boolean) => {
    readinessMarkLookApproved(on).then(answer => { writeAnswer(qk.readiness(), answer); },
      error => { toast.error(`Approval not saved: ${(error as Error).message}`); });
  };
  if (!report) return <section className="sk-card flex flex-col gap-2" aria-label={READINESS_TEXTS.title} aria-busy="true">
    <span className="sk-item-list-title">{READINESS_TEXTS.title}</span>
  </section>;
  const rows = readinessRows(report);
  const summary = readinessSummary(rows);
  return <section className="sk-card flex flex-col gap-2" aria-label={READINESS_TEXTS.title}>
    <span className="sk-item-list-title">{READINESS_TEXTS.title}</span>
    <ul className="flex flex-col gap-3" aria-label="Readiness">
      {rows.map(row => <li key={row.key} className="flex flex-col gap-1" data-row={row.key} data-passed={row.passed || undefined}>
        <span className="sk-item-title">{row.name}</span>
        <StatusPill tone={row.passed ? 'ok' : 'neutral'} detail={row.detail}>{row.passed ? READINESS_TEXTS.passed : READINESS_TEXTS.notYet}</StatusPill>
        {row.key === 'look' && <Switch label={READINESS_TEXTS.approve} checked={report.nd3.approved} onChange={approve} />}
      </li>)}
    </ul>
    <p className="font-medium" data-ready={summary === READINESS_TEXTS.ready || undefined}>{summary}</p>
    <span className="sk-dialog-note">{READINESS_TEXTS.noSwitch}</span>
  </section>;
}
