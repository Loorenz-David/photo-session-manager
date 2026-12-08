import { CloudUpload, MoreHorizontal, X } from 'lucide-react';
import { DropdownMenu } from 'radix-ui';

/** Batch selection bar. Selection works now; "Review & publish" is wired with publishing (P15). */
export function BatchBar({
  count,
  publishable,
  selectableCount,
  onSelectAll,
  onClear,
  onReview,
  onResearchAgain,
  onWriteAgain,
}: {
  count: number;
  publishable: number;
  selectableCount: number;
  onSelectAll: () => void;
  onClear: () => void;
  onReview?: () => void;
  onResearchAgain: () => void;
  onWriteAgain: () => void;
}) {
  if (count === 0) return null;
  return (
    <div className="batch-bar" role="toolbar" aria-label="Selected sessions">
      <strong>{count} selected</strong>
      {count < selectableCount && (
        <button type="button" className="batch-link" onClick={onSelectAll}>
          Select all {selectableCount}
        </button>
      )}
      <button type="button" className="batch-primary" disabled={publishable === 0} onClick={onReview}>
        <CloudUpload aria-hidden /> Review &amp; publish {publishable}
      </button>
      <DropdownMenu.Root modal={false}>
        <DropdownMenu.Trigger className="batch-more" aria-label="More actions for the selected sessions">
          <MoreHorizontal aria-hidden />
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content className="photo-menu" align="end" sideOffset={6}>
            <DropdownMenu.Item className="photo-menu-item" onSelect={onResearchAgain}>Research again ({count})</DropdownMenu.Item>
            <DropdownMenu.Item className="photo-menu-item" onSelect={onWriteAgain}>Write texts again ({count})</DropdownMenu.Item>
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
      <button type="button" className="batch-close" aria-label="Clear selection" onClick={onClear}>
        <X aria-hidden />
      </button>
    </div>
  );
}
