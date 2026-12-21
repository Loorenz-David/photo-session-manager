import { useState } from 'react';
import { DropdownMenu } from 'radix-ui';
import { MoreHorizontal } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { reads, useWindowQuery } from '@/lib/query';
import { sessionSourceSet, type DevelopSource, type DevelopView } from '@/services/develop';
import { useDevelopViews } from './PhotoMenu';

/** NE15 Task 3 (10M MC-ND14 §2; 10K ND11): the words of the session's source switch. */
export const SESSION_SOURCE_TEXTS = {
  toNative: 'Develop this session natively',
  toCaptureOne: 'Develop this session with Capture One',
  reading: 'Develop this session…',
  confirm: 'Confirm',
  cancel: 'Cancel',
};

const photos = (n: number) => (n === 1 ? '1 photo' : `${n} photos`);
const published = (n: number) => (n === 1 ? '1 published photo keeps its rendering.' : `${n} published photos keep their rendering.`);

/**
 * A session's source, as its photos say it (MC-ND14 §1–§2: every photo that is not pinned takes the session's source;
 * no read carries the session's own column): native when it has unpinned photos and all of them are native, else
 * Capture One (the book's default).
 */
export function sessionSourceOf(views: readonly DevelopView[]): DevelopSource {
  const unpinned = views.filter(view => view.pin_state !== 'pinned');
  return unpinned.length > 0 && unpinned.every(view => view.source === 'native') ? 'native' : 'capture_one';
}

/** What switching to `target` does (MC-ND14 §2): the unpinned photos of another source change, the pinned keep theirs. */
export function switchSentence(views: readonly DevelopView[], target: DevelopSource): string {
  const changing = views.filter(view => view.pin_state !== 'pinned' && view.source !== target).length;
  const kept = views.filter(view => view.pin_state === 'pinned').length;
  const how = target === 'native' ? 'developed natively' : 'developed with Capture One';
  const first = `${photos(changing)} will be ${how}.`;
  return kept > 0 ? `${first} ${published(kept)}` : first;
}

type Pending = { target: DevelopSource; sentence: string };

/** The menu item, mounted only while the menu is open (so a closed menu reads nothing). */
function SwitchItem({ sessionId, onChoose }: { sessionId: number; onChoose: (pending: Pending) => void }) {
  const view = useWindowQuery(reads.sessionView(sessionId)).data;
  const views = useDevelopViews(view?.photos.map(photo => photo.id) ?? []);
  const ready = view !== undefined && views.length === view.photos.length;
  const target: DevelopSource = sessionSourceOf(views) === 'native' ? 'capture_one' : 'native';
  return <DropdownMenu.Item className="photo-menu-item" disabled={!ready} onSelect={() => onChoose({ target, sentence: switchSentence(views, target) })}>
    <span>{!ready ? SESSION_SOURCE_TEXTS.reading : target === 'native' ? SESSION_SOURCE_TEXTS.toNative : SESSION_SOURCE_TEXTS.toCaptureOne}</span>
  </DropdownMenu.Item>;
}

/**
 * NE15 Task 3: a session row's ⋯ menu in the sessions panel. Its one item is the opposite of the session's source; the
 * confirm dialog says how many photos change and how many published photos keep their rendering; Confirm sends
 * `sessionSourceSet(id, target)` once, Cancel sends nothing.
 */
export function SessionSourceMenu({ sessionId, title }: { sessionId: number; title: string }) {
  const [pending, setPending] = useState<Pending | null>(null);
  const [busy, setBusy] = useState(false);
  const confirm = () => {
    if (!pending || busy) return;
    setBusy(true);
    sessionSourceSet(sessionId, pending.target)
      .catch(error => { toast.error(`Switching the session failed: ${(error as Error).message ?? String(error)}`); })
      .finally(() => { setBusy(false); setPending(null); });
  };
  return <>
    <DropdownMenu.Root modal={false}>
      <DropdownMenu.Trigger className="row-menu" aria-label={`Session actions for ${title}`}>
        <MoreHorizontal aria-hidden />
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content className="photo-menu" align="end" sideOffset={4}>
          <SwitchItem sessionId={sessionId} onChoose={setPending} />
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
    <Dialog open={pending !== null} onOpenChange={open => { if (!open && !busy) setPending(null); }}>
      <DialogContent>
        <DialogTitle>{pending?.target === 'capture_one' ? `${SESSION_SOURCE_TEXTS.toCaptureOne}?` : `${SESSION_SOURCE_TEXTS.toNative}?`}</DialogTitle>
        <DialogDescription>{pending?.sentence}</DialogDescription>
        <DialogFooter>
          <Button variant="outline" onClick={() => setPending(null)} disabled={busy}>{SESSION_SOURCE_TEXTS.cancel}</Button>
          <Button onClick={confirm} disabled={busy} aria-busy={busy ? 'true' : undefined}>{SESSION_SOURCE_TEXTS.confirm}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </>;
}
