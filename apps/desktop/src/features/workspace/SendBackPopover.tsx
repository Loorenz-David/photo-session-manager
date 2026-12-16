import { useState } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Textarea } from '@/components/ui/textarea';
import { illustrationSendBack, type IllustrationCard } from '@/services/illustrations';
import { busyWords } from './drawingWords';

/** What the engine's refusal at the day's limit says here (its code is `correction_limit`). */
export const CORRECTION_LIMIT = 'No corrections left today for this drawing.';

/**
 * ID3 (08D §7.3): "Send back" — a popover from the button with a note saying what is wrong in the drawing, and the
 * day's counter. The note never changes a number. A refusal keeps the note and says why.
 */
export function SendBackPopover({ card, disabled, onSent, onTapPiece, queue }: {
  card: IllustrationCard; disabled: boolean; onSent: () => void; onTapPiece?: (note: string | null) => void;
  /** UCb (RT.4): the strip's drawings lane — "Waiting…" on the card at once, the list read again when accepted. */
  queue?: (viewId: number, action: () => Promise<unknown>) => Promise<void>;
}) {
  const [open, setOpen] = useState(false);
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const atLimit = card.corrections_today >= card.max_corrections;

  const send = async () => {
    setBusy(true);
    setError(null);
    try {
      const sent = () => illustrationSendBack(card.illustration_id!, note.trim());
      if (queue) await queue(card.view_id, sent);
      else await sent();
      setOpen(false);
      setNote('');
      if (!queue) onSent();
    } catch (cause) {
      const failure = cause as { code?: string; message?: string };
      // RT.3: a busy run answers in the popover as on the card ("Already drawing" / "Already waiting").
      setError(failure.code === 'correction_limit' ? CORRECTION_LIMIT : busyWords(cause) ?? (cause instanceof Error ? cause.message : failure.message ?? String(cause)));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Popover open={open} onOpenChange={next => { setOpen(next); if (!next) setError(null); }}>
      <PopoverTrigger asChild><button type="button" disabled={disabled}>Send back</button></PopoverTrigger>
      <PopoverContent className="send-back" aria-label="Send back to the illustrator">
        <strong>Send back to the illustrator</strong>
        <p className="send-back-help">Say what is wrong in the drawing. Numbers come from the fields and cannot be changed here.</p>
        <Textarea aria-label="What is wrong in the drawing" value={note} onChange={event => setNote(event.target.value)} />
        {error && <p role="alert" className="send-back-error">{error}</p>}
        {onTapPiece && (
          // IC4 (TP4): the drawing shows the wrong object — point at the right one; the note goes with it.
          <button type="button" className="send-back-tap" onClick={() => { const typed = note.trim(); setOpen(false); setNote(''); onTapPiece(typed === '' ? null : typed); }}>
            Tap the piece on the photo
          </button>
        )}
        <div className="send-back-foot">
          <span className="send-back-count">{card.corrections_today} of {card.max_corrections} today</span>
          <button type="button" onClick={() => setOpen(false)}>Cancel</button>
          <button type="button" data-primary disabled={busy || atLimit || note.trim() === ''} onClick={() => void send()}>Send back</button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
