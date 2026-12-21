import { useState } from 'react';
import { Dialog, FormGrid, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { Input } from '@/components/ui/input';
import { reads, useWindowQuery } from '@/lib/query';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { rollerKindCalibrate, rollerKindCreate, rollerKindSave, type StudioView } from '@/services/studio';
import { FINDERS, STUDIO_TEXTS, isCalibrated, refusalText, studioAnswered } from './useStudio';

type RollerKind = StudioView['roller_kinds'][number];

/** The photo's small picture for the chooser: its thumbnail, else its previews. */
function thumbnailOf(photo: Photo): string | null {
  return photo.thumbnail_path ?? photo.adjusted_preview_path ?? photo.original_preview_path ?? photo.quick_preview_path ?? null;
}

/**
 * The open session's photos to choose from (SC8 Tasks 3, 4; the chart dialog's chooser, NE19): each a button named
 * "Photo <n>", pressed while `chosen` holds it.
 */
export function SessionPhotos({ chosen, onToggle }: { chosen: readonly number[]; onToggle: (photoId: number) => void }) {
  const active = useWindowQuery(reads.activeSession()).data;
  const sessionId = active?.id ?? null;
  const view = useWindowQuery({ ...reads.sessionView(sessionId ?? 0), enabled: sessionId !== null }).data;
  const photos = view?.photos ?? [];
  if (active === null) return <p className="sk-dialog-note">{STUDIO_TEXTS.noSessionPhotos}</p>;
  if (sessionId !== null && view !== undefined && photos.length === 0) return <p className="sk-dialog-note">{STUDIO_TEXTS.noPhotos}</p>;
  return <div className="sk-shot-grid" role="group" aria-label="Photos of this session">
    {photos.map((photo, index) => {
      const picture = thumbnailOf(photo);
      const name = `Photo ${photo.position ?? index + 1}`;
      return <button key={photo.id} type="button" className="sk-shot" aria-label={name} aria-pressed={chosen.includes(photo.id)} onClick={() => onToggle(photo.id)}>
        <span className="sk-shot-photo" aria-hidden="true">{picture && <img src={previewUrl(picture)} alt="" />}</span>
        <span className="sk-shot-name">{name}</span>
      </button>;
    })}
  </div>;
}

/** The finders in their fixed order (`colour`, `shape`, `location`), whatever order they were toggled in. */
const ordered = (finders: readonly string[]) => FINDERS.map(f => f.id).filter(id => finders.includes(id));

/**
 * SC8 Task 3 (book `10L` §Domain model, SR8, MC-SR5): a roller kind's name, height (mm), "Found by" chips and threshold.
 * Save sends the whole kind (`rollerKindSave`; its calibration is kept); a new kind (`kind` null) is created first
 * (`rollerKindCreate`) and the dialog then asks for its shot. **Calibrate (shoot it alone)…** lists the open session's
 * photos; the chosen one is sent with `rollerKindCalibrate`, and a refusal's sentence is shown here.
 */
export function RollerKindDialog({ open, onOpenChange, kind, kinds }: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The kind edited, or `null` for Add roller kind. */
  kind: RollerKind | null;
  /** The set's kinds now (a created kind is the one not among them). */
  kinds: readonly RollerKind[];
}) {
  const [kindId, setKindId] = useState<number | null>(kind?.id ?? null);
  const [name, setName] = useState(kind?.name ?? '');
  const [height, setHeight] = useState(kind?.height_mm != null ? String(kind.height_mm) : '');
  const [finders, setFinders] = useState<string[]>(kind ? ordered(kind.finders) : FINDERS.map(f => f.id));
  const [threshold, setThreshold] = useState(kind?.threshold != null ? String(kind.threshold) : '0.8');
  const [calibrating, setCalibrating] = useState(false);
  const [photo, setPhoto] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [current, setCurrent] = useState<RollerKind | null>(kind);

  const heightValue = height.trim() === '' ? null : Number(height);
  const thresholdValue = Number(threshold);
  const invalid = name.trim() === '' || (heightValue !== null && !(Number.isFinite(heightValue) && heightValue > 0))
    || !(Number.isFinite(thresholdValue) && thresholdValue > 0 && thresholdValue <= 1);

  const run = (write: () => Promise<StudioView>, then: (view: StudioView) => void) => {
    setBusy(true);
    setError(null);
    write().then(view => { studioAnswered(view); then(view); }, cause => { setError(refusalText(cause)); }).finally(() => setBusy(false));
  };
  const save = () => {
    const input = { name: name.trim(), height_mm: heightValue, finders: ordered(finders), threshold: thresholdValue, ...(current ? { params: current.params } : {}) };
    if (kindId === null) {
      // Add roller kind (shoot it alone)…: created, then the dialog asks for its shot.
      run(() => rollerKindCreate(input), view => {
        const known = new Set(kinds.map(k => k.id));
        const made = view.roller_kinds.find(k => !known.has(k.id)) ?? null;
        setKindId(made?.id ?? null);
        setCurrent(made);
        setCalibrating(made !== null);
      });
    } else {
      run(() => rollerKindSave(kindId, input), () => onOpenChange(false));
    }
  };
  const calibrate = () => {
    if (kindId === null || photo === null) return;
    run(() => rollerKindCalibrate(kindId, photo), view => {
      setCurrent(view.roller_kinds.find(k => k.id === kindId) ?? current);
      onOpenChange(false);
    });
  };
  const toggle = (id: string) => setFinders(list => (list.includes(id) ? list.filter(f => f !== id) : ordered([...list, id])));

  const footer = calibrating
    ? <>
      <QuietButton onClick={() => (kind === null ? onOpenChange(false) : setCalibrating(false))}>{kind === null ? 'Later' : STUDIO_TEXTS.cancel}</QuietButton>
      <PrimaryButton onClick={calibrate} disabled={busy || photo === null}>Calibrate</PrimaryButton>
    </>
    : <>
      <QuietButton onClick={() => onOpenChange(false)}>{STUDIO_TEXTS.cancel}</QuietButton>
      <PrimaryButton onClick={save} disabled={busy || invalid}>{kindId === null ? 'Add' : STUDIO_TEXTS.save}</PrimaryButton>
    </>;

  return <Dialog open={open} onOpenChange={onOpenChange} title={kind ? kind.name : 'Add roller kind'} footer={footer}>
    {calibrating
      ? <>
        <p className="sk-dialog-note">{STUDIO_TEXTS.chooseRollerShot}</p>
        <SessionPhotos chosen={photo === null ? [] : [photo]} onToggle={id => setPhoto(current => (current === id ? null : id))} />
      </>
      : <>
        <FormGrid rows={[
          { label: 'Name', id: 'roller-kind-name', control: <Input id="roller-kind-name" value={name} maxLength={60} onChange={e => setName(e.target.value)} /> },
          { label: 'Height (mm)', id: 'roller-kind-height', control: <Input id="roller-kind-height" type="number" min={0} step="any" value={height} onChange={e => setHeight(e.target.value)} /> },
          { label: 'Threshold', id: 'roller-kind-threshold', control: <Input id="roller-kind-threshold" type="number" min={0} max={1} step={0.05} value={threshold} onChange={e => setThreshold(e.target.value)} /> },
        ]} />
        <span className="sk-item-sub">{STUDIO_TEXTS.foundBy}</span>
        <span role="group" aria-label={STUDIO_TEXTS.foundBy} style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
          {FINDERS.map(f => <QuietButton key={f.id} aria-pressed={finders.includes(f.id)} onClick={() => toggle(f.id)}>{f.label}</QuietButton>)}
        </span>
        {kindId !== null && <span style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
          <span className="sk-item-sub">{current && isCalibrated(current) ? STUDIO_TEXTS.calibrated : STUDIO_TEXTS.notCalibrated}</span>
          <QuietButton onClick={() => { setPhoto(null); setError(null); setCalibrating(true); }}>{STUDIO_TEXTS.calibrateKind}</QuietButton>
        </span>}
      </>}
    {error && <p className="sk-dialog-note" role="alert">{error}</p>}
  </Dialog>;
}
