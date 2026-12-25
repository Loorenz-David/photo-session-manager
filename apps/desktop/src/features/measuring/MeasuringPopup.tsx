import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import { useRef, useState } from 'react';
import { Dialog } from 'radix-ui';
import { reads, useWindowQuery } from '@/lib/query';
import { measuringBack, measuringClose, type RunView } from '@/services/measuring';
import { DimensionsStep } from './DimensionsStep';
import { PropertiesStep } from './PropertiesStep';
import { TapeMenu } from './TapeMenu';
import { runAction } from './runAction';
import { useNotice } from './useNotice';
import './measuring.css';

/**
 * MT2 (book 10I §The design "Mac", MC-MT6): the measuring popup (about 1000 × 620 over the dimmed session). Its header
 * holds the back arrow (Dimensions only), the item type with its id line below, the ⋯ tape menu and ×; the body is
 * Properties, then Dimensions. × (and Escape, as the design's ×) leaves the run: the Mac view detaches, every reading
 * already written stays. The popup shows only while the backend holds the Mac's view (`MeasuringHost`).
 * DS13 (10I rule 21, MC-MT19): × leaves a New session run too, and the session it opened stays open. An Open session the
 * Mac refuses (`values_missing`) keeps the popup and names what is missing until the next snapshot.
 */
export function MeasuringPopup({ run }: { run: RunView }) {
  const notice = useNotice(run.notice);
  const rev = useWindowQuery(reads.measuring()).data?.rev ?? 0;
  const latestRev = useRef(rev);
  latestRev.current = rev;
  const [refusal, setRefusal] = useState<{ rev: number; names: string } | null>(null);
  const refused = refusal !== null && refusal.rev === rev ? refusal.names : null;
  const refuse = (names: string) => setRefusal({ rev: latestRev.current, names });
  const close = () => { void runAction(() => measuringClose(run.run_id)); };
  const onDimensions = run.page === 'dimensions';
  const title = run.header.item_type || 'Measure';
  return <Dialog.Root open onOpenChange={open => { if (!open) close(); }}>
    <Dialog.Portal>
      <Dialog.Overlay className="mt-dim" />
      <Dialog.Content className="mt-popup" aria-describedby={undefined} onOpenAutoFocus={event => event.preventDefault()}>
        <header className="mt-header">
          {onDimensions
            ? <button type="button" className="mt-icon-button" aria-label="Back to properties" onClick={() => { void runAction(() => measuringBack(run.run_id)); }}>
              <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6" /></svg>
            </button>
            : <div className="mt-header-gap" />}
          <div className="mt-header-text">
            <Dialog.Title className="mt-header-title">{title}</Dialog.Title>
            <div className="mt-mono mt-header-id">{run.header.id_line}</div>
          </div>
          <TapeMenu run={run} />
          <button type="button" className="mt-icon-button" aria-label="Close" onClick={close}>
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
          </button>
        </header>
        {onDimensions
          ? <DimensionsStep run={run} notice={notice} refused={refused} onRefused={refuse} />
          : <PropertiesStep run={run} notice={notice.text} refused={refused} onRefused={refuse} />}
      </Dialog.Content>
    </Dialog.Portal>
  </Dialog.Root>;
}
