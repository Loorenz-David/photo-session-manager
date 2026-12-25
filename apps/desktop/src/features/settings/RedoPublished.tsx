import { useState } from 'react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { freshRead, reads, useWindowQuery } from '@/lib/query';
import { goTo } from '@/lib/routes';
import { illustratorRedoPublished } from '@/services/illustrations';

/** The words of Redo published drawings (book 08D §32 point 12, MC-DI11). */
export const REDO_WORDS = {
  heading: 'Published drawings',
  explain: 'Brings the drawings of published products up to date, with no AI cost. Nothing is sent to the shop until you publish a product again.',
  redo: 'Redo published drawings',
  /** The press, until the Mac has counted the sessions to redo. */
  looking: 'Looking…',
  progress: (done: number, total: number) => `${done} of ${total}`,
  ended: (redone: number, attention: number) => `${redone} redone, ${attention} need attention`,
  list: 'Need attention',
} as const;

/**
 * DS10 (book 08D MC-DI11): Settings → Illustrator → Redo published drawings. The Mac does the pass and keeps its state;
 * this shows the progress, how it ended, and each session it left as it was with what it needs. Pressing one opens it.
 */
export function RedoPublished() {
  const status = useWindowQuery(reads.illustratorRedo()).data;
  const [asking, setAsking] = useState(false);
  // A pass that found nothing to redo looks like none in the Mac's answer; after a press here its end is said anyway.
  const [asked, setAsked] = useState(false);
  const running = asking || status?.running === true;
  const attention = status?.attention ?? [];
  const ended = !running && status !== undefined && (asked || status.total > 0);

  const redo = async () => {
    setAsking(true);
    try {
      await illustratorRedoPublished();
      // The button stays off until the answer is the new pass's, never the last one's.
      await freshRead(reads.illustratorRedo());
      setAsked(true);
    } catch (cause) {
      toast.error(cause instanceof Error ? cause.message : (cause as { message?: string }).message ?? String(cause));
    } finally {
      setAsking(false);
    }
  };

  const label = !running ? REDO_WORDS.redo
    : asking || !status || status.total === 0 ? REDO_WORDS.looking : REDO_WORDS.progress(status.redone + attention.length, status.total);
  return (
    <div className="illustrator-row illustrator-row-top">
      <div className="illustrator-row-text">
        <b>{REDO_WORDS.heading}</b><span>{REDO_WORDS.explain}</span>
        {ended && <p role="status" className="health-detail">{REDO_WORDS.ended(status.redone, attention.length)}</p>}
        {!asking && attention.length > 0 && (
          <ul className="redo-attention" aria-label={REDO_WORDS.list}>
            {attention.map(entry => (
              <li key={entry.session_id}>
                <button type="button" onClick={() => goTo(`#/session/${entry.session_id}`)}>
                  <b>{entry.title || `Session ${entry.session_id}`}</b>
                  {entry.needs.map(need => <span key={need}>{need}</span>)}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <Button type="button" variant="outline" size="sm" disabled={running} onClick={() => void redo()}>{label}</Button>
    </div>
  );
}
