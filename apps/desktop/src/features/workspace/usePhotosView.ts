import { useCallback, useState } from 'react';

/** PV5: the `localStorage` key of the photo panel's view (`'page'` while the page view is on; absent = normal). */
export const PHOTOS_VIEW_KEY = 'photos.view';

export type PhotosView = 'normal' | 'page';

function read(): PhotosView {
  try {
    return window.localStorage.getItem(PHOTOS_VIEW_KEY) === 'page' ? 'page' : 'normal';
  } catch {
    return 'normal';
  }
}

function write(view: PhotosView) {
  try {
    if (view === 'page') window.localStorage.setItem(PHOTOS_VIEW_KEY, 'page');
    else window.localStorage.removeItem(PHOTOS_VIEW_KEY);
  } catch {
    // Without storage the choice holds for this run only (PV5).
  }
}

/**
 * The photo panel's view (PV5, book 06 §Page view): read once at the workspace's mount, so the choice holds across
 * sessions and restarts; every access is inside `try`.
 */
export function usePhotosView(): { view: PhotosView; toggle: () => void } {
  const [view, setView] = useState<PhotosView>(read);
  const toggle = useCallback(() => {
    setView(current => {
      const next: PhotosView = current === 'page' ? 'normal' : 'page';
      write(next);
      return next;
    });
  }, []);
  return { view, toggle };
}
