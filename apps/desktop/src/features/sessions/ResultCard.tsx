import type { ReactNode } from 'react';
import { CommandItem } from '@/components/ui/command';
import { SEARCH } from '@/features/manager/texts';

/**
 * The one line under a result's title (09D §5, E36; CR17 SH5): its SKU, its type, where it was found, and
 * `barcode <b>` when the typed text (trimmed) is its barcode; the parts it has, joined by ` · `. A row Manager's hit
 * folded into ends with ` · in Manager`.
 */
export function resultLine({ sku, type, where, barcode, typed, folded }: {
  sku: string | null;
  type: string | null;
  where: string;
  barcode: string | null;
  /** The text in the search box. */
  typed: string;
  folded?: boolean;
}): string {
  const text = typed.trim();
  const parts = [sku, type, where, barcode && text !== '' && barcode === text ? `barcode ${barcode}` : null].filter(Boolean);
  return `${parts.join(' · ')}${folded ? ` ${SEARCH.folded}` : ''}`;
}

/**
 * A result of the New session search (09D §5, E36): the one card every found item is shown on, wherever it was found
 * (this Mac, the shop, Manager): its picture, its title, its line.
 */
export function ResultCard({ value, onSelect, disabled, busy, thumb, title, line }: {
  /** The row's value in the list (unique among the results). */
  value: string;
  onSelect: () => void;
  disabled?: boolean;
  busy?: boolean;
  /** The picture tile (`ResultThumb` or `Thumb`). */
  thumb: ReactNode;
  title: string;
  line: string;
}) {
  return (
    <CommandItem value={value} onSelect={onSelect} disabled={disabled} aria-busy={busy ? 'true' : undefined} className="result-row">
      {thumb}
      <span className="result-text">
        <strong>{title}</strong>
        <small>{line}</small>
      </span>
    </CommandItem>
  );
}
