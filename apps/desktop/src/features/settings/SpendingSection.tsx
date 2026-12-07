import { useEffect, useState } from 'react';
import { money } from '@/lib/money';
import { researchSpending, type SpendingReport } from '@/services/research';

const sourceNames: Record<string, string> = { research: 'Research', writer: 'Writer', search_window: 'Search window' };
const stageNames: Record<string, string> = { observe: 'Look at photos', find: 'Visual search', read: 'Read pages', compare: 'Compare', labels: 'Labels', condition: 'Condition', decide: 'Decide', write: 'Write texts' };

/** A read on opening, over the durable cost ledger (a deleted session's cost stays, shown as "Deleted session"). */
export function SpendingSection({ active }: { active: boolean }) {
  const [report, setReport] = useState<SpendingReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (!active) return;
    let live = true;
    void researchSpending().then(value => { if (live) { setReport(value); setError(null); } }, cause => { if (live) setError((cause as Error).message); });
    return () => { live = false; };
  }, [active]);
  return <div className="flex flex-col gap-5">
    <h2>AI spending</h2>
    {error && <p role="alert">Could not read AI spending: {error}</p>}
    {!report && !error && <p>Loading AI spending…</p>}
    {report && report.total.total_micro_usd === 0 && <p>No AI costs yet</p>}
    {report && ([['Today', report.today], ['This month', report.month], ['Total', report.total]] as const).map(([label, period]) =>
      <section key={label} aria-label={label} className="flex flex-col gap-2">
        <h3 className="font-semibold">{label} {money(period.total_micro_usd)}</h3>
        <div className="flex flex-col gap-1">
          {period.by_source.map(row => <p key={row.source}>{sourceNames[row.source] ?? row.source} {money(row.micro_usd)}</p>)}
        </div>
        {period.by_stage.length > 0 && <div className="flex flex-col gap-1">
          {period.by_stage.map(row => <p key={row.stage}>{stageNames[row.stage] ?? row.stage} {money(row.micro_usd)}</p>)}
        </div>}
        {period.earlier_micro_usd > 0 && <p>Earlier runs (not split by stage) {money(period.earlier_micro_usd)}</p>}
      </section>)}
    {report && report.sessions.length > 0 && <section aria-label="Costliest sessions">
      <h3 className="font-semibold">Costliest sessions</h3>
      <ul>{report.sessions.map((row, index) => row.session_id === null
        ? <li key={`deleted-${index}`}>Deleted session {money(row.micro_usd)}</li>
        : <li key={row.session_id}><button type="button" onClick={() => { window.location.hash = `#/session/${row.session_id}`; }}>{row.name} · {row.sku} {money(row.micro_usd)}</button></li>)}</ul>
    </section>}
  </div>;
}
