import { useState } from 'react';
import { toast } from 'sonner';
import { FieldSelect, FormGrid, PageHeader } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { saveSettings } from '@/services/settings';
import { BaselineCard } from './BaselineCard';
import { LookEditor } from './LookEditor';
import { LooksList } from './LooksList';
import { LOOKS_TEXTS, looksWritten, takeRequestedLook } from './useLooks';

type DefaultSlot = 'main_look' | 'condition_look';

/**
 * NE11 (book `10K` §What the photographer gets 4, §Design 4): Settings › Looks, where looks are really edited. At the top
 * the two default looks ("Main shots without a look", "Condition photos": `development.main_look` / `condition_look`);
 * then the looks list with the Camera baseline card, and the selected look's editor. Opened from the editor's
 * "Colour ranges, curves, detail ›", it starts on that photo's look.
 */
export function LooksPage() {
  const looks = useWindowQuery(reads.looks()).data;
  const settings = useWindowQuery(reads.settings()).data;
  const [chosen, setChosen] = useState<number | null>(() => takeRequestedLook());
  const list = looks ?? [];
  const selected = list.find(look => look.id === chosen) ?? list[0] ?? null;
  const development = settings?.development;

  const setDefault = (slot: DefaultSlot, value: string) => {
    const look = value === '' ? null : Number(value);
    saveSettings({ development: slot === 'main_look' ? { main_look: look } : { condition_look: look } }).then(saved => {
      writeAnswer(qk.settings(), saved);
      return looksWritten();
    }, error => { toast.error(`Default look not saved: ${(error as Error).message}`); });
  };
  const options = [{ value: '', label: LOOKS_TEXTS.noLook }, ...list.map(look => ({ value: String(look.id), label: look.name }))];
  const defaultSelect = (slot: DefaultSlot, id: string, label: string) => ({
    label, id,
    control: <FieldSelect id={id} aria-label={label} value={development?.[slot] != null ? String(development[slot]) : ''} options={options}
      disabled={!settings} onChange={value => setDefault(slot, value)} />,
  });

  return <div className="sk-page">
    <PageHeader title={LOOKS_TEXTS.page} />
    <div className="sk-views-body">
      <div className="sk-views-side">
        <LooksList looks={list} selected={selected?.id ?? null} onSelect={setChosen} />
        <BaselineCard />
      </div>
      <div className="sk-page-body">
        <p className="sk-page-lead">{LOOKS_TEXTS.lead}</p>
        <FormGrid rows={[
          defaultSelect('main_look', 'looks-main-default', LOOKS_TEXTS.mainDefault),
          defaultSelect('condition_look', 'looks-condition-default', LOOKS_TEXTS.conditionDefault),
        ]} />
        {selected
          ? <LookEditor key={selected.id} look={selected} />
          : looks !== undefined && <p className="sk-page-lead">No look yet. Click New look to make one.</p>}
      </div>
    </div>
  </div>;
}
