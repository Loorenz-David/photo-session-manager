import { useState } from 'react';
import { toast } from 'sonner';
import { Dialog, QuietButton, Segmented } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { lookSetReference, type LookView } from '@/services/looks';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { LOOKS_TEXTS, lookAnswered } from './useLooks';

type Side = 'before' | 'after';

/** A photo's small picture for the picker: its thumbnail, else its previews. */
function thumbnailOf(photo: Photo): string | null {
  return photo.thumbnail_path ?? photo.adjusted_preview_path ?? photo.original_preview_path ?? photo.quick_preview_path ?? null;
}

/**
 * The reference photo picker (NE11 delegated choice: the photos of the session open in the workspace, the active
 * session). Choosing one calls `lookSetReference`.
 */
function ReferencePicker({ lookId, open, onOpenChange }: { lookId: number; open: boolean; onOpenChange: (open: boolean) => void }) {
  const active = useWindowQuery({ ...reads.activeSession(), enabled: open }).data;
  const sessionId = active?.id ?? null;
  const view = useWindowQuery({ ...reads.sessionView(sessionId ?? 0), enabled: open && sessionId !== null }).data;
  const photos = view?.photos ?? [];
  const choose = (photoId: number) => {
    onOpenChange(false);
    lookSetReference(lookId, photoId).then(lookAnswered, error => { toast.error(`Reference photo not changed: ${(error as Error).message}`); });
  };
  return <Dialog open={open} onOpenChange={onOpenChange} title="Change reference photo"
    footer={<QuietButton onClick={() => onOpenChange(false)}>Cancel</QuietButton>}>
    {active === null && <p className="sk-dialog-note">No session is open. Open a session to choose one of its photos.</p>}
    {sessionId !== null && view !== undefined && photos.length === 0 && <p className="sk-dialog-note">This session has no photos yet.</p>}
    {photos.length > 0 && <div className="sk-shot-grid" role="list" aria-label="Photos of this session">
      {photos.map((photo, index) => {
        const picture = thumbnailOf(photo);
        const name = `Photo ${photo.position ?? index + 1}`;
        return <button key={photo.id} type="button" role="listitem" className="sk-shot" aria-label={name} onClick={() => choose(photo.id)}>
          <span className="sk-shot-photo" aria-hidden="true">{picture && <img src={previewUrl(picture)} alt="" />}</span>
          <span className="sk-shot-name">{name}</span>
        </button>;
      })}
    </div>}
  </Dialog>;
}

/**
 * NE11 Task 3 (10K §Design 4 "a reference photo with Before / After"): the look's reference photo, Before (no look) or
 * After (the look and its match) as `lookGet` addresses them (the lane renders them; `develop_rendered` follows), and
 * **Change reference photo…**.
 */
export function LookPreview({ look }: { look: LookView }) {
  const [side, setSide] = useState<Side>('after');
  const [picking, setPicking] = useState(false);
  const detail = useWindowQuery({ ...reads.look(look.id), enabled: look.reference_photo_id !== null }).data;
  const reference = look.reference_photo_id !== null && detail?.look.id === look.id ? detail.reference : null;
  const src = reference ? (side === 'before' ? reference.before.url : reference.after.url) : null;
  return <section className="sk-card" aria-label="Reference photo">
    <div className="sk-card-subject">
      <span className="sk-card-subject-name">{look.name}</span>
      <span className="sk-card-subject-state">· reference photo</span>
      <Segmented<Side> aria-label="Before or after" value={side} onChange={setSide}
        options={[{ value: 'before', label: 'Before' }, { value: 'after', label: 'After' }]} />
    </div>
    <div className="sk-views-box">
      {src
        ? <img className="sk-views-drawing" src={src} alt={side === 'before' ? 'Reference photo, before the look' : 'Reference photo, with the look'} />
        : <p className="sk-views-none sk-dialog-note">{look.reference_photo_id === null ? LOOKS_TEXTS.noReference : 'Developing the reference photo…'}</p>}
    </div>
    <QuietButton onClick={() => setPicking(true)}>{LOOKS_TEXTS.changeReference}</QuietButton>
    <ReferencePicker lookId={look.id} open={picking} onOpenChange={setPicking} />
  </section>;
}
