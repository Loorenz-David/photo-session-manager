import { Check } from 'lucide-react';
import { SendBackPopover } from './SendBackPopover';
import { DRAWING_WORDS, PLACE_WORDS, SHOT_WORDS, SIZE_WORDS, noteWords, queuedWords, useDrawingNote, type DrawingNote } from './drawingWords';
import { illustrationApprove, illustrationCancel, illustrationCancelSource, illustrationDraw, illustrationNotOnPiece, illustrationRedraw, illustrationShotFollow, illustrationShowAgain, illustrationUnapprove, illustrationUrl, illustrationUseOther, type IllustrationCard } from '@/services/illustrations';

/** What the strip gives a card and the large view to act with. */
export type DimensionHandlers = {
  sessionId: number;
  /** Approve is offered on a drawing that passed its check only while approval is on (08D §5.5). */
  needsApproval: boolean;
  busy: boolean;
  /** Runs one command, then reloads the strip. */
  run: (action: () => Promise<unknown>) => void;
  /**
   * UCb (RT.3–RT.4): runs an action that queues a drawing run for the card's view: "Waiting…" at once, "Already …" on
   * a busy refusal (the promise rejects then, and on any other refusal). Without it the action goes through `run`.
   */
  queue?: (viewId: number, action: () => Promise<unknown>) => Promise<void>;
  onRemove: (card: IllustrationCard) => void;
  /** Reloads the strip after something a card's own popover did. */
  reload: () => void;
  onPlace: (card: IllustrationCard) => void;
  /** IC4 (TP4): Send back's "Tap the piece on the photo": the large view on Photo in tap mode, with the typed note. */
  onTapPiece?: (card: IllustrationCard, note: string | null) => void;
  /** UCm (SC.6): "Use another shot" opens the picker of the session's photos for the card's view. */
  onUseAnotherShot?: (card: IllustrationCard) => void;
  /** DS10 (08D §32 point 3): opens Settings › Views on the card's view ("Set up this view in Settings › Views"). */
  onSetUp?: (card: IllustrationCard) => void;
};

export type DimensionAction = 'approve' | 'unapprove' | 'use_other' | 'place' | 'not_on_piece' | 'send_back' | 'redraw' | 'remove' | 'cancel' | 'draw'
  | 'use_another_shot' | 'back_to_shot';
const LABEL: Record<Exclude<DimensionAction, 'back_to_shot'>, string> = {
  approve: 'Approve', unapprove: 'Unapprove', use_other: 'Use other attempt', place: 'Place points', send_back: 'Send back', redraw: 'Redraw',
  remove: 'Remove', cancel: 'Cancel', draw: 'Draw',
  not_on_piece: 'Not on this piece',
  use_another_shot: SHOT_WORDS.useAnother,
};

/** An action's button words; Back to shot N names the card's shot (UCm, §4.4). */
export function labelOf(action: DimensionAction, card: IllustrationCard): string {
  return action === 'back_to_shot' ? SHOT_WORDS.backTo(card.shot) : LABEL[action];
}

/** UCm (SC.2, SC.5): whether the owner's chosen shot is in force for the card's view. */
export const shotChosen = (card: IllustrationCard) => card.chosen_photo_id !== null && card.chosen_photo_id !== undefined;

/** The state's pill (08D §7.1); none while waiting, drawing or removed. `IllustrationState` is the engine's list. */
export function pillOf(card: IllustrationCard): { text: string; tone: 'review' | 'ok' | 'idle' | 'bad' } | null {
  if (card.approved && (card.state === 'to_check' || card.state === 'needs_check')) return { text: card.approved_by_publish ? 'Approved by publishing' : 'Approved', tone: 'ok' };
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
    // UCl (08D §30.3): a view without a drawing says what its shot is doing.
    case 'waiting': return SHOT_WORDS.waiting(card.shot);
    case 'preparing': return SHOT_WORDS.preparing(card.shot);
    case 'ready': return SHOT_WORDS.ready(card.shot);
    // DS6 (08D MC-DI12): a view that cannot be sized yet; `reason` holds the missing measurements' names.
    case 'not_set_up': return SIZE_WORDS.notSetUp;
    case 'waiting_values': return SIZE_WORDS.values(card.reason);
    case 'too_many_lines': return SIZE_WORDS.tooManyLines;
    // UCb (QS.2): a queued run says its place in line; "Drawing…" only while it runs.
    case 'queued': return queuedWords(card.queue_before);
    case 'drawing': return DRAWING_WORDS.drawing;
    // The engine's reason names the spot to find ("Show where "<spot>" is"); `unplaced` holds the lines' names, not spots.
    case 'needs_points': return card.reason ?? 'Show where the line goes';
    // UCo (CP.5): a flagged drawing with lines missing says both: "<reason> · <names> to place".
    case 'needs_check': return linesToPlace(card) ? [card.reason, PLACE_WORDS.toPlace(card.unplaced)].filter(Boolean).join(PLACE_WORDS.join) : card.reason;
    case 'failed': return card.reason;
    default: return null;
  }
}

/** UCo (08D §31.1, CP.5): a drawing with at least one line without a place. */
const linesToPlace = (card: IllustrationCard) => (card.unplaced ?? []).length > 0;

/** DS10 (MC-DI12): the states in which the view cannot be drawn whatever is pressed: it waits, it has not failed. */
const WAITING_STATES = new Set(['waiting', 'not_set_up', 'waiting_values', 'too_many_lines']);
export const isWaiting = (card: IllustrationCard) => WAITING_STATES.has(card.state);

/**
 * The actions of a state, in the order of 08D §7.1's table; UCm (SC.5): then Use another shot in every state but
 * drawing, and Back to shot N while a chosen shot is in force. DS10 (MC-DI12): a view that has no size yet refuses
 * another shot, so it is not offered there.
 */
export function actionsOf(card: IllustrationCard, needsApproval: boolean): DimensionAction[] {
  const actions = stateActionsOf(card, needsApproval);
  if (card.state === 'drawing') return actions;
  const unsized = card.state === 'not_set_up' || card.state === 'waiting_values';
  return [...actions, ...(unsized ? [] : ['use_another_shot' as const]), ...(shotChosen(card) ? ['back_to_shot' as const] : [])];
}

function stateActionsOf(card: IllustrationCard, needsApproval: boolean): DimensionAction[] {
  const id = card.illustration_id;
  switch (card.state) {
    case 'queued':
    case 'drawing': return id !== null || card.source_photo_id !== null ? ['cancel'] : [];
    case 'removed': return ['draw'];
    case 'waiting':
    case 'preparing': return [];
    // UCl (D7): the shot is in place but will not be drawn by itself: Draw (before the no-row return below).
    case 'ready': return ['draw'];
  }
  if (id === null) return [];
  switch (card.state) {
    case 'needs_points': return card.offer_not_on_piece ? ['place', 'not_on_piece', 'remove'] : ['place', 'remove'];
    // Both hand and publishing approvals can be undone here.
    // UCo (CP.5): Place points too while a line has no place.
    case 'needs_check': return [card.approved ? 'unapprove' : 'approve', ...(card.other_attempt ? ['use_other' as const] : []),
      ...(linesToPlace(card) ? ['place' as const] : []), 'send_back', 'redraw', 'remove'];
    case 'to_check': return [...(card.approved ? ['unapprove' as const] : needsApproval ? ['approve' as const] : []), 'place', 'send_back', 'redraw', 'remove'];
    case 'out_of_date':
    case 'failed': return ['redraw', 'remove'];
    default: return [];
  }
}

/** The one dark button of a state: Approve, or Place points while points are missing (UCo D18: also on a needs-check card). */
export function primaryOf(card: IllustrationCard): DimensionAction | null {
  if (card.state === 'needs_points' || (card.state === 'needs_check' && linesToPlace(card))) return 'place';
  return card.state === 'to_check' || card.state === 'needs_check' ? 'approve' : null;
}

/**
 * UCb (RT.3–RT.4): what the card says — a note (an accepted action, a refusal) over its state's words — and whether that
 * line is a reason (needs check, failed) or a state.
 */
export function cardWords(card: IllustrationCard, note: DrawingNote | undefined): { text: string | null; reason: boolean; dots: boolean } {
  const noted = noteWords(card.state, note);
  if (noted !== null) return { text: noted, reason: false, dots: false };
  return { text: wordsOf(card), reason: card.state === 'needs_check' || card.state === 'failed', dots: card.state === 'drawing' };
}

/** The card's words as the small card and the large view show them; DS10: "Set up this view…" leads to that view. */
export function CardWords({ card, said, handlers }: { card: IllustrationCard; said: ReturnType<typeof cardWords>; handlers: DimensionHandlers }) {
  if (handlers.onSetUp && said.text === SIZE_WORDS.notSetUp) {
    return <button type="button" className="dimension-set-up" onClick={() => handlers.onSetUp!(card)}>{said.text}</button>;
  }
  return <>{said.text}{said.dots && <ProgressDots />}</>;
}

/** A drawing that waits or runs shows faded behind its words. */
export const fadedOf = (card: IllustrationCard) => card.state === 'out_of_date' || card.state === 'drawing' || card.state === 'queued';

/** UCb (RT.4): an action that queues a run, through the strip's drawings lane when it has one. */
export function queueAction(handlers: DimensionHandlers, card: IllustrationCard, action: () => Promise<unknown>): void {
  if (handlers.queue) void handlers.queue(card.view_id, action).catch(() => undefined);
  else handlers.run(action);
}

export function DimensionActions({ card, handlers, primary = false, className }: { card: IllustrationCard; handlers: DimensionHandlers; primary?: boolean; className: string }) {
  const id = card.illustration_id;
  const press = (action: DimensionAction) => {
    switch (action) {
      case 'approve': return handlers.run(() => illustrationApprove(id!));
      case 'unapprove': return handlers.run(() => illustrationUnapprove(id!));
      case 'use_other': return queueAction(handlers, card, () => illustrationUseOther(id!));
      case 'redraw': return queueAction(handlers, card, () => illustrationRedraw(id!));
      case 'draw': return queueAction(handlers, card, () => illustrationDraw(handlers.sessionId, card.view_id));
      // A view's first drawing has no illustration yet: it is cancelled by its source photo.
      case 'cancel': return handlers.run(() => (id !== null ? illustrationCancel(id) : illustrationCancelSource(handlers.sessionId, card.source_photo_id!)));
      case 'remove': return handlers.onRemove(card);
      case 'place': return handlers.onPlace(card);
      case 'not_on_piece': return handlers.run(() => illustrationNotOnPiece(id!, card.offer_not_on_piece!.line_id));
      case 'send_back': return undefined;
      case 'use_another_shot': return handlers.onUseAnotherShot?.(card);
      case 'back_to_shot': return queueAction(handlers, card, () => illustrationShotFollow(handlers.sessionId, card.view_id));
    }
  };
  const actions = actionsOf(card, handlers.needsApproval);
  if (actions.length === 0) return null;
  const dark = primary ? primaryOf(card) : null;
  return <div className={className}>
    {actions.map(action => action === 'send_back'
      ? <SendBackPopover key={action} card={card} disabled={handlers.busy} onSent={handlers.reload} queue={handlers.queue}
          onTapPiece={handlers.onTapPiece ? note => handlers.onTapPiece!(card, note) : undefined} />
      : <button key={action} type="button" disabled={handlers.busy} data-primary={action === dark || undefined} onClick={() => press(action)}>{labelOf(action, card)}</button>)}
  </div>;
}

export function LeftOutLines({ card, handlers }: { card: IllustrationCard; handlers: DimensionHandlers }) {
  if (!['to_check', 'needs_check', 'needs_points'].includes(card.state)) return null;
  return <>{(card.left_out ?? []).map((line, at) =>
    <p key={`${line.line_id}:${at}`} className="dimension-left-out">{line.name} is left out · <button type="button" disabled={handlers.busy} onClick={() => handlers.run(() => illustrationShowAgain(card.illustration_id!, line.line_id))}>Show it again</button></p>
  )}</>;
}

/** UCm (SC.5): "Shot chosen by you" under the state words while the owner's shot is in force. */
export function ShotChosenLine({ card }: { card: IllustrationCard }) {
  if (!shotChosen(card)) return null;
  return <p className="dimension-card-state" data-shot-chosen>{SHOT_WORDS.chosen}</p>;
}

export function DimensionPill({ card }: { card: IllustrationCard }) {
  const pill = pillOf(card);
  if (!pill) return null;
  return <span className="dimension-pill" data-tone={pill.tone}>{card.approved && <Check aria-hidden />}{pill.text}</span>;
}

export function ProgressDots() {
  return <span className="dimension-dots" data-testid="progress-dots" aria-hidden><i /><i /><i /></span>;
}

/**
 * ID3 (08D §7.1): one view's card in the Dimensions strip — its drawing, its name, its state pill and the state's
 * actions. The drawing opens the large view.
 */
export function DimensionCard({ card, handlers, onOpen }: { card: IllustrationCard; handlers: DimensionHandlers; onOpen: (card: IllustrationCard) => void }) {
  const words = cardWords(card, useDrawingNote(handlers.sessionId, card.view_id));
  const shown = card.webp_path !== null && card.state !== 'removed';
  return (
    <article className="dimension-card" aria-label={card.name} data-state={card.state} data-approved={card.approved || undefined}>
      <button type="button" className="dimension-card-open" aria-label={`Open ${card.name}`} onClick={() => onOpen(card)}>
        {shown && <img className="dimension-card-image checker" src={illustrationUrl(card.webp_path!)} alt={`${card.name} drawing`} data-faded={fadedOf(card) || undefined} />}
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
      {words.text && <p className={words.reason ? 'dimension-card-reason' : 'dimension-card-state'}><CardWords card={card} said={words} handlers={handlers} /></p>}
      <ShotChosenLine card={card} />
      <LeftOutLines card={card} handlers={handlers} />
      <DimensionActions card={card} handlers={handlers} className="dimension-card-actions" />
    </article>
  );
}
