import { createContext, useContext, type ReactNode } from 'react';
import type { Photo } from '@/services/photos';

const FormPhotosContext = createContext<Photo[]>([]);

/** PM5: the form's photos, for every text in the form that mentions a photo (`MentionText`, `PhotoChip`). */
export function FormPhotosProvider({ photos, children }: { photos: Photo[]; children: ReactNode }) {
  return <FormPhotosContext.Provider value={photos}>{children}</FormPhotosContext.Provider>;
}

/** The form's photos (none outside a form). */
export function useFormPhotos(): Photo[] {
  return useContext(FormPhotosContext);
}
