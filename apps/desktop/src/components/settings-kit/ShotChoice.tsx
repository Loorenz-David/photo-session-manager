/** The kit's photo choice (VA-D8 (a)): one shot offered by its example photo, with its name under it; the chosen one is
 *  `aria-pressed`. A shot without a photo shows `fallback` (its number) instead. Used in a `.sk-shot-grid`. */
export function ShotChoice({ label, photo, fallback, pressed, onPress }: {
  /** The shot's name ("Shot 1 · Front"): the button's name and the caption. */
  label: string;
  /** The photo's URL, or `null` when the shot has none. */
  photo: string | null;
  fallback: string;
  pressed: boolean;
  onPress: () => void;
}) {
  return <button type="button" className="sk-shot" aria-label={label} aria-pressed={pressed} onClick={onPress}>
    <span className="sk-shot-photo">{photo ? <img src={photo} alt={label} draggable={false} /> : <span aria-hidden="true">{fallback}</span>}</span>
    <span className="sk-shot-name" aria-hidden="true">{label}</span>
  </button>;
}
