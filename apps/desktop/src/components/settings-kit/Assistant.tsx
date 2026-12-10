import { useEffect, useRef } from 'react';
import { motion } from 'motion/react';
import { useAssistantState, type AssistantEntry, type AssistantItem } from './AssistantProvider';

/** The pill's words for a waiting item (§4.9). */
const STATE_WORDS: Record<AssistantItem['state'], string> = {
  question: 'needs your answer',
  proposed: 'has a proposal',
  unplaced: "can't tell what it is",
};

/** `--dur-med` and `--ease-out` (tokens.css), for Motion. */
const ENTER = { duration: 0.28, ease: [0.22, 1, 0.36, 1] as [number, number, number, number] };

/** Another layer that owns Esc before the card does (a menu, a select's list, a dialog). */
function layerAbove(): boolean {
  return document.querySelector('[role="menu"], [role="listbox"], [role="dialog"], [role="alertdialog"]') !== null;
}

/** Esc inside a field is the field's own (it puts the saved text back). */
function inField(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])') !== null;
}

/** The newest waiting item over every registered page (AS.3). */
function newest(entries: AssistantEntry[]): { entry: AssistantEntry; item: AssistantItem } | null {
  let found: { entry: AssistantEntry; item: AssistantItem } | null = null;
  for (const entry of entries) for (const item of entry.registration.pending) if (!found || item.at > found.item.at) found = { entry, item };
  return found;
}

/** The app-wide Assistant (AS, MC-VA5, VA-D4): mounted once per window, fixed at the bottom right. Nothing while no
 *  page is registered. Folded: the circle, the badge (everything that waits) and the pill (the newest waiting item).
 *  Open: the card of the most recently registered page. It opens when that page's selection changes or the pill or
 *  circle is clicked, and stays open until minimised; waiting items never open it. */
export function Assistant() {
  const { entries, open, setOpen } = useAssistantState();
  const shown = entries.length > 0 ? entries[entries.length - 1] : null;

  // AS.5: open when the shown page's selection changes to another item; the first sight of a page opens nothing.
  const seen = useRef<{ order: number; selection: string | null } | null>(null);
  const order = shown?.order ?? null;
  const selection = shown?.registration.selection ?? null;
  useEffect(() => {
    const before = seen.current;
    seen.current = order === null ? null : { order, selection };
    if (order !== null && before && before.order === order && selection !== null && selection !== before.selection) setOpen(true);
  }, [order, selection, setOpen]);

  // VA-D18: Esc folds the card when it is the topmost layer; the press goes no further (the page behind keeps its own).
  // A field's Esc is the field's; a page that holds something of its own to let go (`layer`) gets the press first.
  const present = shown !== null;
  const pageLayer = shown?.registration.layer === true;
  useEffect(() => {
    if (!open || !present || pageLayer) return;
    function onKey(event: KeyboardEvent) {
      if (event.key !== 'Escape' || event.defaultPrevented || layerAbove() || inField(event.target)) return;
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
    }
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [open, present, pageLayer, setOpen]);

  if (!shown) return null;
  const registration = shown.registration;

  if (open) return <div className="sk-assistant">
    <motion.section className="sk-assistant-card" role="region" aria-label="Assistant" initial={{ opacity: 0, y: 12, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} transition={ENTER}>
      <header className="sk-assistant-header">
        <span className="sk-assistant-name">✦ Assistant</span>
        <span className="sk-assistant-context">{registration.contextLabel}</span>
        <button type="button" className="sk-assistant-minimise" aria-label="Minimise" onClick={() => setOpen(false)}>–</button>
      </header>
      {registration.selection !== null
        ? <div className="sk-assistant-subject">{registration.renderSubject(registration.selection)}</div>
        : <p className="sk-assistant-empty">{registration.unavailable ?? registration.emptyText}</p>}
      <div className="sk-assistant-body">{registration.renderBody(registration.selection)}</div>
    </motion.section>
  </div>;

  const waiting = entries.reduce((sum, entry) => sum + entry.registration.pending.length, 0);
  const pill = newest(entries);
  return <div className="sk-assistant">
    {pill && <motion.button type="button" className="sk-assistant-pill" initial={{ opacity: 0, x: 8 }} animate={{ opacity: 1, x: 0 }} transition={ENTER}
      onClick={() => { setOpen(true); pill.entry.registration.select(pill.item.id); }}>
      <span className="sk-assistant-pill-dot" aria-hidden="true" />
      <span className="sk-assistant-pill-name">{pill.item.name}</span>
      <span aria-hidden="true"> · </span>
      <span className="sk-assistant-pill-state">{STATE_WORDS[pill.item.state]}</span>
    </motion.button>}
    <motion.button type="button" className="sk-assistant-circle" aria-label="Assistant" data-unavailable={registration.unavailable !== null ? 'true' : undefined}
      initial={{ scale: 0.9 }} animate={{ scale: 1 }} transition={ENTER} onClick={() => setOpen(true)}>
      <span aria-hidden="true">✦</span>
      {waiting > 0 && <span className="sk-assistant-badge">{waiting}</span>}
    </motion.button>
  </div>;
}
