import { isValidElement, type ReactNode } from 'react';
import { QuietButton } from './buttons';

export type ItemDot = 'confirmed' | 'proposed' | 'question' | 'unplaced' | 'thinking';

export type ItemRow = {
  id: string;
  title: string;
  sub?: string;
  /** The row's state dot (the design's line state colours). */
  dot?: ItemDot;
  /** A short note after the sub line ("Changed in this set"). */
  mark?: string;
  /** Drawn faded: something left out that can come back. */
  ghost?: boolean;
  /** A quiet action at the row's end ("Restore"); it never selects the row. `name`: its accessible name when the label
   *  is a glyph ("↺" → "Bring back Height"). */
  action?: { label: string; name?: string; onClick: () => void };
  /** ↑/↓ at the row's end (the design's optional reorder); a direction that is `null` is disabled (the first row's ↑). */
  order?: { up: (() => void) | null; down: (() => void) | null };
};

type Add = { label: string; onAdd: () => void };

function isAdd(add: Add | ReactNode): add is Add {
  return typeof add === 'object' && add !== null && !isValidElement(add) && 'onAdd' in add;
}

/** The side panel's list: a header with the count and the "+ Add" control, then one row per thing that exists (what
 *  could be added stays behind the add control). Rows are buttons; the selected one has `aria-current="true"`. The
 *  list is named by its title. */
export function ItemList({ title, count, rows, selected, onSelect, add }: {
  title: string;
  count?: number;
  rows: ItemRow[];
  selected: string | null;
  onSelect: (id: string) => void;
  add?: Add | ReactNode;
}) {
  return <div className="sk-item-list">
    <div className="sk-item-list-header">
      <span className="sk-item-list-title">{count === undefined ? title : `${title} · ${count}`}</span>
      {isAdd(add) ? <QuietButton onClick={add.onAdd}>{add.label}</QuietButton> : add}
    </div>
    <ul className="sk-item-rows" aria-label={title}>
      {rows.map(row => <li key={row.id} className="sk-item">
        <button type="button" className="sk-item-row" aria-current={row.id === selected ? 'true' : undefined} data-ghost={row.ghost ? 'true' : undefined} onClick={() => onSelect(row.id)}>
          {row.dot && <span className="sk-item-dot" data-dot={row.dot} aria-hidden="true" />}
          <span className="sk-item-text">
            <span className="sk-item-title">{row.title}</span>
            {(row.sub || row.mark) && <span className="sk-item-sub">{row.sub}{row.sub && row.mark ? ' · ' : ''}{row.mark}</span>}
          </span>
        </button>
        {row.order && <span className="sk-item-order">
          <button type="button" className="sk-item-move" aria-label={`Move ${row.title} up`} disabled={!row.order.up} onClick={row.order.up ?? undefined}><span aria-hidden="true">↑</span></button>
          <button type="button" className="sk-item-move" aria-label={`Move ${row.title} down`} disabled={!row.order.down} onClick={row.order.down ?? undefined}><span aria-hidden="true">↓</span></button>
        </span>}
        {row.action && <QuietButton className="sk-item-action" aria-label={row.action.name} onClick={row.action.onClick}>{row.action.label}</QuietButton>}
      </li>)}
    </ul>
  </div>;
}
