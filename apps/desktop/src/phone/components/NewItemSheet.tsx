import { useEffect, useRef, useState } from 'react';
import { TEXT } from '../state';

/** MGC5 (master_plan_manager.md §13 FT.2, D35): the type is asked once it has not changed for this long. */
export const SKU_FOLLOW_MS = 250;

type Props = {
  /** The SKU the sheet starts with: a Manager hit's own, else the Mac's proposal for no type (`null`: empty). */
  sku: string | null;
  /** FT.2: the box follows the type (false for a Manager hit with its own SKU). */
  follows: boolean;
  /** FT.2: the house SKU for a type (`null`: none); a rejection keeps the box as it is (FT.5). */
  propose: (itemType: string) => Promise<string | null>;
  types: string[];
  /** The shop's types could not be read: the type is typed. */
  typesFailed: boolean;
  /** Start shooting with the chosen type and the SKU the box holds (trimmed). */
  onStart: (item_type: string, sku: string) => void;
  onClose: () => void;
  /** MG8 (09D §5, card 5): from a Manager hit: its article number, shown as the item's barcode. */
  barcode?: string | null;
  /** MG8: the type proposed from Manager's category (chosen already when it is one of the shop's types). */
  proposedType?: string | null;
};

/**
 * CR24 PS9 (book 10J LV-D26 (1), (4)): the New item sheet: the SKU, the shop's types (a text box when they could not be
 * read), Start shooting. MGC5 (05B Where it shows, 09D §5): the SKU is an editable, required box that follows the
 * settled type with the Mac's house SKU until the photographer changes it.
 */
export function NewItemSheet({ sku, follows, propose, types, typesFailed, onStart, onClose, barcode = null, proposedType = null }: Props) {
  const [type, setType] = useState(proposedType ?? '');
  const [value, setValue] = useState(sku ?? '');
  const [typed, setTyped] = useState(false);
  const typedNow = useRef(false);
  const proposeNow = useRef(propose);
  proposeNow.current = propose;
  const following = follows && !typed;
  const settledType = type.trim();

  // FT.2, FT.3: one ask per settled, non-empty type while the box follows; only the latest ask's answer is applied.
  useEffect(() => {
    if (!following || settledType === '') return;
    let alive = true;
    const timer = setTimeout(() => {
      proposeNow.current(settledType)
        .then(answer => {
          if (alive && !typedNow.current) setValue(answer ?? '');
        })
        .catch(() => undefined);
    }, SKU_FOLLOW_MS);
    return () => {
      alive = false;
      clearTimeout(timer);
    };
  }, [following, settledType]);

  const ready = (typesFailed || types.length === 0 || types.includes(type)) && value.trim() !== '';
  return <div className="ph-new-item" role="dialog" aria-label={TEXT.newItem} data-testid="new-item-sheet">
    <div className="ph-step-head">
      <button type="button" className="ph-step-back" aria-label="Close" onClick={onClose}>‹</button>
      <h2 className="ph-new-item-title">{TEXT.newItem}</h2>
    </div>
    <p className="ph-step-label" id="ph-new-item-sku">{TEXT.sku}</p>
    <input className="ph-step-input ph-mono" type="text" aria-labelledby="ph-new-item-sku" autoComplete="off" autoCorrect="off"
      autoCapitalize="characters" spellCheck={false} placeholder={TEXT.skuPlaceholder} value={value}
      onChange={event => {
        typedNow.current = true;
        setTyped(true);
        setValue(event.target.value);
      }} />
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
    <button type="button" className="ph-button ph-button-solid ph-step-start" disabled={!ready} onClick={() => onStart(type.trim(), value.trim())}>{TEXT.startShooting}</button>
  </div>;
}
