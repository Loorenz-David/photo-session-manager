import { useState } from 'react';
import { Dialog, Popover } from 'radix-ui';
import { toast } from 'sonner';
import { reads, useWindowQuery } from '@/lib/query';
import { CANCEL, START_OVER, START_OVER_ENTRY, START_OVER_QUESTION, statusLine } from '@/lib/measuring/words';
import { measuringStartOver, tapeReconnect, type RunView } from '@/services/measuring';
import { errorText, runAction } from './runAction';

/** Whether any dimension of the run holds a value (a list counts with one entry): Start over has something to clear. */
export function anyMeasured(run: RunView): boolean {
  return run.steps.some(step => step.available && (step.value != null || (step.entries ?? []).some(entry => entry.value != null)));
}

/**
 * MT2·U1 (book 10I §What the photographer gets item 1, MC-MT5; the design's small menu): the ⋯ button and its menu —
 * TAPE, the tape's name, its status line, battery and Reconnect tape. The button carries a mark only while the tape
 * needs action. The tape's state is the window's kept answer (`tape_changed` writes it whole).
 * MTC2 (10I §Corrections 8): on the Dimensions page the menu also offers "Start over…", which asks first and is
 * disabled while no dimension has a value.
 */
export function TapeMenu({ run }: { run: RunView }) {
  const tape = useWindowQuery(reads.tape()).data;
  const [open, setOpen] = useState(false);
  const [asking, setAsking] = useState(false);
  const needsAction = tape?.status === 'needs_action';
  const reconnect = () => { tapeReconnect().catch(error => toast.error(errorText(error))); };
  const onDimensions = run.page === 'dimensions';
  const startOver = () => {
    setAsking(false);
    void runAction(() => measuringStartOver(run.run_id));
  };
  return <>
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button type="button" className="mt-icon-button" aria-label="More options" data-needs-action={needsAction ? 'true' : undefined}>
          <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="5" cy="12" r="1.8" /><circle cx="12" cy="12" r="1.8" /><circle cx="19" cy="12" r="1.8" /></svg>
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content className="mt-menu" aria-label="More options" align="end" sideOffset={6}>
          <div className="mt-caps">Tape</div>
          <div className="mt-menu-tape">
            <span className="mt-menu-dot" data-status={tape?.status ?? 'unknown'} aria-hidden="true" />
            <div className="mt-menu-text">
              {tape?.name && <div className="mt-menu-name">{tape.name}</div>}
              <div className="mt-menu-status">{statusLine(tape, run.views)}</div>
            </div>
            {tape?.battery != null && <span className="mt-mono mt-menu-battery">{tape.battery}%</span>}
          </div>
          <button type="button" className="mt-menu-button" onClick={reconnect}>Reconnect tape</button>
          {onDimensions && <>
            <div className="mt-menu-rule" aria-hidden="true" />
            <button type="button" className="mt-menu-item" disabled={!anyMeasured(run)} onClick={() => { setOpen(false); setAsking(true); }}>{START_OVER_ENTRY}</button>
          </>}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
    <Dialog.Root open={asking} onOpenChange={setAsking}>
      <Dialog.Portal>
        <Dialog.Overlay className="mt-confirm-dim" />
        <Dialog.Content className="mt-confirm" aria-describedby={undefined}>
          <Dialog.Title className="mt-confirm-text">{START_OVER_QUESTION}</Dialog.Title>
          <div className="mt-confirm-foot">
            <Dialog.Close asChild><button type="button" className="mt-menu-button">{CANCEL}</button></Dialog.Close>
            <button type="button" className="mt-dark-button" onClick={startOver}>{START_OVER}</button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  </>;
}
