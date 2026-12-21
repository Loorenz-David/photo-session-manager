import { createContext, useContext, type ReactNode } from 'react';
import { ContextMenu, DropdownMenu } from 'radix-ui';
import { MoreHorizontal } from 'lucide-react';
import { useQueries } from '@tanstack/react-query';
import { toast } from 'sonner';
import { canCompose, COMPOSE_WAITING } from '@/services/compositions';
import { developNatively, redevelop, type DevelopView } from '@/services/develop';
import { ensureWindowBridge, reads, windowClient } from '@/lib/query';
import { useClipboardComposition } from '@/features/compose/useClipboardComposition';
import type { Photo } from '@/services/photos';

/** NE15: the workspace's selected photos, in display order (the menus act on them when the photo is one of them). */
export const PhotoSelectionContext = createContext<readonly Photo[]>([]);

/** NE15 (10M MC-ND14 §2, MC-ND9 §2): the menu words for the development source. */
export const SOURCE_MENU_TEXTS = {
  developNatively: 'Develop natively',
  redevelop: 'Re-develop',
  publishedChange: 'Published photos will show as changed',
};

/** The develop views (source, pin state) of `photoIds`, read through `qk.develop(id)`; only the answered ones. */
export function useDevelopViews(photoIds: readonly number[]): DevelopView[] {
  ensureWindowBridge();
  return useQueries({ queries: photoIds.map(id => reads.develop(id)) }, windowClient())
    .map(result => result.data)
    .filter((view): view is DevelopView => Boolean(view));
}

/**
 * NE15 Task 4: what the source entries act on. "Develop natively" takes the Capture One photos (a published one, i.e.
 * held by a confirmed publish, `pinned`, adds the note: Develop natively is a person's change, MC-ND14 §2); "Re-develop"
 * takes the native ones (MC-ND9 §2).
 */
export function sourceTargets(views: readonly DevelopView[]) {
  const captureOne = views.filter(view => view.source === 'capture_one');
  return {
    captureOne: captureOne.map(view => view.photo_id),
    published: captureOne.some(view => view.pin_state === 'pinned'),
    native: views.filter(view => view.source === 'native').map(view => view.photo_id),
  };
}

const fail = (what: string) => (error: unknown) => { toast.error(`${what} failed: ${(error as Error).message ?? String(error)}`); };

/** The source entries, rendered only while a menu is open (so a closed menu reads nothing). */
function SourceEntries({ photo, Item }: { photo: Photo; Item: typeof DropdownMenu.Item | typeof ContextMenu.Item }) {
  const selection = useContext(PhotoSelectionContext);
  const ids = selection.some(selected => selected.id === photo.id) ? selection.map(selected => selected.id) : [photo.id];
  const targets = sourceTargets(useDevelopViews(ids));
  return <>
    {targets.captureOne.length > 0 && <Item className="photo-menu-item" onSelect={() => { developNatively(targets.captureOne).catch(fail(SOURCE_MENU_TEXTS.developNatively)); }}>
      <span>{SOURCE_MENU_TEXTS.developNatively}</span>
      {targets.published && <small className="photo-menu-why">{SOURCE_MENU_TEXTS.publishedChange}</small>}
    </Item>}
    {targets.native.length > 0 && <Item className="photo-menu-item" onSelect={() => { redevelop(null, targets.native).catch(fail(SOURCE_MENU_TEXTS.redevelop)); }}>
      <span>{SOURCE_MENU_TEXTS.redevelop}</span>
    </Item>}
  </>;
}

export type PhotoMenuAction = 'compose' | 'split' | 'normal' | 'apply' | 'toggle' | 'assign' | 'move' | 'copy' | 'delete';

type Entry = { action: PhotoMenuAction; label: string; hint?: string; danger?: boolean; disabled?: boolean };

/**
 * Entries of the ⋯ menu and the right-click menu (COMPONENTS.md §Workspace: Photo ⋯ menu / right-click; 10D: Compose…,
 * and Split / Normal — the one that changes the photo's kind, for Main and Condition photos with a frame).
 */
function entries(photo: Photo, canApply: boolean): Entry[] {
  const kindEntry: Entry =
    photo.composition.kind === 'split'
      ? { action: 'normal', label: 'Normal', hint: 'S', disabled: !canCompose(photo) }
      : { action: 'split', label: 'Split', hint: 'S', disabled: !canCompose(photo) };
  return [
    { action: 'compose', label: 'Compose…', hint: 'R', disabled: !canCompose(photo) },
    photo.classification === 'condition'
      ? { action: 'toggle', label: 'Move to Main', hint: 'A' }
      : { action: 'toggle', label: 'Move to Condition', hint: 'C' },
    kindEntry,
    ...(canApply ? [{ action: 'apply' as const, label: 'Apply composition to selected' }] : []),
    { action: 'assign', label: 'Assign to product…' },
    { action: 'move', label: 'Move to session…' },
    { action: 'copy', label: 'Copy to session…' },
    { action: 'delete', label: 'Deny', hint: '⌫', danger: true },
  ];
}

type MenuProps = { photo: Photo; onAction: (action: PhotoMenuAction, photo: Photo) => void; canApply?: boolean };

/** The ⋯ button on the stage bar: actions for the active photo. */
export function PhotoMenuButton({ photo, onAction, canApply = false }: MenuProps) {
  const hasClipboard = useClipboardComposition() !== null;
  return (
    <DropdownMenu.Root modal={false}>
      <DropdownMenu.Trigger className="stage-icon-button" aria-label="Photo actions">
        <MoreHorizontal />
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content className="photo-menu" align="center" sideOffset={6}>
          {entries(photo, canApply && hasClipboard).map(entry => (
            <DropdownMenu.Item
              key={entry.action}
              className="photo-menu-item"
              data-danger={entry.danger || undefined}
              disabled={entry.disabled}
              onSelect={() => onAction(entry.action, photo)}
            >
              <span>{entry.label}</span>
              {entry.action === 'compose' && entry.disabled ? <small className="photo-menu-why">{COMPOSE_WAITING}</small> : entry.hint && <kbd>{entry.hint}</kbd>}
            </DropdownMenu.Item>
          ))}
          <SourceEntries photo={photo} Item={DropdownMenu.Item} />
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}

/** Right-click menu around a tile. */
export function PhotoContextMenu({ photo, onAction, children, canApply = false }: MenuProps & { children: ReactNode }) {
  const hasClipboard = useClipboardComposition() !== null;
  return (
    <ContextMenu.Root modal={false}>
      <ContextMenu.Trigger asChild>{children}</ContextMenu.Trigger>
      <ContextMenu.Portal>
        <ContextMenu.Content className="photo-menu">
          {entries(photo, canApply && hasClipboard).map(entry => (
            <ContextMenu.Item
              key={entry.action}
              className="photo-menu-item"
              data-danger={entry.danger || undefined}
              disabled={entry.disabled}
              onSelect={() => onAction(entry.action, photo)}
            >
              <span>{entry.label}</span>
              {entry.action === 'compose' && entry.disabled ? <small className="photo-menu-why">{COMPOSE_WAITING}</small> : entry.hint && <kbd>{entry.hint}</kbd>}
            </ContextMenu.Item>
          ))}
          <SourceEntries photo={photo} Item={ContextMenu.Item} />
        </ContextMenu.Content>
      </ContextMenu.Portal>
    </ContextMenu.Root>
  );
}
