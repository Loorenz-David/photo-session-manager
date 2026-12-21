import type { CleanupView } from '@/services/studio';
import { reasonLabel, regionLabel } from './useCleanup';

const percent = (value: number | null) => `${(value ?? 0) * 100}%`;

/**
 * SC9 Task 2 (book `10L` §Design, `10K` §Design 3): Show clean-up (H). Laid over the picture as the picture itself is
 * laid out (same box, same turn and flip, inside the perspective layer when the photo has one), so each region's box —
 * fractions of the source frame (SRS6) — outlines the pixels it changed. Each outline carries its method ("Surrounding
 * floor") or "Marked by you"; the labels are turned back so they read upright.
 */
export function CleanupOverlay({ found, swapped, transform, turns, flipped }: {
  found: CleanupView['found'];
  /** The picture is laid out with its sides exchanged (as the `img`). */
  swapped: boolean;
  /** The picture's own transform (turn, then flip). */
  transform: string;
  turns: number;
  flipped: boolean;
}) {
  const upright = `scaleX(${flipped ? -1 : 1}) rotate(${-turns * 90}deg)`;
  return (
    <div className="cleanup-overlay" data-swapped={swapped || undefined} style={{ transform }} aria-label="Clean-up changes" role="group">
      {found.map((region, index) => (
        <div key={index} className="cleanup-region" data-marked={region.finders.includes('mark') || undefined}
          style={{ left: percent(region.x), top: percent(region.y), width: percent(region.w), height: percent(region.h) }}>
          <span className="cleanup-region-label" style={{ transform: upright }}>{regionLabel(region)}</span>
        </div>
      ))}
    </div>
  );
}

/** SC9 Task 2 (MC-SR12 §2): a Check clean-up photo's reasons, over the stage while Show clean-up is on. */
export function CleanupReasons({ reasons }: { reasons: readonly string[] }) {
  if (reasons.length === 0) return null;
  return <p className="cleanup-reasons" role="status">{reasons.map(reasonLabel).join(' · ')}</p>;
}
