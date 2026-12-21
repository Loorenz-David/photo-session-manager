import type { PhoneSession } from '../api';
import { TEXT, widePlateLine } from '../state';

type Props = {
  /** The feed's `wide_plate` (SC1): what the row shows is the Mac's, never guessed on the phone. */
  plate: NonNullable<PhoneSession['wide_plate']>;
  /** Take / Retake wide plate: the next exposure becomes the active set's wide plate (`plateArm`). */
  onArm: () => void;
  /** Cancel while armed (`plateCancel`). */
  onCancel: () => void;
};

/**
 * SC10 (book `10L` SR17, N14; `10M` MC-SR7 §1, §5, MC-SR8 §4): the set's wide plate in the item drawer (the session's
 * menu on the phone), with the Mac's words: "Wide plate · 09:12" with **Retake wide plate**, "No wide plate yet" with
 * **Take wide plate**, and while armed "Next shot is the wide plate…" with **Cancel**. No row per template shot.
 */
export function WidePlateRow({ plate, onArm, onCancel }: Props) {
  const label = plate.armed ? TEXT.cancel : plate.state === 'present' ? TEXT.retakeWidePlate : TEXT.takeWidePlate;
  return <div className="ph-item-actions ph-wide-plate" data-testid="wide-plate-row">
    <span className="ph-mono ph-section ph-section-caps">{TEXT.widePlate}</span>
    <span className={plate.armed ? 'ph-wide-plate-line ph-wide-plate-armed' : 'ph-wide-plate-line'} role="status">{widePlateLine(plate)}</span>
    <button type="button" className={plate.armed ? 'ph-button ph-button-wide' : 'ph-button ph-button-solid ph-button-wide'} onClick={plate.armed ? onCancel : onArm}>{label}</button>
  </div>;
}
