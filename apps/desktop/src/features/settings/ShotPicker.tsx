import { useState } from 'react';
import { ChevronDown } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import type { GuideShot, ShotGroup } from '@/services/dimensionGuide';
import { previewUrl } from '@/services/sessions';

// IC2 GS.9 (book 08D §16 item 6, 10G §15): a view's shot chosen by its picture. Thumbnails with their number and name,
// grouped by set (Original first), a set's own photo where it replaced the Original's. In the Original every group is
// offered (a view may use a shot a set added, GS.4); in a set only that set's group.

/** "Shot 3 · Side wide": a shot as the picker and the view settings name it. */
export function shotLabel(shot: Pick<GuideShot, 'shoot_no' | 'name'>): string {
  return `Shot ${shot.shoot_no}${shot.name ? ` · ${shot.name}` : ''}`;
}

export function ShotPicker({ groups, setId, value, onPick }: {
  groups: readonly ShotGroup[];
  /** The open set; `null` is the Original. */
  setId: number | null;
  /** The view's shot (`container_id`), or `null`. */
  value: number | null;
  onPick: (containerId: number | null) => void;
}) {
  const [open, setOpen] = useState(false);
  const shown = setId === null ? groups : groups.filter(group => group.set_id === setId);
  const current = shown.flatMap(group => group.shots).find(shot => shot.container_id === value)
    ?? groups.flatMap(group => group.shots).find(shot => shot.container_id === value);
  const pick = (containerId: number | null) => { setOpen(false); if (containerId !== value) onPick(containerId); };
  return <Popover open={open} onOpenChange={setOpen}>
    <PopoverTrigger asChild>
      <Button type="button" variant="outline" size="sm" aria-label="View shot">
        {current ? shotLabel(current) : 'No shot'} <ChevronDown aria-hidden />
      </Button>
    </PopoverTrigger>
    <PopoverContent align="start" className="shot-picker w-[28rem]">
      {shown.map(group => <section key={group.set_id ?? 'original'} className="shot-picker-group" aria-label={`Shots of ${group.name}`}>
        <h4 className="section-caps">{group.name}</h4>
        <ul className="shot-picker-grid">
          {group.shots.map(shot => <li key={shot.container_id}>
            <button type="button" className="shot-picker-shot" aria-label={shotLabel(shot)} aria-pressed={shot.container_id === value}
              onClick={() => pick(shot.container_id)}>
              <span className="template-example">
                {shot.example_path ? <img src={previewUrl(shot.example_path)} alt={`${group.name} ${shotLabel(shot)}`} draggable={false} /> : <span aria-hidden>{shot.shoot_no}</span>}
              </span>
              <span className="shot-picker-name"><b>{shot.shoot_no}</b> {shot.name ?? `Shot ${shot.shoot_no}`}</span>
            </button>
          </li>)}
          {group.shots.length === 0 && <li className="health-detail">No shot in this set.</li>}
        </ul>
      </section>)}
      {setId === null && <Button type="button" variant="link" size="sm" onClick={() => pick(null)}>No shot</Button>}
    </PopoverContent>
  </Popover>;
}
