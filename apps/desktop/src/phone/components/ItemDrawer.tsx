import type { OverlayKind } from '@/features/compose/useComposePrefs';
import { DIMENSIONS_TO_TAKE, stillNeeded } from '@/lib/measuring/words';
import type { PhoneSession } from '../api';
import { GUIDE_KINDS, GUIDE_LABELS, TEXT } from '../state';
import { WidePlateRow } from './WidePlateRow';

type Props = {
  open: boolean;
  itemName: string;
  macName: string;
  rows: { label: string; value: string }[];
  /** LV-D21 (7): the composition guides drawn over the live view. */
  guides: OverlayKind;
  onGuides: (kind: OverlayKind) => void;
  /** LV-D22 (1): the simplified live view (SV1). */
  simpleView: boolean;
  onSimpleView: (on: boolean) => void;
  onClose: () => void;
  onProperties: () => void;
  /** CR23 PS8: with the `sessions` feature, "Arranged — next" (`finish`) and "Sessions" (`leave`) before Guides. */
  sessions?: { onArranged: () => void; onSessions: () => void } | null;
  /**
   * SC10: the set's wide plate (the feed's `wide_plate`) and its two actions, after the session actions and before
   * Guides; `null` when the Mac lacks the `plates` feature or the feed carries no wide plate.
   */
  widePlate?: { plate: NonNullable<PhoneSession['wide_plate']>; onArm: () => void; onCancel: () => void } | null;
  /**
   * DS14 (10I MC-MT20): the required dimensions still missing (the feed's `dimensions_to_take`). While it lists any, the
   * measuring row reads "Dimensions to take" (with the warning dot) and starts the sequence on Dimensions
   * (`onDimensionsToTake`); empty, it is "Fill item properties" as before.
   */
  toTake?: readonly string[];
  onDimensionsToTake?: () => void;
};

/**
 * Design §6 and LV-D17: the item's information and its actions, in a bottom sheet behind the menu
 * button. LV-D21 (7): its Guides row chooses the composition guides shown over the live view.
 */
export function ItemDrawer({ open, itemName, macName, rows, guides, onGuides, simpleView, onSimpleView, onClose, onProperties, sessions = null, widePlate = null, toTake = [], onDimensionsToTake }: Props) {
  const taking = toTake.length > 0 && onDimensionsToTake !== undefined;
  return <>
    <div className="ph-backdrop ph-backdrop-menu" style={{ opacity: open ? 1 : 0, pointerEvents: open ? 'auto' : 'none' }} onClick={onClose} />
    <div className="ph-sheet ph-sheet-menu" role="dialog" aria-label="Item" aria-hidden={!open} data-testid="item-drawer" style={{ transform: `translateY(${open ? 0 : 105}%)` }}>
      <div className="ph-grab" />
      <div className="ph-item-head">
        <div className="ph-item-titles">
          <span className="ph-item-title">{itemName}</span>
          <span className="ph-mono ph-item-connected"><span className="ph-live-dot" />CONNECTED · {macName.toUpperCase()}</span>
        </div>
        <button type="button" className="ph-close" aria-label="Close" onClick={onClose}>×</button>
      </div>
      <dl className="ph-rows">
        {rows.map(row => <div className="ph-row" key={row.label}>
          <dt>{row.label}</dt>
          <dd className="ph-mono">{row.value}</dd>
        </div>)}
      </dl>
      {sessions && <div className="ph-item-actions ph-session-actions">
        <button type="button" className="ph-button ph-button-solid ph-button-wide" onClick={sessions.onArranged}>{TEXT.arrangedNext}</button>
        <button type="button" className="ph-button ph-button-wide" onClick={sessions.onSessions}>{TEXT.sessionsRow}</button>
      </div>}
      {widePlate && <WidePlateRow plate={widePlate.plate} onArm={widePlate.onArm} onCancel={widePlate.onCancel} />}
      <div className="ph-item-actions">
        <span className="ph-mono ph-section ph-section-caps" id="ph-live-guides">Guides</span>
        <div className="ph-guides-row" role="group" aria-labelledby="ph-live-guides" data-testid="guides-row">
          {GUIDE_KINDS.map(kind => <button key={kind} type="button" aria-pressed={guides === kind} onClick={() => onGuides(kind)}>{GUIDE_LABELS[kind]}</button>)}
        </div>
      </div>
      <div className="ph-item-actions">
        <span className="ph-mono ph-section ph-section-caps" id="ph-simple-view">Simplified view</span>
        <div className="ph-guides-row" role="group" aria-labelledby="ph-simple-view" data-testid="simple-view-row">
          <button type="button" aria-pressed={!simpleView} onClick={() => onSimpleView(false)}>Off</button>
          <button type="button" aria-pressed={simpleView} onClick={() => onSimpleView(true)}>On</button>
        </div>
      </div>
      <div className="ph-item-actions">
        <span className="ph-mono ph-section">ACTIONS</span>
        <button type="button" className="ph-button ph-button-solid ph-button-wide" data-to-take={taking ? 'true' : undefined}
          title={taking ? stillNeeded(toTake) : undefined} onClick={taking ? onDimensionsToTake : onProperties}>
          {taking && <span className="ph-to-take-dot" aria-hidden="true" />}
          {taking ? DIMENSIONS_TO_TAKE : 'Fill item properties'}
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#fff" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M9 6l6 6-6 6" /></svg>
        </button>
      </div>
    </div>
  </>;
}
