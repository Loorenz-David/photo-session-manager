import { useState } from 'react';
import { PhotoChip } from '@/components/photo/PhotoMention';
import { ResearchLink } from '@/components/ResearchLink';
import type { AttributeValue } from '@/services/attributes';
import { useFormPhotos } from './FormPhotos';
import { photoNumbers } from './photoNumbers';

function plural(n: number, one: string, many: string): string {
  return n === 1 ? `1 ${one}` : `${n} ${many}`;
}

/** EK4: whether the value rests on photos, so its listings are only "also on" (shown on request). */
export function readFromPhotos(value: AttributeValue): boolean {
  const kind = value.ai_evidence?.kind;
  return kind === 'photos' || kind === 'label_photo';
}

/**
 * EK4 (A35 (6)): where a research value came from, the first line of the AI popover and of the AI review tab's entry.
 * Photos come first ("From photos" with their chips in form order); listings that agree with a photo value are secondary:
 * "also on n listings" shows their links when pressed. A value with no recorded evidence shows no line (as before).
 */
export function EvidenceLine({ value, sessionId }: { value: AttributeValue; sessionId?: number }) {
  const photos = useFormPhotos();
  const [showListings, setShowListings] = useState(false);
  const evidence = value.ai_evidence;
  if (!evidence) return null;
  const sources = value.ai_sources ?? [];
  const order = [...photoNumbers(photos).keys()];
  const ids = [...evidence.photo_ids].sort((a, b) => {
    const at = (id: number) => { const i = order.indexOf(id); return i < 0 ? Number.MAX_SAFE_INTEGER : i; };
    return at(a) - at(b) || a - b;
  });
  const chips = ids.map(id => <PhotoChip key={id} photoId={id} />);
  let lead: React.ReactNode;
  switch (evidence.kind) {
    case 'photos':
      lead = ids.length === 0 ? 'From the photos' : <>{ids.length === 1 ? 'From photo' : 'From photos'} {chips}</>;
      break;
    case 'label_photo':
      lead = <>From the label in photo {chips}</>;
      break;
    case 'listings':
      lead = `From ${plural(sources.length, 'listing', 'listings')}`;
      break;
    case 'selected_page':
      lead = 'From the page you selected';
      break;
    default:
      return null;
  }
  const also = readFromPhotos(value) && sources.length > 0;
  return (
    <div className="flex flex-col gap-1" data-evidence={evidence.kind}>
      <p className="flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs font-semibold">
        <span>{lead}</span>
        {also && (
          <button
            type="button"
            aria-expanded={showListings}
            className="rounded-full px-1.5 text-[11px] font-medium text-muted-foreground underline-offset-2 hover:bg-muted hover:underline"
            onClick={() => setShowListings(shown => !shown)}
          >
            also on {plural(sources.length, 'listing', 'listings')}
          </button>
        )}
      </p>
      {also && showListings && (
        <ul className="flex flex-col gap-0.5 text-xs" aria-label="Agreeing listings">
          {sources.map(source => (
            <li key={source} className="truncate">
              <ResearchLink href={source} sessionId={sessionId} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
