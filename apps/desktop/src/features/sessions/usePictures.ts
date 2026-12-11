import { useCallback, useMemo } from 'react';
import { skipToken } from '@tanstack/react-query';
import { useWindowQuery } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';

export type Pictures = {
  /** The cover kept on this Mac for a session since the list was answered (`picture_ready` kind `cover`). */
  cover: (sessionId: number) => string | undefined;
  /** The picture kept on this Mac for a shop search result (`picture_ready` kind `search`). */
  search: (externalId: string) => string | undefined;
};

const NO_COVERS: ReadonlyMap<number, string> = new Map();
const NO_SEARCHES: ReadonlyMap<string, string> = new Map();

/**
 * H2 (MC-H1.3, MC-H2.5): the pictures that arrived after an answer was shown, by session id and by shop product id; a
 * picture updates its row without asking the list again. CR29 (KS3, QC3): the maps are keys of the window's client
 * (`qk.covers`, `qk.searchPictures`), written by the window's bridge on `picture_ready`, mounted or not.
 */
export function usePictures(): Pictures {
  const covers = useWindowQuery<ReadonlyMap<number, string>>({ queryKey: qk.covers(), queryFn: skipToken }).data ?? NO_COVERS;
  const searches = useWindowQuery<ReadonlyMap<string, string>>({ queryKey: qk.searchPictures(), queryFn: skipToken }).data ?? NO_SEARCHES;
  const cover = useCallback((sessionId: number) => covers.get(sessionId), [covers]);
  const search = useCallback((externalId: string) => searches.get(externalId), [searches]);
  return useMemo(() => ({ cover, search }), [cover, search]);
}
