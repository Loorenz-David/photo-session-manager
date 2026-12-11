import { useRef } from 'react';
import { QuietSelect } from './QuietSelect';

export type NavItem = { id: string; label: string };

export type Level2Item =
  | { kind: 'link'; id: string; label: string; count?: number; active?: boolean; onSelect: () => void }
  | { kind: 'group'; label: string }
  | { kind: 'rich'; id: string; name: string; sub: string; active?: boolean; onSelect: () => void }
  | { kind: 'add'; label: string; onSelect: () => void };

/** A category's second level (SH.6): a small config, so every category's sub-pages look the same. */
export type Level2 = {
  title: string;
  onBack: () => void;
  scope?: { label: string; value: string; options: { value: string; label: string }[]; onChange: (value: string) => void };
  items: Level2Item[];
};

function Level2Row({ item }: { item: Level2Item }) {
  if (item.kind === 'group') return <p className="sk-nav-group">{item.label}</p>;
  if (item.kind === 'add') return <button type="button" className="sk-nav-add" onClick={item.onSelect}>{item.label}</button>;
  if (item.kind === 'rich') return <button type="button" className="sk-nav-rich" aria-current={item.active ? 'page' : undefined} onClick={item.onSelect}>
    <span className="sk-nav-rich-name">{item.name}</span>
    <span className="sk-nav-rich-sub">{item.sub}</span>
  </button>;
  return <button type="button" className="sk-nav-link" aria-current={item.active ? 'page' : undefined} onClick={item.onSelect}>
    <span>{item.label}</span>
    {item.count !== undefined && <span className="sk-nav-count">{item.count}</span>}
  </button>;
}

/** The Settings drawer (SH.2, SH.3, SH.6): Level 1 lists the categories; a category with a `detail` slides to Level 2
 *  (back row, title, optional scope picker, its rows). The row's `›` is drawn by CSS, so a row's name is its label
 *  (KT.3). The level out of view is inert. */
export function SettingsNav({ items, active, onSelect, detail }: {
  items: NavItem[];
  active: string;
  onSelect: (id: string) => void;
  detail: Level2 | null;
}) {
  // The last Level 2 stays drawn while the drawer slides back to Level 1.
  const last = useRef<Level2 | null>(null);
  if (detail) last.current = detail;
  const level2 = detail ?? last.current;
  const level = detail ? 2 : 1;
  return <nav aria-label="Settings sections" className="sk-nav" data-level={level}>
    <div className="sk-nav-track">
      <div className="sk-nav-level" aria-hidden={level === 2 ? true : undefined} inert={level === 2}>
        {items.map(item => <button key={item.id} type="button" className="sk-nav-row" aria-current={item.id === active ? 'page' : undefined} onClick={() => onSelect(item.id)}>{item.label}</button>)}
      </div>
      <div className="sk-nav-level" aria-hidden={level === 1 ? true : undefined} inert={level === 1}>
        {level2 && <>
          <button type="button" className="sk-nav-back" onClick={level2.onBack}><span aria-hidden="true">‹ </span>Settings</button>
          <h2 className="sk-nav-title">{level2.title}</h2>
          {level2.scope && <QuietSelect className="sk-nav-scope" aria-label={level2.scope.label} value={level2.scope.value} options={level2.scope.options} onChange={level2.scope.onChange} />}
          {level2.items.map((item, index) => <Level2Row key={item.kind === 'group' || item.kind === 'add' ? `${item.kind}-${index}` : `${item.kind}-${item.id}`} item={item} />)}
        </>}
      </div>
    </div>
  </nav>;
}
