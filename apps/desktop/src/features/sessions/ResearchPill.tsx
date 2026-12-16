import { useEffect, useMemo, useRef } from 'react';
import { toast } from 'sonner';
import { useWindowQuery } from '@/lib/query/client';
import { reads } from '@/lib/query/reads';
import { revisionedLoad } from '@/lib/instant/changes';
import { onSessionsChanged } from '@/services/events';
import type { SessionResearch } from '@/services/research';

/** "1st", "2nd", "3rd", "4th"… */
export function ordinal(n: number): string {
  const tens = n % 100;
  if (tens >= 11 && tens <= 13) return `${n}th`;
  return `${n}${({ 1: 'st', 2: 'nd', 3: 'rd' } as Record<number, string>)[n % 10] ?? 'th'}`;
}

/** The short reason a blocked session shows (the full sentence is its tooltip). */
const SHORT_REASON: Record<string, string> = {
  NoIntegration: 'no shop connected',
  NoModelKey: 'no model key',
  NoSearchKey: 'no search key',
  PriceMissing: 'a price is missing',
  NothingToResearch: 'nothing to fill',
  NoFieldChosen: 'no fields chosen',
  DayLimit: 'day limit reached',
  Offline: 'offline',
};

/** The words of a session's research state (A6). */
export function researchLabel(research: SessionResearch): string {
  switch (research.state) {
    case 'researching':
      return 'AI researching…';
    case 'waiting':
      return research.position ? `AI waiting · ${ordinal(research.position)} in line` : 'AI waiting';
    case 'to_review':
      return `AI · ${research.to_review} to review`;
    case 'done':
      return 'AI done';
    case 'failed':
      return 'AI stopped';
    case 'blocked':
      return `AI can't run · ${SHORT_REASON[research.reason?.code ?? ''] ?? 'see research'}`;
    default:
      return 'AI';
  }
}

/**
 * A6 (owner 2026-11-17): a session's research state beside "Arranged" in the sessions list and in the session header:
 * researching, waiting (place in line), n to review, done, stopped, or why it cannot run.
 */
export function ResearchPill({ research, onClick }: { research: SessionResearch | undefined; onClick?: () => void }) {
  // A24: a session listed only for its writer (no research run) has no research words.
  if (!research || research.state === 'none') return null;
  const label = researchLabel(research);
  const title = research.state === 'blocked' ? research.reason?.sentence : research.state === 'waiting' ? 'Research runs one session at a time' : undefined;
  const content = (
    <>
      {research.state === 'researching' && <span className="research-pill-dot" aria-hidden />}
      {label}
    </>
  );
  const className = 'pill research-pill';
  if (onClick) {
    return (
      <button type="button" className={className} data-research-state={research.state} title={title} onClick={onClick}>
        {content}
      </button>
    );
  }
  return (
    <span className={className} data-research-state={research.state} title={title}>
      {content}
    </span>
  );
}

/**
 * A24 (owner 2026-11-19): the writer at work or stopped on a failure, beside the research state in the sessions list and
 * the session header. Nothing once the texts are written (they wait in AI review).
 */
export function WriterPill({ research }: { research: SessionResearch | undefined }) {
  const state = research?.writer?.state;
  if (state === 'writing') {
    return (
      <span className="pill research-pill" data-writer-state="writing" title="The writer is drafting the texts. They arrive in AI review.">
        <span className="research-pill-dot" aria-hidden />
        Writing texts…
      </span>
    );
  }
  if (state === 'failed') {
    return (
      <span className="pill research-pill" data-writer-state="failed" title="Open AI review to see why and try again.">
        Writing failed
      </span>
    );
  }
  return null;
}

/** A24: what a finished or failed writer run of `sku` says, once, when the app saw it writing. */
export function writerToast(state: string | undefined, sku: string): { kind: 'success' | 'error'; text: string } | null {
  if (state === 'done' || state === 'stopped') return { kind: 'success', text: `Texts ready for ${sku} — see AI review` };
  if (state === 'failed') return { kind: 'error', text: `Writing texts failed for ${sku} — open AI review to try again` };
  return null;
}

/**
 * A24: one toast when a writer run the app saw writing ends (texts ready, or failed). Reads the same overview the
 * sessions list reads, re-read on the existing change events; never toasts what was already over on load.
 */
export function WriterToasts() {
  const rows = useResearchOverview(null);
  const seen = useRef(new Map<number, string>());
  useEffect(() => {
    for (const row of rows.values()) {
      const now = row.writer?.state;
      const before = seen.current.get(row.session_id);
      if (before === 'writing' && now && now !== 'writing') {
        const said = writerToast(now, row.writer?.sku ?? '');
        if (said?.kind === 'success') toast.success(said.text);
        else if (said) toast.error(said.text);
      }
      if (now) seen.current.set(row.session_id, now);
    }
  }, [rows]);
  return null;
}

type IllustratorRow = NonNullable<SessionResearch['illustrator']>;

/**
 * UCb (book 08D §27.6; master plan uc illustrator §4.4, §6 QS.4): the words of a session's drawings — drawing, waiting
 * with its place in line, needing the owner, failed with the count; `null` when they are done (no pill).
 */
export function illustratorLabel(row: IllustratorRow | null | undefined): string | null {
  switch (row?.state) {
    case 'drawing': return 'Drawing…';
    case 'waiting': return row.before ? `Drawing waits · ${row.before} before it` : 'Drawing waits · next';
    case 'needs_you': return `Drawings need you · ${row.needs}`;
    case 'failed': return row.failed === 1 ? 'Drawing failed' : `${row.failed} drawings failed`;
    default: return null;
  }
}

/** UCb (08D §27.6): the illustrator pill beside the research and writer pills (the research pill's look and dot). */
export function IllustratorPill({ research }: { research: SessionResearch | undefined }) {
  const row = research?.illustrator;
  const label = illustratorLabel(row);
  if (!row || label === null) return null;
  // D16: the research pill's tones — running, waiting, to review, stopped.
  const tone = ({ drawing: 'researching', waiting: 'waiting', needs_you: 'to_review', failed: 'failed' } as Record<string, string>)[row.state];
  return (
    <span className="pill research-pill" data-research-state={tone} data-illustrator-state={row.state}>
      {row.state === 'drawing' && <span className="research-pill-dot" aria-hidden />}
      {label}
    </span>
  );
}

/**
 * UCb (QS.6, D8): the notice of a session whose drawings finished: once, when the window saw it `drawing` or `waiting`
 * and now sees it in another state that is not `failed`, or not listed any more. `before` is what was seen last
 * (undefined: never seen, so never on the first read after load).
 */
export function drawingsToast(before: string | undefined, now: string | undefined, sku: string): string | null {
  if (before !== 'drawing' && before !== 'waiting') return null;
  if (now === 'drawing' || now === 'waiting' || now === 'failed') return null;
  return `Drawings ready for ${sku}`;
}

/** UCb (QS.6): one "Drawings ready for <SKU>" notice per finished session, from the overview the pills read. */
export function IllustratorToasts() {
  const rows = useResearchOverview(null);
  const seen = useRef(new Map<number, { state: string; sku: string }>());
  useEffect(() => {
    const listed = new Set<number>();
    for (const row of rows.values()) {
      const now = row.illustrator;
      if (!now) continue;
      listed.add(row.session_id);
      const said = drawingsToast(seen.current.get(row.session_id)?.state, now.state, now.sku);
      if (said) toast.success(said);
      seen.current.set(row.session_id, { state: now.state, sku: now.sku });
    }
    // A session that left the overview (done and published, or its drawings gone) finished too.
    for (const [sessionId, before] of seen.current) {
      if (listed.has(sessionId)) continue;
      const said = drawingsToast(before.state, undefined, before.sku);
      if (said) toast.success(said);
      seen.current.delete(sessionId);
    }
  }, [rows]);
  return null;
}

/**
 * The research state of every session (or of one), read in one call and re-read whenever sessions or research change.
 * Empty while research is not available. `sessionId`: null = every session, undefined = nothing is read. CR29 (KS4,
 * QC3): kept in the window's client (`qk.researchOverview`); every session's overview is read again by the window's
 * bridge, mounted or not; one session's (the header's, CR30) still follows the changes while it is shown.
 */
export function useResearchOverview(sessionId: number | null | undefined): Map<number, SessionResearch> {
  const query = useWindowQuery(reads.researchOverview(sessionId));
  const latest = useRef(query.refetch);
  latest.current = query.refetch;
  useEffect(() => {
    if (typeof sessionId !== 'number') return;
    let alive = true;
    let off: (() => void) | undefined;
    // IA8: at most one read in flight and one more after it (a research change counts as wanted).
    const follower = revisionedLoad(() => latest.current());
    Promise.resolve()
      .then(() => onSessionsChanged(rev => follower.offer(rev)))
      .then(unlisten => (alive ? (off = unlisten) : unlisten()))
      .catch(() => undefined);
    return () => {
      alive = false;
      follower.stop();
      off?.();
    };
  }, [sessionId]);
  const data = sessionId === undefined ? undefined : query.data;
  return useMemo(() => new Map((data ?? []).map(row => [row.session_id, row])), [data]);
}
