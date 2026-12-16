/**
 * QC9 (`master_plan_corrections.md` §5 QC9, QC1, QC4, QC5; book 11 rule 7 "All of the window's data, one understanding":
 * "The phone's page does the same with its own client"): the phone's one query client. The phone's page is a separate
 * page in Safari (it cannot share the Mac window's memory), so it has its own client with the window's settings (QC1):
 * answers kept for the life of the page (`gcTime: Infinity`), never stale by age (they change through the socket's
 * `session` messages and the phone's own actions), never retried (a refusal is the Mac's answer), never re-read on focus
 * or reconnect, and **never paused when the phone reports offline** (`networkMode: 'always'`: the phone reaches the Mac
 * over a Wi-Fi often without internet). A typed search's answers are dropped after `SEARCH_GC_MS` unobserved. A page
 * load forgets (memory only).
 *
 * Every phone READ of `./api` (`session`, `sessionsPage`, `searchSessions`, `searchItems`, `sessionFields`) is called
 * only here, as the query function of its key (`pk`); the read guard (`lib/query/readGuard.ts`, CR31·C7) refuses an
 * import of one anywhere else under `phone/`.
 */
import { isCancelledError, keepPreviousData, QueryClient, useQuery, type DefaultError, type QueryKey, type UseQueryOptions, type UseQueryResult } from '@tanstack/react-query';
import {
  type ItemHit, measuring, measuringDrawings, type MeasuringDrawings, type MeasuringProperties, measuringProperties, type MeasuringSnapshot, type PhoneSession, type PhoneSessionView, searchItems, searchSessions, session,
  sessionFields, type SessionRow, sessionsPage, type TapeState, tapeState,
} from './api';

/** QC1: a typed search's answers are dropped after this long unobserved (10 min, the window's `SEARCH_GC_MS`). */
export const SEARCH_GC_MS = 600_000;

/** §4.26: the phone's keys (arrays, first element `phone`). */
export const pk = {
  /** The phone's session view (`GET /session`), kept under the revision rule (QC4). */
  session: () => ['phone', 'session'] as const,
  /** The shown session: the stored view with the person's pending actions folded in (QC5). */
  shown: () => ['phone', 'shown'] as const,
  /** The Sessions screen's page `n` (from 1). */
  sessionsPage: (n: number) => ['phone', 'sessions', n] as const,
  /** A typed search: `kind` `sessions` (the sessions found) or `items` (the Mac's items to start a session for). */
  search: (kind: 'sessions' | 'items', q: string) => ['phone', 'search', kind, q] as const,
  /** A session's set fields and the set in use. */
  fields: (s: number) => ['phone', 'fields', s] as const,
  /** MT4 (`master_plan_tape.md` §4.8): the measuring run's snapshot, kept under the highest `rev` (MC-MT11). */
  measuring: () => ['measuring'] as const,
  /** MT4: the tape's whole state (MC-MT5). */
  tape: () => ['tape'] as const,
  /** MT4: the Properties page of session `s` (MC-MT12). */
  measuringProperties: (s: number) => ['measuring', 'properties', s] as const,
  /** MTC3/UCf: run `runId`'s drawings (every view's item drawing or example and its placed lines), read once per run and drawings revision. */
  measuringDrawings: (runId: number, ruleId: number | null, drawingsRev: number) => ['measuring', 'drawings', runId, ruleId, drawingsRev] as const,
};

/** QC9: a new client with QC1's settings. */
export function createPhoneClient(): QueryClient {
  const client = new QueryClient({
    defaultOptions: {
      queries: { staleTime: Infinity, gcTime: Infinity, retry: false, refetchOnWindowFocus: false, refetchOnReconnect: false, networkMode: 'always' },
      mutations: { retry: false, networkMode: 'always' },
    },
  });
  // QC5: the shown session is written as the reducer folded it (the same object), never merged into the last one.
  client.setQueryDefaults(pk.shown(), { structuralSharing: false });
  // QC1: every query of a search key (`pk.search`) gets `SEARCH_GC_MS`, whichever path builds it.
  client.setQueryDefaults(['phone', 'search'], { gcTime: SEARCH_GC_MS });
  return client;
}

let current: QueryClient | null = null;

/** QC9: the page's one client (made at the first call, mounted for the life of the page). */
export function phoneClient(): QueryClient {
  if (!current) {
    current = createPhoneClient();
    current.mount();
  }
  return current;
}

/** QC9 (tests; a page load does the same): clears the page's client; the next call makes a fresh one. */
export function resetPhoneClient(): void {
  const old = current;
  current = null;
  if (!old) return;
  old.clear();
  old.unmount();
}

/** QC9: `useQuery(options, phoneClient())` (the client passed explicitly, so a screen renders without a provider). */
export function usePhoneQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
): UseQueryResult<TData, TError> {
  return useQuery(options, phoneClient());
}

// ---- QC4, QC9 (a), (b): the session view under the revision rule ----

/** QC4 on the phone's client: keeps `answer` unless the kept view and the answer both carry `rev` and the answer's is lower. */
export function keepNewerSession(answer: PhoneSessionView): PhoneSessionView {
  const client = phoneClient();
  const kept = client.getQueryData<PhoneSessionView>(pk.session());
  if (kept !== undefined && typeof kept.rev === 'number' && typeof answer.rev === 'number' && answer.rev < kept.rev) return kept;
  return client.setQueryData<PhoneSessionView>(pk.session(), answer) as PhoneSessionView;
}

/**
 * QC9 (a): one read of the session view (`SessionSync`'s read), a `fetchQuery` of `pk.session()` whose function keeps
 * the answer through `keepNewerSession` (so TanStack's own write never lowers the revision). A read already in flight is
 * shared. A read whose kept view was forgotten meanwhile (a socket open, QC9 (b)) writes nothing and answers what the
 * read that replaced it answers.
 */
export async function readPhoneSession(token: string): Promise<PhoneSessionView> {
  const client = phoneClient();
  const fetchOnce = () => client.fetchQuery({
    queryKey: pk.session(),
    queryFn: async ({ signal }) => {
      const answer = await session(token);
      // Forgotten while it was asked (its query removed): what the old connection answered is not kept.
      return signal.aborted ? answer : keepNewerSession(answer);
    },
    staleTime: 0,
  });
  try {
    return await fetchOnce();
  } catch (error) {
    if (!isCancelledError(error)) throw error;
    // The read in flight now, or what it kept.
    return client.fetchQuery({ queryKey: pk.session(), queryFn: () => session(token).then(keepNewerSession), staleTime: Infinity });
  }
}

/** QC9 (b), SY3 rule 5: a socket open forgets the kept view, so a relaunched Mac's lower revisions are taken. */
export function forgetPhoneSession(): void {
  phoneClient().removeQueries({ queryKey: pk.session(), exact: true });
}

// ---- QC5, QC9 (c): the shown session ----

/**
 * QC9 (c): writes the shown session (the reducer's fold; with nothing pending the stored view itself) and answers it as
 * the client holds it (the same object: no structural sharing on this key). `undefined` (no view yet) writes nothing.
 */
export function publishPhoneShown(view: PhoneSession | null | undefined): PhoneSession | null | undefined {
  if (view === undefined) return undefined;
  const client = phoneClient();
  if (client.getQueryData(pk.shown()) !== view) client.setQueryData(pk.shown(), view);
  return client.getQueryData<PhoneSession | null>(pk.shown());
}

// ---- QC9 (e), (f): the Sessions screen's reads ----

/** A typed search: the sessions found, or the Mac's items to start a session for. */
export type SearchKind = 'sessions' | 'items';

/**
 * QC9 (e), (f): the query options of the Sessions screen's reads (key and query function; the screen adds when to read).
 * A page is read without an abort signal (an answer that comes after the screen closed is still kept); a search passes
 * TanStack's `signal`, so the request of a text the box no longer holds is aborted.
 */
export const phoneReads = {
  sessionsPage: (token: string, n: number) => ({
    queryKey: pk.sessionsPage(n),
    queryFn: () => sessionsPage(token, n),
  }),
  searchSessions: (token: string, q: string) => ({
    queryKey: pk.search('sessions', q),
    queryFn: async ({ signal }: { signal: AbortSignal }): Promise<SessionRow[]> => (await searchSessions(token, q, signal)).rows ?? [],
  }),
  searchItems: (token: string, q: string) => ({
    queryKey: pk.search('items', q),
    queryFn: async ({ signal }: { signal: AbortSignal }): Promise<ItemHit[]> => (await searchItems(token, q, signal)).items ?? [],
  }),
  fields: (token: string, s: number) => ({
    queryKey: pk.fields(s),
    queryFn: () => sessionFields(token, s),
  }),
};

// ---- MT4 (`master_plan_tape.md` §4.8; book 10I MC-MT11): the measuring run, the tape and the Properties page ----

/**
 * MC-MT11: a screen keeps the snapshot with the highest `rev` and drops older ones. Keeps `answer` unless the kept one's
 * `rev` is higher or equal; an answer that is not a snapshot (no `rev`) writes nothing. Answers what the client holds.
 */
export function keepMeasuring(answer: MeasuringSnapshot | null | undefined): MeasuringSnapshot | undefined {
  const client = phoneClient();
  const kept = client.getQueryData<MeasuringSnapshot>(pk.measuring());
  if (!answer || typeof answer.rev !== 'number') return kept;
  if (kept !== undefined && kept.rev >= answer.rev) return kept;
  return client.setQueryData<MeasuringSnapshot>(pk.measuring(), answer);
}

/** MC-MT5: the tape's whole state (never a delta) replaces the kept one; an answer without a status writes nothing. */
export function keepTape(state: TapeState | null | undefined): void {
  if (!state || typeof state.status !== 'string') return;
  phoneClient().setQueryData<TapeState>(pk.tape(), state);
}

/** MC-MT11: `GET /measuring` (a read in flight is shared), kept under the highest-`rev` rule. */
export async function readMeasuring(token: string): Promise<MeasuringSnapshot | undefined> {
  return phoneClient().fetchQuery({ queryKey: pk.measuring(), queryFn: async () => keepMeasuring(await measuring(token)) ?? null, staleTime: 0 }) as Promise<MeasuringSnapshot | undefined>;
}

/** MC-MT5: `GET /tape` (a read in flight is shared), kept whole. */
export async function readTape(token: string): Promise<void> {
  await phoneClient().fetchQuery({
    queryKey: pk.tape(),
    queryFn: async () => {
      keepTape(await tapeState(token));
      return phoneClient().getQueryData<TapeState>(pk.tape()) ?? null;
    },
    staleTime: 0,
  });
}

/** The kept snapshot (written by the socket's `measuring` messages, the reads and the actions' answers). */
export function useMeasuring(): MeasuringSnapshot | undefined {
  return usePhoneQuery<MeasuringSnapshot | null>({ queryKey: pk.measuring(), queryFn: () => phoneClient().getQueryData<MeasuringSnapshot>(pk.measuring()) ?? null, enabled: false }).data ?? undefined;
}

/** The kept tape state. */
export function useTape(): TapeState | undefined {
  return usePhoneQuery<TapeState | null>({ queryKey: pk.tape(), queryFn: () => phoneClient().getQueryData<TapeState>(pk.tape()) ?? null, enabled: false }).data ?? undefined;
}

/** MC-MT12: the Properties page of session `s`, read each time the page opens (and again when the session changes). */
export function useMeasuringProperties(token: string, s: number): MeasuringProperties | undefined {
  return usePhoneQuery({ queryKey: pk.measuringProperties(s), queryFn: () => measuringProperties(token, s), refetchOnMount: 'always' }).data;
}

/** MC-MT12: a write's answer (or the shown prediction, D31) is the page's Properties. */
export function keepProperties(s: number, properties: MeasuringProperties | null | undefined): void {
  if (properties && Array.isArray(properties.fields)) phoneClient().setQueryData(pk.measuringProperties(s), properties);
}

/** The kept Properties of session `s` (to fold a prediction into). */
export function keptProperties(s: number): MeasuringProperties | undefined {
  return phoneClient().getQueryData<MeasuringProperties>(pk.measuringProperties(s));
}

/** A `session` message for session `s`: its Properties are read again while the page shows them (a change on the Mac). */
export function measuringSessionChanged(s: number | null): void {
  if (s !== null) void phoneClient().invalidateQueries({ queryKey: pk.measuringProperties(s), exact: true });
}

/**
 * MTC3 (10I §Corrections 1–2): the run's drawings, read once per run (kept for the page's life: a view's file changes
 * only with a new example drawing, and its address carries the file's sha).
 */
/** Keyed by the run, the rule its properties select now and the run's `drawings_rev` (UCf), so a new rule or a changed drawing is read again; the previous answer stays shown meanwhile. */
export function useMeasuringDrawings(token: string, runId: number | null, ruleId: number | null = null, drawingsRev = 0): MeasuringDrawings | undefined {
  return usePhoneQuery<MeasuringDrawings>({ queryKey: pk.measuringDrawings(runId ?? 0, ruleId, drawingsRev), queryFn: () => measuringDrawings(token), enabled: runId !== null, placeholderData: keepPreviousData }).data;
}
