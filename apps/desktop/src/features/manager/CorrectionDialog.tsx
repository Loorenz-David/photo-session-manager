import { useEffect, useRef, useState } from 'react';
import { Dialog, PrimaryButton, QuietButton, StatusPill } from '@/components/settings-kit';
import { onWorkChanged } from '@/services/events';
import { sessionDeletePreview } from '@/services/sessions';
import { workCorrect, workCorrectionGet, workCorrectionStop, type Correction } from '@/services/work';
import { CORRECTION, correctionBody, correctionPill } from './texts';
import './manager.css';

const FAILED: Correction = { state: 'failed', phase: null };
/** The states in which Manager's answer is still to come (`work_changed` says when to read it again). */
const WAITING = new Set(['waking', 'idle']);

/**
 * MG8 (book 09D §8, MC-MG13 §4, MC-MG15 §2; card 7): "Time on this item was wrong?" from a session's ⋯ menu. A
 * confirmation first (it cannot be undone); "Mark time as wrong" sends it once, and the dialog then shows Manager's
 * answer. While Manager starts the dialog waits and reads the answer again at each `work_changed`; closing it tells the
 * Mac to stop waiting (`workCorrectionStop`). Nothing is sent before the confirmation. Kit parts only.
 */
export function CorrectionDialog({ sessionId, onClose }: { sessionId: number; onClose: () => void }) {
  const [sku, setSku] = useState<string | null>(null);
  const [answer, setAnswer] = useState<Correction | null>(null);
  const sent = useRef(false);

  // The session's SKU for the dialog's sentence.
  useEffect(() => {
    let alive = true;
    sessionDeletePreview(sessionId).then(preview => { if (alive) setSku(preview.sku); }, () => undefined);
    return () => { alive = false; };
  }, [sessionId]);

  const waiting = answer !== null && WAITING.has(answer.state);
  useEffect(() => {
    if (!waiting) return;
    let alive = true;
    let off: (() => void) | undefined;
    onWorkChanged(() => {
      workCorrectionGet(sessionId).then(next => { if (alive) setAnswer(next); }, () => undefined);
    }).then(unlisten => { if (alive) off = unlisten; else unlisten(); }, () => undefined);
    return () => { alive = false; off?.(); };
  }, [waiting, sessionId]);

  // MC-MG15 §2: the dialog is gone; a correction that was sent stops waiting for Manager.
  useEffect(() => () => {
    if (sent.current) workCorrectionStop(sessionId).catch(() => undefined);
  }, [sessionId]);

  const confirm = () => {
    if (sent.current) return;
    sent.current = true;
    setAnswer({ state: 'idle', phase: null });
    workCorrect(sessionId).then(setAnswer, () => setAnswer(FAILED));
  };

  const pill = answer ? correctionPill(answer.state) : null;
  return <Dialog open onOpenChange={open => { if (!open) onClose(); }} title={CORRECTION.title}
    footer={answer === null
      ? <><QuietButton onClick={onClose}>{CORRECTION.cancel}</QuietButton><PrimaryButton onClick={confirm}>{CORRECTION.confirm}</PrimaryButton></>
      : <QuietButton onClick={onClose}>{CORRECTION.close}</QuietButton>}>
    <p className="mg-correction-body">{correctionBody(sku)}</p>
    {pill && <StatusPill tone={pill.tone}>{pill.text}</StatusPill>}
  </Dialog>;
}
