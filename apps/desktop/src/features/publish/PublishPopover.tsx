import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog';
import { SkeletonRows } from '@/components/pending/SkeletonRows';
import { useAction } from '@/lib/pending';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';
import { previewUrl } from '@/services/sessions';
import { SUGGESTIONS_CHANGED, confirmedText, publishConfirm, shownOf, withheldLine, type PreviewDto } from '@/services/publish';
import { ConflictList } from './ConflictList';

/** A refused confirmation: `needs_review` carries the backend's own naming of the photos ("Re-frame first: Main 02", MC-27 §Revisions); the popover stays open. */
function publishFailureText(error: unknown): string {
  const message = (error as Error).message;
  return (error as { code?: string }).code === 'needs_review' ? message : `Could not publish: ${message}`;
}

/** PA7: explain what confirmation approves and what remains out. */
function drawingsLine(item: PreviewDto['items'][number]): string | null {
  const sent = item.drawings_sent ?? 0;
  const now = item.drawings_approved_now ?? 0;
  const flagged = item.drawings_flagged_now ?? 0;
  const notReady = item.drawings_not_ready ?? 0;
  // UCo (CP.6, 08D §31.1): the drawings it sends with a line without a place.
  const linesMissing = item.drawings_lines_missing ?? 0;
  if (sent === 0 && notReady === 0) return null;
  return `Dimension drawings: ${sent} sent${now > 0 ? `, ${now} approved by this publish` : ''}${flagged > 0 ? ` (${flagged} flagged by the check)` : ''}${linesMissing > 0 ? ` · ${linesMissing} approved with lines missing` : ''}${notReady > 0 ? ` · ${notReady} not ready, not sent` : ''}`;
}

/** PA7, UCo (CP.6): the Check button when the publish approves drawings, leaves some out, or sends some with lines missing. */
const offersCheck = (item: PreviewDto['items'][number]) =>
  (item.drawings_approved_now ?? 0) > 0 || (item.drawings_not_ready ?? 0) > 0 || (item.drawings_lines_missing ?? 0) > 0;

/** H4 (MC-H3.6, projection r0 L21): `Publish details` only when every item publishes its details only. */
function detailsOnlyLabel(preview: PreviewDto | null | undefined): string | null {
  const detailsOnly = preview !== undefined && preview !== null && preview.items.length > 0 && preview.items.every(item => item.details_only === true);
  return detailsOnly ? 'Publish details' : null;
}

/** SC6 (MC-SR12 §3): the preview's summary names the Check clean-up photos last, after this marker. */
const CLEANUP_CHECK = ' · Check clean-up: ';

/**
 * SC9 Task 5 (MC-SR12 §3, book `10L` SR10): the summary without its Check clean-up part, and that part as its own line
 * ("Check clean-up: IMG_0042.ARW (roller near a part of similar colour)"), or `null` when no photo is marked.
 */
export function splitCleanupCheck(summary: string): { summary: string; check: string | null } {
  const at = summary.indexOf(CLEANUP_CHECK);
  if (at < 0) return { summary, check: null };
  return { summary: summary.slice(0, at), check: `Check clean-up: ${summary.slice(at + CLEANUP_CHECK.length)}` };
}

/** The preview's summary, and its Check clean-up line on a line of its own (publishing stays possible, SR10). */
function SummaryLines({ summary }: { summary: string }) {
  const lines = splitCleanupCheck(summary);
  return <>
    <p data-testid="publish-summary">{lines.summary}</p>
    {lines.check && <p data-cleanup-check role="note">{lines.check}</p>}
  </>;
}

/**
 * The publish confirmation surface (07A MC-10). `modal` renders it as a dialog of its own, for callers that sit inside
 * a selection from the Sessions page.
 */
export function PublishPopover({ sessionIds, onClose, onConfirmed, modal = false }: { sessionIds: number[]; onClose: () => void; onConfirmed?: () => void; modal?: boolean }) {
  // CR30 (QC2, QC3): the selection's `publishPreview` key: shown at once when opened again (nothing read); the bridge
  // reads it again at a revision or a research change of one of its sessions (now while shown, else when shown again).
  const query = useWindowQuery(reads.publishPreview(sessionIds));
  const preview = query.data ?? null;
  const error = query.error;
  const previewKey = qk.publishPreview(sessionIds);
  // QC7: what changed the preview (a conflict resolved, the suggestions changed) is read again now.
  const reload = () => windowClient().invalidateQueries({ queryKey: previewKey, exact: true, refetchType: 'active' });
  // MC-A10: the suggestions changed while the photographer was confirming; the popover says so and rebuilds.
  const [changed, setChanged] = useState<string | null>(null);
  useEffect(() => { if (error) toast.error(`Could not preview publish: ${(error as Error).message}`); }, [error]);
  const count = preview?.items.reduce((n, item) => n + item.main.length + item.condition.length, 0) ?? 0;
  // ID4 (08D §10): with dimension drawings the count reads main + condition + drawings ("6 + 2 + 1").
  const mainCount = preview?.items.reduce((n, item) => n + item.main.length, 0) ?? 0;
  const conditionCount = preview?.items.reduce((n, item) => n + item.condition.length, 0) ?? 0;
  const drawingsCount = preview?.items.reduce((n, item) => n + (item.drawings_sent ?? 0), 0) ?? 0;
  const publishLabel = detailsOnlyLabel(preview) ?? (drawingsCount > 0 ? `Publish ${mainCount} + ${conditionCount} + ${drawingsCount}` : `Publish ${count} images`);
  const confirm = useAction(async () => {
    if (!preview) return;
    try {
      await publishConfirm(sessionIds, confirmedText(preview), shownOf(preview));
    } catch (failure) {
      if ((failure as { code?: string }).code !== SUGGESTIONS_CHANGED) throw failure;
      setChanged((failure as Error).message);
      await reload();
      return;
    }
    (onConfirmed ?? onClose)();
  }, error => toast.error(publishFailureText(error)));
  const body = !preview ? <SkeletonRows n={3} /> : <>
      {preview.items.map(item => <div key={item.session_id} data-session={item.session_id} className="space-y-2 py-2">
        <h3 className="font-semibold">{item.name} · {item.sku}</h3>
        {item.details_only && <p data-details-only>Details only: the photos stay as they are on Shopify.</p>}
        {!item.details_only && <><p>Main images</p><div className="flex gap-1">{item.main_thumbnails.map((path, index) => path ? <img key={item.main[index]} src={previewUrl(path)} alt={`Main ${index + 1}`} className="size-12 object-cover" /> : <span key={item.main[index]}>Main {index + 1}</span>)}</div>
        <p>Condition images</p><div className="flex gap-1">{item.condition_thumbnails.map((path, index) => path ? <img key={item.condition[index]} src={previewUrl(path)} alt={`Condition ${index + 1}`} className="size-12 object-cover" /> : <span key={item.condition[index]}>Condition {index + 1}</span>)}</div></>}
        <p>Product details {item.details_filled}/{item.details_total}</p>
        {item.unreviewed > 0 && <p>{item.unreviewed} unreviewed photos will be published after the main photos</p>}
        {item.announced_removals.length > 0 && <p>{item.announced_removals.length} gallery removals</p>}
        {item.create_item && <p>A new product will be created</p>}
        {item.researching && <p>Research is still running for this item. Its suggestions are not in this publish unless you wait.</p>}
        {item.n_withheld > 0 && <p data-withheld>{withheldLine(item.n_withheld)}</p>}
        {drawingsLine(item) && <p data-drawings className="flex items-center gap-2"><span>{drawingsLine(item)}</span>{offersCheck(item) && <Button variant="outline" size="sm" onClick={() => { window.location.hash = `#/session/${item.session_id}`; onClose(); }}>Check</Button>}</p>}
        {item.conflicts.length > 0 && <ConflictList sessionId={item.session_id} conflicts={item.conflicts} onResolved={() => { setChanged(null); void reload(); }} />}
      </div>)}
      {changed && <p role="alert">{changed}</p>}
      <SummaryLines summary={preview.summary} />
      <div className="flex justify-end gap-2 pt-3"><Button variant="outline" disabled={confirm.busy} onClick={onClose}>Cancel</Button><Button disabled={confirm.busy} aria-busy={confirm.busy ? 'true' : undefined} onClick={() => void confirm.run()}>{publishLabel}{confirm.busy ? '…' : ''}</Button></div>
    </>;
  if (modal) return <Dialog open onOpenChange={open => !open && !confirm.busy && onClose()}>
    <DialogContent showCloseButton={false} className="max-h-[85vh] overflow-y-auto">
      <DialogTitle>Review publish</DialogTitle>
      <DialogDescription className="sr-only">What will be published for the selected sessions</DialogDescription>
      <div>{body}</div>
    </DialogContent>
  </Dialog>;
  return <section role="dialog" aria-label="Review publish" className="absolute right-4 top-14 z-50 w-80 rounded-lg border bg-background p-4 shadow-lg">
    <h2 className="font-semibold">Review publish</h2>
    {body}
  </section>;
}
