/** The first character of a name as a person would read it (a whole code point, never half of one), upper-cased by
 *  the user's locale; `null` when there is no name. */
function initial(name: string | null): string | null {
  const first = [...(name ?? '').trim()][0];
  return first === undefined ? null : first.toLocaleUpperCase();
}

/**
 * The kit's avatar (KT-A): a round mark with a person's initial, or a person mark while nobody is named. `dot` adds a
 * small dot at its corner: something about this person needs attention. It is decoration (`aria-hidden`): whatever
 * holds it (a menu's trigger, a row) carries the name.
 */
export function Avatar({ name, dot }: { name: string | null; dot?: boolean }) {
  const letter = initial(name);
  return <span className="sk-avatar" aria-hidden="true">
    {letter ?? <svg className="sk-avatar-mark" viewBox="0 0 16 16" focusable="false">
      <circle cx="8" cy="5.6" r="2.6" />
      <path d="M2.9 13.6c.5-2.6 2.5-4.1 5.1-4.1s4.6 1.5 5.1 4.1" />
    </svg>}
    {dot && <span className="sk-avatar-dot" />}
  </span>;
}
