import { useState } from 'react';
import { toast } from 'sonner';
import { QuietButton } from '@/components/settings-kit';
import { plateArm, plateArmCancel, type StudioView } from '@/services/studio';
import { OutlineDialog } from './OutlineDialog';
import { STUDIO_TEXTS, plateTime, refusalText, studioAnswered } from './useStudio';

/**
 * SC8 Task 2 (book `10L` SR17, §Design; `10M` MC-SR7 §1, §5, N14): the set's one wide plate — "Wide plate · 09:12" with
 * **Retake wide plate**, or "No wide plate yet" with **Take wide plate**. The button arms the next exposure of the open
 * session (`plateArm`); while armed it reads "Next shot is the wide plate…" and a second click cancels
 * (`plateArmCancel`); with no session open it is disabled, "Open a session to take it". **Edit outline…** opens the
 * outline editor (only once the set has a wide plate). No row per template shot (N14).
 */
export function WidePlateCard({ studio, sessionId }: { studio: StudioView; sessionId: number | null }) {
  const [editing, setEditing] = useState(false);
  const present = studio.wide_plate.state === 'present';
  const takenAt = studio.wide_plate.taken_at;
  const arm = () => {
    const write = studio.armed ? plateArmCancel() : sessionId !== null ? plateArm(sessionId) : null;
    write?.then(studioAnswered, error => { toast.error(refusalText(error)); });
  };
  const label = studio.armed ? STUDIO_TEXTS.armed : present ? STUDIO_TEXTS.retake : STUDIO_TEXTS.take;
  const disabled = !studio.armed && sessionId === null;
  return <section className="sk-card" aria-label={STUDIO_TEXTS.widePlate}>
    <span className="sk-item-list-title">{STUDIO_TEXTS.widePlate}</span>
    <span className="sk-item-title">{present && takenAt !== null ? `${STUDIO_TEXTS.widePlate} · ${plateTime(takenAt)}` : present ? STUDIO_TEXTS.widePlate : STUDIO_TEXTS.noWidePlate}</span>
    <span style={{ display: 'flex', gap: 8, flexWrap: 'wrap', alignItems: 'center' }}>
      <QuietButton onClick={arm} disabled={disabled} aria-pressed={studio.armed} title={disabled ? STUDIO_TEXTS.noSession : undefined}>{label}</QuietButton>
      <QuietButton onClick={() => setEditing(true)} disabled={!present}>{STUDIO_TEXTS.editOutline}</QuietButton>
    </span>
    {disabled && <span className="sk-dialog-note">{STUDIO_TEXTS.noSession}</span>}
    <span className="sk-dialog-note">{STUDIO_TEXTS.plateNote}</span>
    {editing && <OutlineDialog open={editing} onOpenChange={setEditing} region={studio.set.set_region} previewPath={studio.wide_plate.preview_path} />}
  </section>;
}
