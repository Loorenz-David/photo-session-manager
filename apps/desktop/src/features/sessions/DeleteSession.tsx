import { useEffect, useState } from 'react';
import { DropdownMenu } from 'radix-ui';
import { MoreHorizontal, Trash2 } from 'lucide-react';
import { toast } from 'sonner';
import { ActionButton } from '@/components/ui/action-button';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useSharedRemoteItem } from '@/features/workspace/remote/useRemoteItem';
import { LabelDialog } from '@/features/labels/LabelDialog';
import { LabelMenuItem } from '@/features/labels/LabelMenuItem';
import { CorrectionDialog } from '@/features/manager/CorrectionDialog';
import { CORRECTION } from '@/features/manager/texts';
import { freshRead, reads, useWindowQuery } from '@/lib/query';
import { useDevelopViews } from '@/features/workspace/PhotoMenu';
import { sessionSourceOf } from '@/features/workspace/SourceSwitchDialog';
import { STUDIO_TEXTS, studioAnswered } from '@/features/settings/studio/useStudio';
import { plateArm } from '@/services/studio';
import type { LabelRunResult, LabelsAccess, SessionLabel } from '@/services/labels';
import { deleteSession, fixSessionFiles, sessionDeletePreview, sessionFilesMisplaced, type FilesFixed, type SessionDeletePreview } from '@/services/sessions';

function fixedToast(done: FilesFixed) {
  const left = done.left.length;
  if (done.moved === 0 && left > 0) {
    toast.error(`${photos(left)} could not be moved`, { description: done.left.map(l => `${l.file}: ${l.reason}`).join('\n') });
    return;
  }
  toast.success(done.moved === 1 ? '1 photo moved into this session’s folder' : `${done.moved} photos moved into this session’s folder`, {
    description: left > 0 ? `${photos(left)} left where they are: ${done.left.map(l => `${l.file}: ${l.reason}`).join('; ')}` : 'Capture One’s edits went with them.',
  });
}

/**
 * Owner correction A17 (2026-11-18): "Delete session", for test items and mistakes. Session Manager only: the
 * session's files go to the macOS Trash and its records are removed; Shopify is not changed.
 * A21: "Fix photo files location", shown only when some of the session's photos have their files in another
 * session's folder (photos moved before files followed them): their files move into this session's folder.
 */
export function SessionActionsMenu({ sessionId, onDeleted, className = 'row-menu-button', label, labelsAccess, onLabelsDone }: {
  sessionId: number;
  onDeleted: () => void;
  className?: string;
  /** L1 (09C §6): the session's label and the labels access, for the "Generate label" entry. */
  label?: SessionLabel;
  labelsAccess?: LabelsAccess | null;
  /** L3: the label dialog closed (with the run's result when one ran). */
  onLabelsDone?: (result: LabelRunResult | null) => void;
}) {
  const [confirming, setConfirming] = useState(false);
  // L3: the label dialog, rendered beside the menu so it outlives the menu closing.
  const [labelProducts, setLabelProducts] = useState<string[] | null>(null);
  const [misplaced, setMisplaced] = useState(0);
  const [fixing, setFixing] = useState(false);
  // MG8 (09D §8): "Time on this item was wrong…", offered only when the Mac says the correction can work (asked each
  // time the menu opens; never when Manager is not set up).
  const [correctable, setCorrectable] = useState(false);
  const [correcting, setCorrecting] = useState(false);
  // H4 (10H §6): Refresh from Shopify, for a remote product on screen only (an ordinary session's photos are here).
  const remote = useSharedRemoteItem(sessionId);
  return (
    <>
      <DropdownMenu.Root
        modal={false}
        onOpenChange={open => {
          if (!open) return;
          sessionFilesMisplaced(sessionId).then(setMisplaced, () => setMisplaced(0));
          freshRead(reads.workItem(sessionId)).then(item => setCorrectable(item.correctable), () => setCorrectable(false));
        }}
      >
        <DropdownMenu.Trigger className={className} aria-label="Session actions">
          <MoreHorizontal />
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content className="photo-menu" align="end" sideOffset={6}>
            {misplaced > 0 && (
              <DropdownMenu.Item
                className="photo-menu-item"
                disabled={fixing}
                onSelect={() => {
                  setFixing(true);
                  fixSessionFiles(sessionId)
                    .then(done => {
                      fixedToast(done);
                      setMisplaced(done.left.length);
                    })
                    .catch(e => toast.error((e as Error).message))
                    .finally(() => setFixing(false));
                }}
              >
                <span>Fix photo files location ({misplaced})</span>
              </DropdownMenu.Item>
            )}
            {remote?.remote && (
              <DropdownMenu.Item
                className="photo-menu-item"
                onSelect={() => {
                  remote.refresh().catch(e => toast.error(`Could not refresh from Shopify: ${(e as Error).message}`));
                }}
              >
                <span>Refresh from Shopify</span>
              </DropdownMenu.Item>
            )}
            <WidePlateItem sessionId={sessionId} />
            <LabelMenuItem label={label} access={labelsAccess} onGenerate={productId => setLabelProducts([productId])} />
            {correctable && (
              <DropdownMenu.Item className="photo-menu-item" onSelect={() => setCorrecting(true)}>
                <span>{CORRECTION.menu}</span>
              </DropdownMenu.Item>
            )}
            <DropdownMenu.Item className="photo-menu-item" data-danger onSelect={() => setConfirming(true)}>
              <span>Delete session…</span>
            </DropdownMenu.Item>
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
      {confirming && <DeleteSessionDialog sessionId={sessionId} onClose={() => setConfirming(false)} onDeleted={onDeleted} />}
      {correcting && <CorrectionDialog sessionId={sessionId} onClose={() => setCorrecting(false)} />}
      {labelProducts && (
        <LabelDialog
          productIds={labelProducts}
          onClose={result => {
            setLabelProducts(null);
            onLabelsDone?.(result);
          }}
        />
      )}
    </>
  );
}

/**
 * Whether the session develops natively (clean-up exists only then, 10L): as its photos say it (`sessionSourceOf`), or,
 * for a session without photos yet, the Mac's development source for new sessions. `null` while it is read.
 */
function useNativeSession(sessionId: number): boolean | null {
  const view = useWindowQuery(reads.sessionView(sessionId)).data;
  const views = useDevelopViews(view?.photos.map(photo => photo.id) ?? []);
  const empty = view !== undefined && view.photos.length === 0;
  const settings = useWindowQuery({ ...reads.settings(), enabled: empty }).data;
  if (!view) return null;
  if (empty) return settings ? settings.development?.source === 'native' : null;
  return views.length === view.photos.length ? sessionSourceOf(views) === 'native' : null;
}

/**
 * SC9 Task 6 (book `10L` SR17, N14; `10M` MC-SR7 §1): Take wide plate (the active set has none) or Retake wide plate, for
 * a natively developed session only: the next exposure in this session becomes the active set's wide plate. Mounted only
 * while the menu is open, so a closed menu reads nothing.
 */
function WidePlateItem({ sessionId }: { sessionId: number }) {
  const native = useNativeSession(sessionId);
  const studio = useWindowQuery({ ...reads.studio(), enabled: native === true }).data;
  if (native !== true || !studio) return null;
  return (
    <DropdownMenu.Item className="photo-menu-item" onSelect={() => {
      plateArm(sessionId).then(studioAnswered, e => toast.error(`Wide plate not armed: ${(e as Error)?.message ?? String(e)}`));
    }}>
      <span>{studio.wide_plate.state === 'present' ? STUDIO_TEXTS.retake : STUDIO_TEXTS.take}</span>
    </DropdownMenu.Item>
  );
}

function photos(n: number): string {
  return n === 1 ? '1 photo' : `${n} photos`;
}

/** The confirm dialog: what is deleted, where the files go, and that Shopify is not changed. */
export function DeleteSessionDialog({ sessionId, onClose, onDeleted }: { sessionId: number; onClose: () => void; onDeleted: () => void }) {
  const [preview, setPreview] = useState<SessionDeletePreview | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    sessionDeletePreview(sessionId)
      .then(p => alive && setPreview(p))
      .catch(e => alive && setError((e as Error).message));
    return () => {
      alive = false;
    };
  }, [sessionId]);
  const name = preview ? preview.item_type || preview.title : '';
  return (
    <Dialog open onOpenChange={open => !open && onClose()}>
      <DialogContent className="delete-session-dialog" showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>Delete {preview ? preview.sku : 'session'}?</DialogTitle>
          <DialogDescription>
            {preview ? `${name} · ${photos(preview.photos)}${preview.published ? ' · published' : ''}` : error ?? 'Loading…'}
          </DialogDescription>
        </DialogHeader>
        {preview && (
          <ul className="delete-session-facts">
            <li>Its photo files, Capture One's files of them and exported JPGs go to the macOS Trash. You can put them back from there.</li>
            <li>The session and its details are removed from Session Manager. This cannot be undone in the app.</li>
            <li>{preview.published ? 'The product in Shopify is not changed.' : 'Shopify is not changed.'}</li>
            {preview.archived && <li>Its files were already cleared after publishing; only its records are left.</li>}
            {preview.active && <li>New photos go to Unassigned from now on.</li>}
          </ul>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <ActionButton
            variant="destructive"
            disabled={!preview}
            action={async () => {
              const done = await deleteSession(sessionId);
              toast.success(`Deleted ${done.sku}`, {
                description: done.files_trashed > 0 ? `${done.files_trashed === 1 ? '1 file' : `${done.files_trashed} files`} moved to the Trash` : 'No files were left on this Mac',
              });
              onClose();
              onDeleted();
            }}
            onError={e => toast.error((e as Error).message)}
          >
            <Trash2 /> Delete session
          </ActionButton>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
