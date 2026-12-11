import { toast } from 'sonner';
import { Menu } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { workPhotographerSet } from '@/services/work';
import { TEXTS } from './texts';

/** The menu's id for "Nobody" (a worker id is never empty). */
const NOBODY = '';

/**
 * "Who's shooting?" (book 09D card 1; MG2): the header's picker of the photographer Manager books this Mac's time to.
 * A kit `Menu` whose button names the photographer shooting now, or asks; its items are the photographers of
 * Settings → Manager, then `Nobody`. The choice is kept by the Mac (`workPhotographerSet`), so it is remembered across
 * launches; the button follows the kept Manager settings, which `work_changed` reads again. Nothing is shown while
 * Settings → Manager has no photographers (a Mac that does not use Manager looks as before).
 */
export function PhotographerPicker() {
  const settings = useWindowQuery(reads.workSettings()).data;
  if (!settings || settings.photographers.length === 0) return null;
  const current = settings.photographers.find(photographer => photographer.worker_id === settings.current);
  const pick = (id: string) => {
    workPhotographerSet(id === NOBODY ? null : id).then(
      answer => { writeAnswer(qk.workSettings(), answer); },
      error => { toast.error(`Could not change who's shooting: ${(error as Error)?.message ?? String(error)}`); },
    );
  };
  return <Menu trigger={current?.username ?? TEXTS.picker} caption={current ? TEXTS.picker : undefined} align="end" onSelect={pick}
    items={[...settings.photographers.map(photographer => ({ id: photographer.worker_id, label: photographer.username })), { id: NOBODY, label: TEXTS.nobody }]} />;
}
