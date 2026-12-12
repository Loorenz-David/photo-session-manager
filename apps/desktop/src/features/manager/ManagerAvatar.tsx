import { toast } from 'sonner';
import { Avatar, Menu, StatusPill, type MenuItem } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { workContinue, workPhotographerSet, workWakeRetry } from '@/services/work';
import { AVATAR, TEXTS, avatarName, heldCount, needsAttention } from './texts';
import { useTrackerView } from './useTrackerView';
import './manager.css';

/** The panel's item ids. A photographer's is `who:<worker id>`, so no worker id can be another item. */
const ACTION = 'action';
const NOBODY = 'nobody';
const SETTINGS = 'settings';
const WHO = 'who:';

function failed(what: string) {
  return (error: unknown) => { toast.error(`${what}: ${(error as Error)?.message ?? String(error)}`); };
}

/**
 * The header's one Manager element (book 09D §6.4, E37; §12 AV, DOT): a round avatar with the initial of the
 * photographer shooting, shown once a key is stored, with a small dot only when something is wrong. Its panel holds
 * the rest: the tracking state in words (the kit's status pill, and how many completions wait), the one thing the
 * state offers as the first item (Continue and Track here are one command, D3; Try again), who is shooting (a pick is
 * a save of the Manager settings, D7), and Manager settings. It follows the kept Manager settings and `work_state`,
 * which `work_changed` reads again. The window computes no time.
 */
export function ManagerAvatar() {
  const settings = useWindowQuery(reads.workSettings()).data;
  const { state, view } = useTrackerView();
  if (!settings || !settings.key_stored) return null;

  const people = settings.photographers;
  const current = people.find(photographer => photographer.worker_id === settings.current) ?? null;
  const attention = needsAttention(state, settings.held);
  const action = view?.action && (view.action.kind === 'continue' || view.action.kind === 'retry') ? view.action : null;

  const items: MenuItem[] = [];
  if (action) items.push({ id: ACTION, label: action.label });
  people.forEach((photographer, index) => items.push({
    id: `${WHO}${photographer.worker_id}`, label: photographer.username, checked: photographer === current,
    heading: index === 0 ? TEXTS.picker : undefined,
  }));
  // D18: nobody is a choice only between several photographers.
  if (people.length >= 2) items.push({ id: NOBODY, label: TEXTS.nobody, checked: false });
  items.push({ id: SETTINGS, label: AVATAR.settings, separatorBefore: items.length > 0 });

  const shooting = (workerId: string | null) => {
    workPhotographerSet(workerId).then(answer => { writeAnswer(qk.workSettings(), answer); }, failed("Could not change who's shooting"));
  };
  const select = (id: string) => {
    if (id === SETTINGS) openSettingsSection('manager');
    else if (id === NOBODY) shooting(null);
    else if (id.startsWith(WHO)) shooting(id.slice(WHO.length));
    else if (id === ACTION && action?.kind === 'continue') workContinue().catch(failed('Could not continue tracking'));
    else if (id === ACTION && action?.kind === 'retry') workWakeRetry().catch(failed('Could not start Manager'));
  };

  const waiting = settings.held.length;
  const block = view || waiting > 0 ? <div className="mg-panel-state">
    {view && <StatusPill tone={view.tone} detail={view.detail}>{view.text}</StatusPill>}
    {waiting > 0 && <span className="mg-panel-held">{heldCount(waiting)}</span>}
  </div> : undefined;

  return <Menu bare align="end" aria-label={avatarName(current?.username ?? null, attention)} header={block} items={items} onSelect={select}
    trigger={<Avatar name={current?.username ?? null} dot={attention} />} />;
}
