import { useEffect, useRef, useState, type ReactNode } from 'react';

/** UD.6: a text field saves this long after the last keystroke. */
const RENAME_PAUSE_MS = 600;

/** The inline-editable title (UD.6): a button showing the name; a click turns it into a field. Enter, leaving the
 *  field, or a pause in typing saves a changed, non-empty name; Esc or an empty name puts the saved one back. */
function Title({ title, onRename }: { title: string; onRename: (title: string) => void }) {
  // The name last saved from here (shown at once; the page's own value follows through `title`).
  const [saved, setSaved] = useState(title);
  const savedRef = useRef(title);
  const [draft, setDraft] = useState<string | null>(null);
  const editing = useRef(false);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => { savedRef.current = title; setSaved(title); }, [title]);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const save = (text: string) => {
    const trimmed = text.trim();
    if (trimmed === '' || trimmed === savedRef.current) return;
    savedRef.current = trimmed;
    setSaved(trimmed);
    onRename(trimmed);
  };
  const close = (text: string | null) => {
    if (!editing.current) return;
    editing.current = false;
    window.clearTimeout(timer.current);
    if (text !== null) save(text);
    setDraft(null);
  };

  if (draft === null) return <button type="button" className="sk-page-title" title="Rename" onClick={() => { editing.current = true; setDraft(saved); }}>{saved}</button>;
  return <input className="sk-page-title-input" aria-label="Name" autoFocus value={draft} size={Math.max(4, draft.length)}
    onChange={event => {
      const text = event.target.value;
      setDraft(text);
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => save(text), RENAME_PAUSE_MS);
    }}
    onKeyDown={event => {
      if (event.key === 'Enter') { event.preventDefault(); close(draft); }
      if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(null); }
    }}
    onBlur={() => close(draft)} />;
}

function Divider() {
  return <span className="sk-page-header-divider" aria-hidden="true" />;
}

/** The 52 px header of a redesigned Settings page: the title (editable with `onRename`), the page's main source in
 *  `source` (a `QuietSelect`), then on the right the `children`: text actions, scope selects, `UndoButton`,
 *  `SaveStatus`, separated by `PageHeader.Divider`. It wraps when the window is narrow (LY). Not the app's header
 *  (`features/shell/PageHeader`). */
export function PageHeader({ title, onRename, source, children }: {
  title: string;
  onRename?: (title: string) => void;
  source?: ReactNode;
  children?: ReactNode;
}) {
  return <div className="sk-page-header">
    <div className="sk-page-header-main">
      {onRename ? <Title title={title} onRename={onRename} /> : <h2 className="sk-page-title">{title}</h2>}
      {source}
    </div>
    {children !== undefined && <div className="sk-page-header-actions">{children}</div>}
  </div>;
}
PageHeader.Divider = Divider;
