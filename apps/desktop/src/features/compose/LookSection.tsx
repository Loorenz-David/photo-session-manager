import { useState, type ReactNode } from 'react';
import { toast } from 'sonner';
import { developBackToLook, developCopyTo, developSaveAsLook, developSetLook, type DevelopView } from '@/services/develop';
import type { SourceTag } from '@/features/workspace/useWorkspaceState';
import { openLookInSettings } from '@/features/settings/looks/useLooks';
import { AdjustPanel } from './AdjustPanel';
import { useDevelopControls } from './useDevelop';

/** A look the picker offers. */
export type LookOption = { id: number; name: string };

type Props = {
  view: DevelopView;
  /** The looks the picker lists (removed looks never among them). */
  looks: readonly LookOption[];
  /** The editor shows the photo's native rendering (PC-2: only then does the section work on its recipe). */
  nativeShown: boolean;
  /** The source tag of the editor's pill (its switch shows Native). */
  tag: SourceTag | null;
  /** The other photos of the selection (Copy to selected's targets). */
  others: readonly number[];
  /** SC9 (10L §Design): the clean-up block, between the look picker and "Adjust this photo…". */
  cleanup?: ReactNode;
};

/** NE9 Task 2 (10K §Design 2): where the photo's look came from, in the design's words. */
export function lookOrigin(look: NonNullable<DevelopView['look']>): string {
  switch (look.origin) {
    case 'template_shot': return look.shot_name ? `From the template's ${look.shot_name} shot` : "From the template's shot";
    case 'settings_main': return "Settings' main look";
    case 'settings_condition': return "Settings' condition look";
    default: return 'Chosen for this photo';
  }
}

/** The folded header's summary: the photo's look and, when the photo has its own changes, the dot. */
export function LookSummary({ view }: { view: DevelopView | undefined }) {
  if (!view) return null;
  return <>
    <span className="look-summary-name">{view.look?.name ?? 'No look'}</span>
    {view.by_hand && <span className="look-summary-dot" role="img" aria-label="This photo has its own changes" title="This photo has its own changes" />}
  </>;
}

/** "Adjust this photo…" is closed by default and remembered while the window lives (never stored). */
let adjustOpen = false;

const failed = (what: string) => (error: unknown) => toast.error(`${what}: ${(error as Error).message}`);

/**
 * NE9 (book `10K` §Design 2, §What the photographer gets 2): the Look section's body: the look picker and where the look
 * came from, then the disclosure with the adjustments and the photo's actions. A Capture One photo is worked on through
 * its native shadow recipe only while the editor shows Native (PC-2, 10K §Design 3).
 */
export function LookSection({ view, looks, nativeShown, tag, others, cleanup }: Props) {
  const [open, setOpen] = useState(adjustOpen);
  const toggle = () => { adjustOpen = !open; setOpen(adjustOpen); };
  const workable = nativeShown || view.source === 'native';
  // The registry is read when the sliders are first shown.
  const controls = useDevelopControls(workable && open);
  if (!workable) {
    return (
      <div className="look-section">
        <p className="look-note">Adjustments apply to the native rendering</p>
        <button type="button" className="compose-tool" disabled={!tag?.onSwitch} onClick={() => tag?.onSwitch?.()}>Show Native</button>
        {cleanup}
      </div>
    );
  }
  const photoId = view.photo_id;
  const options = view.look && !looks.some(look => look.id === view.look!.id) ? [{ id: view.look.id, name: view.look.name }, ...looks] : looks;
  return (
    <div className="look-section">
      <div className="compose-field">
        <label htmlFor="look-picker">Look</label>
        <select id="look-picker" className="look-picker" value={view.look?.id ?? ''} onChange={event => {
          const lookId = Number(event.target.value);
          if (Number.isFinite(lookId) && lookId !== view.look?.id) developSetLook([photoId], lookId).catch(failed('Look not changed'));
        }}>
          {!view.look && <option value="">No look</option>}
          {options.map(look => <option key={look.id} value={look.id}>{look.name}</option>)}
        </select>
      </div>
      {view.look && <span className="look-origin">{lookOrigin(view.look)}</span>}
      {cleanup}
      <button type="button" className="compose-tool look-disclosure" aria-expanded={open} onClick={toggle}>Adjust this photo…</button>
      {open && controls && (
        <AdjustPanel
          view={view}
          controls={controls}
          copyCount={others.length}
          onBackToLook={() => { developBackToLook([photoId]).catch(failed('Not back to the look')); }}
          onCopy={() => { developCopyTo(photoId, [...others]).catch(failed('Not copied')); }}
          onSaveAsLook={name => { developSaveAsLook(photoId, name).catch(failed('Look not saved')); }}
          onMore={() => openLookInSettings(view.look?.id ?? null)}
        />
      )}
    </div>
  );
}
