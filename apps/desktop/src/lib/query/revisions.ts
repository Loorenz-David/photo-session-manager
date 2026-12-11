/**
 * QC4 (`master_plan_corrections.md` §5 QC4; IA8 rule 1, SY3): a key whose answer carries `rev` never holds an older
 * answer after a newer one. Every write to such a key goes through `keepNewer`; its query function is `revisioned`, which
 * answers what `keepNewer` kept, so TanStack's own write of the function's result never lowers the revision.
 */
import type { QueryKey } from '@tanstack/react-query';
import { windowClient } from './client';

type Revisioned = { rev?: number | null } | null;

/** Keeps `answer` iff nothing is kept, the kept value or the answer has no `rev`, or `answer.rev ≥ kept.rev`; answers what is kept. */
export function keepNewer<V extends Revisioned>(key: QueryKey, answer: V): V {
  const client = windowClient();
  const kept = client.getQueryData<V>(key);
  const keptRev = kept?.rev;
  const rev = answer?.rev;
  if (kept !== undefined && typeof keptRev === 'number' && typeof rev === 'number' && rev < keptRev) return kept;
  return client.setQueryData<V>(key, answer) as V;
}

/** The query function of a revisioned key: `load`'s answer through `keepNewer`. */
export function revisioned<V extends Revisioned>(key: QueryKey, load: () => Promise<V>): () => Promise<V> {
  return async () => keepNewer(key, await load());
}
