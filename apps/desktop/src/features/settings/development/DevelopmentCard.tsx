import { toast } from 'sonner';
import { Segmented, Switch } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { saveSettings } from '@/services/settings';

/** The card's words (book `10K` ND11, ND12; plan NE15 Task 1). */
export const DEVELOPMENT_TEXTS = {
  title: 'Development',
  source: 'New sessions are developed by',
  captureOne: 'Capture One',
  native: 'Session Manager',
  note: 'Open sessions keep their source until you switch them. Published photos never change by themselves.',
  shadow: 'Also make a native preview of Capture One photos, to compare',
};

type Source = 'capture_one' | 'native';

/**
 * NE15 Task 1 (10K ND11, ND12; 10M MC-ND14 §1; master plan §4.7): Settings › Capture One › Development. The source for
 * new sessions (`development.source`, missing = Capture One) and the shadow previews switch
 * (`development.shadow_previews`, missing = on). Each control saves by itself (outside the page's Save footer).
 */
export function DevelopmentCard() {
  const settings = useWindowQuery(reads.settings()).data;
  const development = settings?.development;
  const source: Source = development?.source === 'native' ? 'native' : 'capture_one';
  const shadow = development?.shadow_previews ?? true;

  const save = (patch: { source?: Source; shadow_previews?: boolean }) => {
    saveSettings({ development: patch }).then(saved => { writeAnswer(qk.settings(), saved); },
      error => { toast.error(`Development not saved: ${(error as Error).message}`); });
  };

  return <section className="sk-card flex flex-col gap-2" aria-label={DEVELOPMENT_TEXTS.title}>
    <span className="sk-item-list-title">{DEVELOPMENT_TEXTS.title}</span>
    <div className="flex flex-wrap items-center gap-3">
      <span id="development-source-label">{DEVELOPMENT_TEXTS.source}</span>
      <Segmented<Source> aria-label={DEVELOPMENT_TEXTS.source} value={source} disabled={!settings}
        options={[{ value: 'capture_one', label: DEVELOPMENT_TEXTS.captureOne }, { value: 'native', label: DEVELOPMENT_TEXTS.native }]}
        onChange={next => save({ source: next })} />
    </div>
    <p className="sk-dialog-note">{DEVELOPMENT_TEXTS.note}</p>
    <Switch label={DEVELOPMENT_TEXTS.shadow} checked={shadow} disabled={!settings} onChange={on => save({ shadow_previews: on })} />
  </section>;
}
