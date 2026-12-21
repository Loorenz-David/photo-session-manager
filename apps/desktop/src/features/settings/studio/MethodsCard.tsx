import { useState } from 'react';
import { QuietButton } from '@/components/settings-kit';
import type { StudioView } from '@/services/studio';
import { ContactShadowDialog } from './ContactShadowDialog';
import { LATER_METHODS, METHOD_NAMES, STUDIO_TEXTS, contactShadowLine } from './useStudio';

/**
 * SC8 Task 4 (book `10L` SR11, SR17, §Design; N14): the removal methods in the set's order — Surrounding floor, the
 * only active one — then Clean plate per shot and AI fill, shown disabled with "Later". Nothing moves while one method
 * is active (`studioSetMethods` comes with a second method). Below, the contact shadow — its current strength and
 * radius ("Contact shadow: 30 % · 12 px", or "Not calibrated") — and **Calibrate (3 shots)…**.
 */
export function MethodsCard({ methods, contactShadow = null }: { methods: readonly string[]; contactShadow?: StudioView['contact_shadow'] }) {
  const [calibrating, setCalibrating] = useState(false);
  // The calibration's answer, shown at once (the page's read catches up through `qk.studio()`).
  const [answered, setAnswered] = useState<StudioView['contact_shadow'] | undefined>(undefined);
  const shadow = answered !== undefined ? answered : contactShadow;
  const active = methods.filter(method => !LATER_METHODS.includes(method));
  const row = (method: string, n: number, later: boolean) => {
    const named = METHOD_NAMES[method] ?? { name: method, what: '' };
    return <li key={method} className="sk-item" aria-label={named.name} aria-disabled={later || undefined} style={later ? { opacity: 0.55 } : undefined}>
      <span className="sk-item-order" aria-hidden="true">{n}</span>
      <span className="sk-item-text">
        <span className="sk-item-title">{named.name}</span>
        {named.what && <span className="sk-item-sub">{named.what}</span>}
      </span>
      <span className="sk-item-sub">{later ? STUDIO_TEXTS.later : STUDIO_TEXTS.on}</span>
    </li>;
  };
  return <section className="sk-card" aria-label={STUDIO_TEXTS.methods}>
    <span className="sk-item-list-title">{STUDIO_TEXTS.methods}</span>
    <span className="sk-dialog-note">{STUDIO_TEXTS.methodsLead}</span>
    <ol className="sk-item-rows" aria-label="Methods">
      {active.map((method, i) => row(method, i + 1, false))}
      {LATER_METHODS.map((method, i) => row(method, active.length + i + 1, true))}
    </ol>
    <span style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
      <span className="sk-item-title">{STUDIO_TEXTS.contactShadow}</span>
      <QuietButton onClick={() => setCalibrating(true)}>{STUDIO_TEXTS.calibrateShadow}</QuietButton>
    </span>
    <span className="sk-item-sub" role="status">{contactShadowLine(shadow)}</span>
    {calibrating && <ContactShadowDialog open onOpenChange={setCalibrating} onDone={view => setAnswered(view.contact_shadow)} />}
  </section>;
}
