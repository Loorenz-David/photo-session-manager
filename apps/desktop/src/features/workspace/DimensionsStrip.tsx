import { Check } from 'lucide-react';
import { useState } from 'react';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import {
  illustrationApprove,
  illustrationCancel,
  illustrationDraw,
  illustrationRedraw,
  illustrationRemove,
  illustrationUnapprove,
  illustrationUrl,
  type IllustrationCard,
} from '@/services/illustrations';
import { useIllustrations } from './useIllustrations';

/** The words a card shows for its state (08D §7.1). */
function stateWords(card: IllustrationCard): string {
  switch (card.state) {
    case 'waiting':
      return card.shot === null ? 'waiting for its shot' : `waiting for shot ${card.shot}`;
    case 'drawing':
      return 'Drawing…';
    case 'needs_points':
      return card.unplaced.length > 0 ? `Show where ${card.unplaced.join(', ')} goes` : 'Needs points';
    case 'needs_check':
      return card.approved ? 'Approved' : 'Needs a check';
    case 'to_check':
      return card.approved ? 'Approved' : 'To check';
    case 'out_of_date':
      return 'Out of date';
    case 'failed':
      return 'Not drawn';
    case 'removed':
      return 'Removed';
    default:
      return card.state;
  }
}

const DRAWN = new Set(['to_check', 'needs_check']);

/**
 * ID2 (08D §7.1, simple strip): the Dimensions section below Condition, one card per guide view of the session's item
 * type. Shown only when the list has cards. ID3 replaces the cards with the full set; the commands stay.
 */
export function DimensionsStrip({ sessionId }: { sessionId: number }) {
  const { view, reload } = useIllustrations(sessionId);
  const [removing, setRemoving] = useState<IllustrationCard | null>(null);
  const [busy, setBusy] = useState(false);
  if (!view || view.cards.length === 0) return null;

  const act = async (action: () => Promise<void>) => {
    setBusy(true);
    try {
      await action();
    } catch {
      // The refusal leaves the card as it is; the reload shows the current state.
    } finally {
      setBusy(false);
      await reload();
    }
  };

  return (
    <section className="panel-section dimensions-strip" aria-label="Dimensions">
      <h3 className="section-caps">
        Dimensions <span>{view.cards.length}</span>
      </h3>
      <div className="dimensions-cards">
        {view.cards.map(card => {
          const id = card.illustration_id;
          const drawn = DRAWN.has(card.state);
          return (
            <article key={card.view_id} className="dimension-card" aria-label={card.name} data-state={card.state} data-approved={card.approved || undefined}>
              <header className="dimension-card-head">
                <strong>{card.name}</strong>
                {card.approved && <Check aria-label="Approved" className="dimension-approved" />}
              </header>
              {card.webp_path && card.state !== 'removed' && (
                <img
                  className="dimension-card-image"
                  src={illustrationUrl(card.webp_path)}
                  alt={`${card.name} drawing`}
                  style={card.state === 'out_of_date' ? { opacity: 0.45 } : undefined}
                />
              )}
              <p className="dimension-card-state">{stateWords(card)}</p>
              {card.reason && (card.state === 'needs_check' || card.state === 'failed') && <p className="dimension-card-reason">{card.reason}</p>}
              <div className="dimension-card-actions">
                {id !== null && drawn && !card.approved && (
                  <button type="button" disabled={busy} onClick={() => void act(() => illustrationApprove(id))}>Approve</button>
                )}
                {id !== null && drawn && card.approved && (
                  <button type="button" disabled={busy} onClick={() => void act(() => illustrationUnapprove(id))}>Unapprove</button>
                )}
                {id !== null && card.state === 'drawing' && (
                  <button type="button" disabled={busy} onClick={() => void act(() => illustrationCancel(id))}>Cancel</button>
                )}
                {id !== null && (drawn || card.state === 'out_of_date' || card.state === 'failed') && (
                  <button type="button" disabled={busy} onClick={() => void act(() => illustrationRedraw(id))}>Redraw</button>
                )}
                {(card.state === 'removed' || (id === null && card.state === 'waiting' && card.shot === null)) && (
                  <button type="button" disabled={busy} onClick={() => void act(() => illustrationDraw(sessionId, card.view_id))}>Draw</button>
                )}
                {id !== null && card.state !== 'removed' && card.state !== 'drawing' && card.state !== 'waiting' && (
                  <button type="button" disabled={busy} onClick={() => setRemoving(card)}>Remove</button>
                )}
              </div>
            </article>
          );
        })}
      </div>
      <Dialog open={removing !== null} onOpenChange={open => { if (!open) setRemoving(null); }}>
        <DialogContent>
          <DialogTitle>Remove the {removing?.name} drawing?</DialogTitle>
          <DialogDescription>The drawing is deleted. It is not drawn again until you press Draw.</DialogDescription>
          <DialogFooter>
            <button type="button" onClick={() => setRemoving(null)}>Keep it</button>
            <button
              type="button"
              onClick={() => {
                const card = removing;
                setRemoving(null);
                if (card?.illustration_id != null) {
                  const id = card.illustration_id;
                  void act(() => illustrationRemove(id));
                }
              }}
            >
              Remove
            </button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
