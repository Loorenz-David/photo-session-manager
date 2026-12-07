import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { illustrationKeepAsGuide, illustrationReferenceRender, illustrationUrl, type IllustrationCard } from '@/services/illustrations';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/**
 * ID3 (08D §8, KG.1): "Keep as guide" on one drawing. Mounted when the action is pressed: a view with no reference
 * yet keeps it and says so; a view that already has one asks "Replace the reference drawing for Front?" first.
 */
export function KeepAsGuideDialog({ card, itemType, onDone }: { card: IllustrationCard; itemType: string; onDone: () => void }) {
  const id = card.illustration_id!;
  const [asking, setAsking] = useState(false);
  const [current, setCurrent] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const done = useRef(onDone);
  done.current = onDone;
  const kept = `Kept as the ${card.name} guide${itemType ? ` for ${itemType}` : ''}`;

  useEffect(() => {
    let alive = true;
    illustrationKeepAsGuide(id, false)
      .then(result => {
        if (!alive) return;
        if (result.kind === 'needs_confirm') {
          setAsking(true);
          illustrationReferenceRender(card.view_id, null).then(path => { if (alive) setCurrent(path); }).catch(() => undefined);
        } else {
          toast.success(kept);
          done.current();
        }
      })
      .catch(cause => { if (alive) { toast.error(message(cause)); done.current(); } });
    return () => { alive = false; };
    // One request per press: the dialog is mounted for one drawing.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);

  const replace = async () => {
    setBusy(true);
    try {
      await illustrationKeepAsGuide(id, true);
      toast.success(kept);
    } catch (cause) {
      toast.error(message(cause));
    } finally {
      onDone();
    }
  };

  return (
    <Dialog open={asking} onOpenChange={next => { if (!next) onDone(); }}>
      <DialogContent>
        <DialogTitle>Replace the reference drawing for {card.name}?</DialogTitle>
        <DialogDescription>{itemType || 'This item type'} already keep a {card.name} drawing. The measuring guide will use this one instead.</DialogDescription>
        <div className="keep-compare">
          <figure><div className="checker">{current && <img src={illustrationUrl(current)} alt={`Current ${card.name} reference`} />}</div><figcaption>Now</figcaption></figure>
          <figure><div className="checker">{card.webp_path && <img src={illustrationUrl(card.webp_path)} alt={`New ${card.name} reference`} />}</div><figcaption>New</figcaption></figure>
        </div>
        <DialogFooter>
          <button type="button" disabled={busy} onClick={onDone}>Keep current</button>
          <button type="button" data-primary disabled={busy} onClick={() => void replace()}>Replace</button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
