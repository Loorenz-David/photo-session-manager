import { useState } from 'react';
import { QuietButton } from '@/components/settings-kit';
import type { StudioView } from '@/services/studio';
import { RollerKindDialog } from './RollerKindDialog';
import { STUDIO_TEXTS, finderLabel, heightLine, isCalibrated } from './useStudio';

type RollerKind = StudioView['roller_kinds'][number];

/**
 * SC8 Task 3 (book `10L` §Design, SR8): the set's roller kinds — each with its height, its "Found by" chips (Colour,
 * Shape, Location under the feet) and "Calibrated" / "Not calibrated"; a click on a kind opens its dialog.
 * **Add roller kind (shoot it alone)…** makes a new one and then asks for its shot.
 */
export function RollerKindsCard({ kinds }: { kinds: readonly RollerKind[] }) {
  // `undefined`: no dialog; `null`: Add roller kind; else the kind edited.
  const [editing, setEditing] = useState<RollerKind | null | undefined>(undefined);
  return <section className="sk-card" aria-label={STUDIO_TEXTS.rollers}>
    <span className="sk-item-list-title">{STUDIO_TEXTS.rollers}</span>
    {kinds.length > 0 && <ul className="sk-item-rows" aria-label="Roller kinds">
      {kinds.map(kind => <li key={kind.id} className="sk-item" aria-label={kind.name}>
        <button type="button" className="sk-item-row" aria-label={`Edit ${kind.name}`} onClick={() => setEditing(kind)}
          style={{ all: 'unset', cursor: 'pointer', display: 'flex', flexDirection: 'column', gap: 4, flex: 1 }}>
          <span className="sk-item-text">
            <span className="sk-item-title">{kind.name}</span>
            <span className="sk-item-sub">{heightLine(kind.height_mm)}</span>
          </span>
          <span className="sk-item-sub" style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center' }}>
            {STUDIO_TEXTS.foundBy}
            {kind.finders.map(finder => <span key={finder} className="sk-status-pill" data-tone="neutral">{finderLabel(kind, finder)}</span>)}
          </span>
          <span className="sk-item-sub">{isCalibrated(kind) ? STUDIO_TEXTS.calibrated : STUDIO_TEXTS.notCalibrated}</span>
        </button>
      </li>)}
    </ul>}
    <QuietButton style={{ alignSelf: 'flex-start' }} onClick={() => setEditing(null)}>{STUDIO_TEXTS.addKind}</QuietButton>
    <span className="sk-dialog-note">{STUDIO_TEXTS.rollersNote}</span>
    {editing !== undefined && <RollerKindDialog key={editing?.id ?? 'new'} open onOpenChange={open => { if (!open) setEditing(undefined); }}
      kind={editing} kinds={kinds} />}
  </section>;
}
