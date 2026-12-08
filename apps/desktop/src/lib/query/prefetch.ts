/**
 * QC6, KS4 (`master_plan_corrections.md` §5 QC6, KS4; book 11 rule 7 "prefetched where a next screen is likely"): a
 * session row hovered or focused on the Sessions page is read ahead into its keys, and the covers of each Sessions page
 * answer are loaded ahead.
 */
import { getSessionView, type SessionView } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { getTemplateView, type TemplateView } from '@/services/templates';
import { requestIllustrations } from '@/features/workspace/illustrationsCache';
import { preloadSession } from '@/features/workspace/preload';
import { revisionOf } from '@/lib/instant/changes';
import { windowClient } from './client';
import { qk } from './keys';
import { revisioned } from './revisions';

const loadedCovers = new Set<string>();

/** KS4: each cover of `rows` not loaded yet this run is loaded now (`new Image().src`, once per URL). */
export function preloadCovers(rows: readonly { cover_preview_path: string | null }[]): void {
  for (const row of rows) {
    if (!row.cover_preview_path) continue;
    const url = previewUrl(row.cover_preview_path);
    if (loadedCovers.has(url)) continue;
    loadedCovers.add(url);
    const image = new Image();
    image.src = url;
  }
}

/**
 * QC6: the session's view, template view and drawings fetched into their keys, unless its view is kept and no higher
 * revision was signalled for it since (then nothing is read). A read already in flight for a key is shared.
 */
export function prefetchSession(sessionId: number): void {
  const client = windowClient();
  const viewKey = qk.sessionView(sessionId);
  const templateKey = qk.templateView(sessionId);
  const kept = client.getQueryData<SessionView>(viewKey);
  const known = revisionOf(sessionId);
  if (kept !== undefined && !(known !== undefined && typeof kept.rev === 'number' && known > kept.rev)) return;
  client.fetchQuery({ queryKey: viewKey, queryFn: revisioned(viewKey, () => getSessionView(sessionId)), staleTime: 0 })
    .then(view => { if (view) preloadSession(view); }, () => undefined);
  client.fetchQuery({ queryKey: templateKey, queryFn: revisioned<TemplateView | null>(templateKey, async () => (await getTemplateView(sessionId)) ?? null), staleTime: 0 })
    .catch(() => undefined);
  void requestIllustrations(sessionId);
}
