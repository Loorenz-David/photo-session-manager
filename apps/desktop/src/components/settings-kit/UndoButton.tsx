import type { UndoStack } from './useUndoStack';

/** ↶ in the page header: undoes the page's last change; disabled when there is none (§4.9 title). */
export function UndoButton({ stack }: { stack: Pick<UndoStack, 'undo' | 'canUndo'> }) {
  return <button type="button" className="sk-undo-button" aria-label="Undo" title="Undo the last change (⌘Z)" disabled={!stack.canUndo} onClick={stack.undo}>
    <span aria-hidden="true">↶</span>
  </button>;
}
