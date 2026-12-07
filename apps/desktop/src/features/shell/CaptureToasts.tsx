import { useEffect } from 'react';
import { toast } from 'sonner';
import { onCaptureNotTaken } from '@/services/events';

export const NOT_TAKEN_TEXT = 'The camera did not take the picture';
export const NOT_TAKEN_TOAST_ID = 'capture-not-taken';

/**
 * CR19 AX1: a capture the camera did not take (the phone's or the Mac's) raises one error toast "The camera did not
 * take the picture"; repeated reports refresh the same toast. The current shot did not move.
 */
export function CaptureToasts() {
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    // Through a promise so a test that mocks the events module without this listener keeps rendering.
    Promise.resolve()
      .then(() => onCaptureNotTaken(() => { if (alive) toast.error(NOT_TAKEN_TEXT, { id: NOT_TAKEN_TOAST_ID }); }))
      .then(stop => { if (alive) off = stop; else stop(); })
      .catch(() => undefined);
    return () => {
      alive = false;
      off?.();
    };
  }, []);
  return null;
}
