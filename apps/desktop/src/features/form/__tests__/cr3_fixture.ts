import type { Photo } from '@/services/photos';

export const SESSION = 3;

/** A photo of the CR3 fixture: an adjusted preview at `/previews/<id>.jpg`. */
export function photo(id: number, classification: Photo['classification'], position: number | null, captured_at: number | null = null): Photo {
  return {
    id,
    session_id: SESSION,
    classification,
    position,
    captured_at,
    original_preview_path: null,
    adjusted_preview_path: `/previews/${id}.jpg`,
    thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: null,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
  };
}

/**
 * Fixture F (CR3 plan, shared with the Rust `form_labels` row): Main 10 (position 2), 11 (position 1); unreviewed 20
 * (captured 9), 21 (captured 5); Condition 30 (position 2), 31 (position 1); Deleted 40.
 * PN1 labels: 11 "1", 10 "2", 21 "3", 20 "4", 31 "C1", 30 "C2".
 */
export const FIXTURE_F: Photo[] = [
  photo(10, 'main', 2),
  photo(11, 'main', 1),
  photo(20, 'unreviewed', null, 9),
  photo(21, 'unreviewed', null, 5),
  photo(30, 'condition', 2),
  photo(31, 'condition', 1),
  photo(40, 'deleted', null),
];
