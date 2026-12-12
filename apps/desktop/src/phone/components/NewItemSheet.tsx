import { useState } from 'react';
import { TEXT } from '../state';

type Props = {
  sku: string;
  types: string[];
  /** The shop's types could not be read: the type is typed. */
  typesFailed: boolean;
  /** Start shooting with the chosen type. */
  onStart: (item_type: string) => void;
  onClose: () => void;
  /** MG8 (09D §5, card 5): from a Manager hit: its article number, shown as the item's barcode. */
  barcode?: string | null;
  /** MG8: the type proposed from Manager's category (chosen already when it is one of the shop's types). */
  proposedType?: string | null;
};

/**
 * CR24 PS9 (book 10J LV-D26 (1), (4)): the New item sheet, from "New item · <SKU>": the SKU the Mac proposes, the
 * shop's types (a text box when they could not be read), Start shooting.
 */
export function NewItemSheet({ sku, types, typesFailed, onStart, onClose, barcode = null, proposedType = null }: Props) {
  const [type, setType] = useState(proposedType ?? '');
  const ready = typesFailed || types.length === 0 || types.includes(type);
  return <div className="ph-new-item" role="dialog" aria-label={TEXT.newItem} data-testid="new-item-sheet">
    <div className="ph-step-head">
      <button type="button" className="ph-step-back" aria-label="Close" onClick={onClose}>‹</button>
      <h2 className="ph-new-item-title">{TEXT.newItem}</h2>
    </div>
    <p className="ph-step-label">{TEXT.sku}</p>
    <p className="ph-mono ph-new-item-sku">{sku}</p>
    {barcode !== null && <>
      <p className="ph-step-label">{TEXT.barcode}</p>
      <p className="ph-mono ph-new-item-sku" data-testid="new-item-barcode">{barcode}</p>
    </>}
    <p className="ph-step-label" id="ph-new-item-type">{TEXT.type}</p>
    {typesFailed || types.length === 0
      ? <input className="ph-step-input" type="text" aria-labelledby="ph-new-item-type" autoComplete="off" value={type}
        onChange={event => setType(event.target.value)} />
      : <div className="ph-step-toggles" role="radiogroup" aria-labelledby="ph-new-item-type">
        {types.map(option => <button key={option} type="button" role="radio" className="ph-step-toggle" aria-checked={type === option}
          onClick={() => setType(option)}>{option}</button>)}
      </div>}
    <button type="button" className="ph-button ph-button-solid ph-step-start" disabled={!ready} onClick={() => onStart(type.trim())}>{TEXT.startShooting}</button>
  </div>;
}
