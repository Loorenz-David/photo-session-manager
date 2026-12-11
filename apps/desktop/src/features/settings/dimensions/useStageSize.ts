import { useEffect, useState } from 'react';

export type StageSize = { width: number; height: number };

/** The design's stage (800 × 520), until the box is measured. */
const DESIGN: StageSize = { width: 800, height: 520 };

/**
 * The size of the drawing's box on screen, in display px (LY: it follows the window). The line layer is drawn in these
 * px, so handles and strokes keep their size while the drawing scales, and snapping knows how many display px one
 * outline px is (SN.3).
 */
export function useStageSize(box: HTMLElement | null): StageSize {
  const [size, setSize] = useState<StageSize>(DESIGN);
  useEffect(() => {
    if (!box) return;
    const measure = () => {
      const rect = box.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) setSize(current => (current.width === rect.width && current.height === rect.height ? current : { width: rect.width, height: rect.height }));
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(box);
    return () => observer.disconnect();
  }, [box]);
  return size;
}
