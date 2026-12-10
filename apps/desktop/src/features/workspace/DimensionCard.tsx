import { Check } from 'lucide-react';
import { SendBackPopover } from './SendBackPopover';
import { illustrationApprove, illustrationCancel, illustrationCancelSource, illustrationDraw, illustrationNotOnPiece, illustrationRedraw, illustrationShowAgain, illustrationUnapprove, illustrationUrl, illustrationUseOther, type IllustrationCard } from '@/services/illustrations';

/** What the strip gives a card and the large view to act with. */
export type DimensionHandlers = {
  sessionId: number;
  /** Approve is offered on a drawing that passed its check only while approval is on (08D §5.5). */
  needsApproval: boolean;
  busy: boolean;
  /** Runs one command, then reloads the strip. */
  run: (action: () => Promise<unknown>) => void;
  onRemove: (card: IllustrationCard) => void;
  /** Reloads the strip after something a card's own popover did. */
  reload: () => void;
  onPlace: (card: IllustrationCard) => void;
  onKeep: (card: IllustrationCard) => void;
  /** IC4 (TP4): Send back's "Tap the piece on the photo": the large view on Photo in tap mode, with the typed note. */
  onTapPiece?: (card: IllustrationCard, note: string | null) => void;
};

export type DimensionAction = 'approve' | 'unapprove' | 'use_other' | 'place' | 'not_on_piece' | 'send_back' | 'redraw' | 'keep' | 'remove' | 'cancel' | 'draw';
const LABEL: Record<DimensionAction, string> = {
  approve: 'Approve', unapprove: 'Unapprove', use_other: 'Use other attempt', place: 'Place points', send_back: 'Send back', redraw: 'Redraw',
  keep: 'Keep as guide', remove: 'Remove', cancel: 'Cancel', draw: 'Draw',
  not_on_piece: 'Not on this piece',
};

/** The state's pill (08D §7.1); none while waiting, drawing or removed. `IllustrationState` is the engine's list. */
export function pillOf(card: IllustrationCard): { text: string; tone: 'review' | 'ok' | 'idle' | 'bad' } | null {
  if (card.approved && (card.state === 'to_check' || card.state === 'needs_check')) return { text: 'Approved', tone: 'ok' };
  switch (card.state) {
    case 'needs_points': return { text: 'Needs points', tone: 'review' };
    case 'needs_check': return { text: 'Needs check', tone: 'review' };
    case 'to_check': return { text: 'To check', tone: 'idle' };
    case 'out_of_date': return { text: 'Out of date', tone: 'idle' };
    case 'failed': return { text: 'Failed', tone: 'bad' };
    default: return null;
  }
}

/** The line a card says under its drawing: where it waits, what is missing, or why it needs a look. */
export function wordsOf(card: IllustrationCard): string | null {
  switch (card.state) {
    case 'waiting': return card.shot === null ? 'waiting for its shot' : `waiting for shot ${card.shot}`;
    case 'drawing': return 'Drawing…';
    // The engine's reason names the spot to find ("Show where "<spot>" is"); `unplaced` holds the lines' names, not spots.
    case 'needs_points': return card.reason ?? 'Show where the line goes';
    case 'needs_check':
    case 'failed': return card.reason;
    default: return null;
  }
}

/** The actions of a state, in the order of 08D §7.1's table. */
export function actionsOf(card: IllustrationCard, needsApproval: boolean): DimensionAction[] {
  const id = card.illustration_id;
  switch (card.state) {
    case 'drawing': return id !== null || card.source_photo_id !== null ? ['cancel'] : [];
    case 'removed': return ['draw'];
    case 'waiting': return [];
  }
  if (id === null) return [];
  switch (card.state) {
    case 'needs_points': return card.offer_not_on_piece ? ['place', 'not_on_piece', 'remove'] : ['place', 'remove'];
    // A drawing that did not pass its check is never published without Approve, even with approval off.
    case 'needs_check': return [card.approved ? 'unapprove' : 'approve', ...(card.other_attempt ? ['use_other' as const] : []), 'send_back', 'redraw', 'remove'];
    case 'to_check': return [...(card.approved ? ['unapprove' as const] : needsApproval ? ['approve' as const] : []), 'place', 'send_back', 'redraw', 'remove', 'keep'];
    case 'out_of_date':
    case 'failed': return ['redraw', 'remove'];
    default: return [];
  }
}

/** The one dark button of a state: Approve, or Place points while points are missing. */
export function primaryOf(card: IllustrationCard): DimensionAction | null {
  return card.state === 'needs_points' ? 'place' : card.state === 'to_check' || card.state === 'needs_check' ? 'approve' : null;
}

export function DimensionActions({ card, handlers, primary = false, className }: { card: IllustrationCard; handlers: DimensionHandlers; primary?: boolean; className: string }) {
  const id = card.illustration_id;
  const press = (action: DimensionAction) => {
    switch (action) {
      case 'approve': return handlers.run(() => illustrationApprove(id!));
      case 'unapprove': return handlers.run(() => illustrationUnapprove(id!));
      case 'use_other': return handlers.run(() => illustrationUseOther(id!));
      case 'redraw': return handlers.run(() => illustrationRedraw(id!));
      case 'draw': return handlers.run(() => illustrationDraw(handlers.sessionId, card.view_id));
      // A view's first drawing has no illustration yet: it is cancelled by its source photo.
      case 'cancel': return handlers.run(() => (id !== null ? illustrationCancel(id) : illustrationCancelSource(handlers.sessionId, card.source_photo_id!)));
      case 'remove': return handlers.onRemove(card);
      case 'place': return handlers.onPlace(card);
      case 'not_on_piece': return handlers.run(() => illustrationNotOnPiece(id!, card.offer_not_on_piece!.line_id));
      case 'send_back': return undefined;
      case 'keep': return handlers.onKeep(card);
    }
  };
  const actions = actionsOf(card, handlers.needsApproval);
  if (actions.length === 0) return null;
  const dark = primary ? primaryOf(card) : null;
  return <div className={className}>
    {actions.map(action => action === 'send_back'
      ? <SendBackPopover key={action} card={card} disabled={handlers.busy} onSent={handlers.reload}
          onTapPiece={handlers.onTapPiece ? note => handlers.onTapPiece!(card, note) : undefined} />
      : <button key={action} type="button" disabled={handlers.busy} data-primary={action === dark || undefined} onClick={() => press(action)}>{LABEL[action]}</button>)}
  </div>;
}

export function LeftOutLines({ card, handlers }: { card: IllustrationCard; handlers: DimensionHandlers }) {
  if (!['to_check', 'needs_check', 'needs_points'].includes(card.state)) return null;
  return <>{(card.left_out ?? []).map(line =>
    <p key={line.line_id} className="dimension-left-out">{line.name} is left out · <button type="button" disabled={handlers.busy} onClick={() => handlers.run(() => illustrationShowAgain(card.illustration_id!, line.line_id))}>Show it again</button></p>
  )}</>;
}

export function DimensionPill({ card }: { card: IllustrationCard }) {
  const pill = pillOf(card);
  if (!pill) return null;
  return <span className="dimension-pill" data-tone={pill.tone}>{pill.text === 'Approved' && <Check aria-hidden />}{pill.text}</span>;
}

export function ProgressDots() {
  return <span className="dimension-dots" data-testid="progress-dots" aria-hidden><i /><i /><i /></span>;
}

/**
 * ID3 (08D §7.1): one view's card in the Dimensions strip — its drawing, its name, its state pill and the state's
 * actions. The drawing opens the large view.
 */
export function DimensionCard({ card, handlers, onOpen }: { card: IllustrationCard; handlers: DimensionHandlers; onOpen: (card: IllustrationCard) => void }) {
  const words = wordsOf(card);
  const shown = card.webp_path !== null && card.state !== 'removed';
  return (
    <article className="dimension-card" aria-label={card.name} data-state={card.state} data-approved={card.approved || undefined}>
      <button type="button" className="dimension-card-open" aria-label={`Open ${card.name}`} onClick={() => onOpen(card)}>
        {shown && <img className="dimension-card-image checker" src={illustrationUrl(card.webp_path!)} alt={`${card.name} drawing`} data-faded={card.state === 'out_of_date' || card.state === 'drawing' || undefined} />}
        {card.state === 'needs_points' && (
          <svg className="dimension-unplaced" data-testid="unplaced-line" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
            <line x1="82" y1="22" x2="82" y2="78" />
          </svg>
        )}
      </button>
      {/* LC7 (e): a repeated-parts line's entries, in order, under the drawing. */}
      {(card.captions ?? []).map(caption => <p key={caption} className="dimension-card-caption">{caption}</p>)}
      <header className="dimension-card-head">
        <strong>{card.name}</strong>
        <DimensionPill card={card} />
      </header>
      {words && <p className={card.state === 'needs_check' || card.state === 'failed' ? 'dimension-card-reason' : 'dimension-card-state'}>{words}{card.state === 'drawing' && <ProgressDots />}</p>}
      <LeftOutLines card={card} handlers={handlers} />
      <DimensionActions card={card} handlers={handlers} className="dimension-card-actions" />
    </article>
  );
}
