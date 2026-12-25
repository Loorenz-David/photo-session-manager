import { useCallback, useState } from 'react';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { DimensionHandlers } from './DimensionCard';
import { useIllustrations } from './useIllustrations';
import { useDrawingNotes } from './drawingWords';
import { openViewInSettings } from '@/features/settings/dimensions/useDimensionsNav';

export type DimensionStageState = {
  /** The session's drawings (the `qk.drawings(s)` key); null before the first answer or without a session. */
  view: IllustrationsView | null;
  reload: () => Promise<void>;
  /** What a card and the large view act with; null while there is no list. */
  handlers: DimensionHandlers | null;
  /** Opens a card's large view (on the drawing, not placing). */
  open: (card: IllustrationCard) => void;
  /** Closes the large view (placing and tap mode with it). */
  close: () => void;
  /** The card whose large view is open, its place in the session's list (1-based) and the list's length. */
  opened: IllustrationCard | null;
  index: number;
  total: number;
  placing: boolean;
  setPlacing: (placing: boolean) => void;
  tapRequest: { note: string | null } | null;
  /** The card the remove dialog asks about. */
  removing: IllustrationCard | null;
  setRemoving: (card: IllustrationCard | null) => void;
  /** Runs one command, then reads the list again (the strip's `run`). */
  run: (action: () => Promise<unknown>) => void;
  /** UCm (SC.6): the card whose "Use another shot" picker is open (found in the kept list), and its setter (a view id). */
  picking: IllustrationCard | null;
  setPicking: (viewId: number | null) => void;
};

/**
 * UCd (RV.2, RV.4): the Dimensions strip's handlers and its open-view state, shared by the strip and the AI review's
 * Drawings section so a card does the same thing in both places. The caller renders the cards, `DimensionStage` and the
 * remove dialog. The large view stays open while the list reloads (its card is found in the whole list).
 */
export function useDimensionStage(sessionId: number | undefined): DimensionStageState {
  const { view, reload } = useIllustrations(sessionId);
  const [removing, setRemoving] = useState<IllustrationCard | null>(null);
  const [openView, setOpenView] = useState<number | null>(null);
  const [placing, setPlacing] = useState(false);
  /** IC4 (TP4): Send back asked to tap the piece on the photo (a new object each time, so the large view re-enters tap mode). */
  const [tapRequest, setTapRequest] = useState<{ note: string | null } | null>(null);
  const [busy, setBusy] = useState(false);
  const [pickingView, setPicking] = useState<number | null>(null);
  // UCb (RT.3–RT.4): Draw, Redraw, Use other, Send back and Tap the piece say "Waiting…" at once and answer a refusal.
  const { queue } = useDrawingNotes(sessionId ?? -1, reload);

  const run = useCallback((action: () => Promise<unknown>) => {
    setBusy(true);
    void action()
      // The refusal leaves the card as it is; the reload shows the current state.
      .catch(() => undefined)
      .finally(() => { setBusy(false); return reload(); });
  }, [reload]);
  const open = useCallback((card: IllustrationCard) => { setOpenView(card.view_id); setPlacing(false); setTapRequest(null); }, []);
  const close = useCallback(() => { setOpenView(null); setPlacing(false); setTapRequest(null); }, []);

  const handlers: DimensionHandlers | null = view && sessionId !== undefined
    ? {
        sessionId, needsApproval: view.needs_approval, busy, run, queue, reload: () => void reload(), onRemove: setRemoving,
        // Points are placed on the large drawing: the card's button opens it there.
        onPlace: card => { setOpenView(card.view_id); setPlacing(true); },
        onTapPiece: (card, note) => { setOpenView(card.view_id); setPlacing(false); setTapRequest({ note }); },
        onUseAnotherShot: card => setPicking(card.view_id),
        onSetUp: card => void openViewInSettings(view.item_type, card.view_id),
      }
    : null;

  const cards = view?.cards ?? [];
  const openIndex = cards.findIndex(card => card.view_id === openView);
  const opened = openIndex < 0 ? null : cards[openIndex];
  const picking = cards.find(card => card.view_id === pickingView) ?? null;

  return { view, reload, handlers, open, close, opened, index: openIndex + 1, total: cards.length, placing, setPlacing, tapRequest, removing, setRemoving, run, picking, setPicking };
}
