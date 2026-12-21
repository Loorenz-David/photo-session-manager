import { useState } from 'react';
import { QuietButton } from '@/components/settings-kit';
import { ContactShadowDialog } from './ContactShadowDialog';
import { LATER_METHODS, METHOD_NAMES, STUDIO_TEXTS } from './useStudio';

/**
 * SC8 Task 4 (book `10L` SR11, SR17, §Design; N14): the removal methods in the set's order — Surrounding floor, the
 * only active one — then Clean plate per shot and AI fill, shown disabled with "Later". Nothing moves while one method
 * is active (`studioSetMethods` comes with a second method). Below, the contact shadow and **Calibrate (3 shots)…**.
 */
export function MethodsCard({ methods }: { methods: readonly string[] }) {
  const [calibrating, setCalibrating] = useState(false);
  const [done, setDone] = useState(false);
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
      {done && <span className="sk-item-sub" role="status">{STUDIO_TEXTS.shadowDone}</span>}
    </span>
    {calibrating && <ContactShadowDialog open onOpenChange={setCalibrating} onDone={() => setDone(true)} />}
  </section>;
}
