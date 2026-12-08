import { useEffect, useState } from 'react';
import type { DrawingsFieldStatusDto } from '@/services/bindings';
import { freshRead, reads } from '@/lib/query';

/** ID4 (PB.2): the dimension drawings field's status in the shop, from the stored definitions. */
export type DrawingsFieldStatus = DrawingsFieldStatusDto;

export async function drawingsFieldStatus(): Promise<DrawingsFieldStatus> {
  // CR30: through the window's client (`qk.drawingsField()`), fresh after each save.
  return freshRead(reads.drawingsField());
}

/** The pill text per status (08D §10 design); `null` = no pill (no key set, or the status is unknown). */
export function drawingsFieldPillText(status: DrawingsFieldStatus | null): { text: string; ok: boolean } | null {
  switch (status) {
    case 'found': return { text: 'Found', ok: true };
    case 'missing': return { text: 'Not found in the shop', ok: false };
    case 'not_file_list': return { text: 'Not a file list', ok: false };
    default: return null;
  }
}

/**
 * ID4: the pill beside "Dimension drawings key" in Settings → Shopify: "Found", "Not found in the shop" or "Not a file
 * list" for the saved key. `version` changes after each save so the status is read again; `shown` is false while the
 * field holds an unsaved key (the status is the saved key's).
 */
export function DrawingsFieldPill({ version, shown }: { version: number; shown: boolean }) {
  const [status, setStatus] = useState<DrawingsFieldStatus | null>(null);
  useEffect(() => {
    let live = true;
    drawingsFieldStatus().then(next => { if (live) setStatus(next); }, () => { if (live) setStatus(null); });
    return () => { live = false; };
  }, [version]);
  const pill = shown ? drawingsFieldPillText(status) : null;
  if (!pill) return null;
  return <span data-drawings-field-status={status ?? undefined} className={pill.ok ? 'pill pill-published' : 'pill pill-failed'}>{pill.text}</span>;
}
