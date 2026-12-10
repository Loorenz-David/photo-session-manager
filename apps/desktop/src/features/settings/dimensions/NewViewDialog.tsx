import { useEffect, useId, useState } from 'react';
import { Input } from '@/components/ui/input';
import { Dialog, FieldSelect, FormGrid, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import type { GuideShot } from '@/services/dimensionGuide';
import { previewUrl } from '@/services/sessions';
import type { ExampleSource } from '@/services/viewSetup';
import { shotLabel, sourceWords, type GuideView } from './words';

/** What the dialog asks the page to create. `source`: a free drawing to use as the example (`null`: make a new one). */
export type NewView = { name: string; containerId: number; detailOf: number | null; source: ExampleSource | null };

/** The radio value of "Make a new one". */
const MAKE = 'make';

/**
 * "New view" (book 08E VA-D8 (a), VA-D9; master_plan_settings.md §4.9, EX.2–EX.4): a name, the shot chosen by its
 * photo, optionally the view it is a detail of, and how its example drawing comes: made new (about 3¢, the default) or,
 * when a recent piece has a drawing from that shot, that drawing for free. One primary button, enabled once a name and
 * a shot are chosen. The dialog only asks; the page creates.
 */
export function NewViewDialog({ open, onClose, itemType, shots, views, onCreate }: {
  open: boolean;
  onClose: () => void;
  itemType: string;
  /** The shots a view of the guide being edited can use. */
  shots: readonly GuideShot[];
  /** The guide's views: "Detail of" offers the ones that are not details, and a shot one of them uses says so. */
  views: readonly GuideView[];
  onCreate: (view: NewView) => void;
}) {
  const base = useId();
  const [name, setName] = useState('');
  const [containerId, setContainerId] = useState<number | null>(null);
  const [detailOf, setDetailOf] = useState<number | null>(null);
  const [choice, setChoice] = useState(MAKE);
  useEffect(() => {
    if (!open) return;
    setName('');
    setContainerId(null);
    setDetailOf(null);
    setChoice(MAKE);
  }, [open]);
  // EX.2: the free drawings of this shot (no view yet: recent pieces only). Asked when a shot is chosen.
  const sources = useWindowQuery({ ...reads.viewExampleSources(itemType, null, containerId ?? 0), enabled: open && containerId !== null, staleTime: 0 }).data ?? [];
  const source = choice === MAKE ? null : sources[Number(choice)] ?? null;
  const ready = name.trim() !== '' && containerId !== null;
  const roots = views.filter(view => view.detail_of === null);
  const create = () => {
    if (containerId === null || name.trim() === '') return;
    onCreate({ name: name.trim(), containerId, detailOf, source });
  };

  return <Dialog open={open} onOpenChange={next => { if (!next) onClose(); }} title="New view"
    footer={<>
      <QuietButton onClick={onClose}>Cancel</QuietButton>
      <PrimaryButton disabled={!ready} onClick={create}>Create view</PrimaryButton>
    </>}>
    <FormGrid rows={[
      { label: 'Name', id: `${base}-name`, control: <Input id={`${base}-name`} value={name} maxLength={60} placeholder="Front, Side, Back…" autoFocus
        onChange={event => setName(event.target.value)} onKeyDown={event => { if (event.key === 'Enter' && ready) create(); }} /> },
      { label: 'Detail of', id: `${base}-detail`, control: <FieldSelect id={`${base}-detail`} value={detailOf === null ? '' : String(detailOf)}
        options={[{ value: '', label: 'None' }, ...roots.map(view => ({ value: String(view.id), label: view.name }))]}
        onChange={value => {
          const root = value === '' ? null : roots.find(view => view.id === Number(value)) ?? null;
          setDetailOf(root?.id ?? null);
          // A detail starts on its view's shot.
          if (root && root.container_id !== null && containerId === null) { setContainerId(root.container_id); setChoice(MAKE); }
        }} /> },
    ]} />
    <div className="sk-shot-grid" role="group" aria-label="Shot">
      {shots.map(shot => <button key={shot.container_id} type="button" className="sk-shot" aria-label={shotLabel(shot)} aria-pressed={shot.container_id === containerId}
        onClick={() => { setContainerId(shot.container_id); setChoice(MAKE); }}>
        <span className="sk-shot-photo">{shot.example_path ? <img src={previewUrl(shot.example_path)} alt={shotLabel(shot)} draggable={false} /> : <span aria-hidden="true">{shot.shoot_no}</span>}</span>
        <span className="sk-shot-name" aria-hidden="true">{shotLabel(shot)}</span>
      </button>)}
      {shots.length === 0 && <p className="sk-dialog-note">The shooting template has no shot yet.</p>}
    </div>
    {containerId !== null && views.some(view => view.container_id === containerId) && <p className="sk-dialog-note">A shot can feed several views.</p>}
    {sources.length > 0 && <fieldset className="sk-dialog-choices">
      <legend>Example drawing</legend>
      <label><input type="radio" name={`${base}-example`} checked={choice === MAKE} onChange={() => setChoice(MAKE)} /> Make a new one (about 3¢)</label>
      {sources.map((offer, index) => <label key={`${offer.kind}-${offer.illustration_id ?? index}`}>
        <input type="radio" name={`${base}-example`} checked={choice === String(index)} onChange={() => setChoice(String(index))} /> {sourceWords(offer)}
      </label>)}
    </fieldset>}
    <p className="sk-dialog-note">Creating makes an example drawing in the house style: a few seconds, about 3¢.</p>
  </Dialog>;
}
