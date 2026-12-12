import type { ReactNode } from 'react';
import { TEXT } from '../state';

/**
 * A found item in the phone's start list (CR24 PS9; 09D §5, E36): the one row every found item is shown on, wherever
 * it was found (the Mac, the shop, Manager): its SKU, its title, where it was found. `picture` is the cover before
 * the text (Manager's preview); `inManager` marks a row Manager's hit folded into.
 */
export function ItemRow({ sku, title, meta, inManager, picture, disabled, testId = 'item-row', onTap }: {
  sku: string;
  title: string;
  /** Where it was found ("in the shop"); `null`: no line. */
  meta: string | null;
  inManager: boolean;
  picture?: ReactNode;
  disabled?: boolean;
  testId?: string;
  onTap: () => void;
}) {
  return <li>
    <button type="button" className="ph-session-row" data-testid={testId} disabled={disabled} onClick={onTap}>
      {picture}
      <span className="ph-session-text">
        <span className="ph-mono ph-session-sku">{sku}</span>
        <span className="ph-session-title">{title}{inManager && <span className="ph-manager-mark"> {TEXT.managerFolded}</span>}</span>
        {meta !== null && <span className="ph-session-meta">{meta}</span>}
      </span>
    </button>
  </li>;
}
