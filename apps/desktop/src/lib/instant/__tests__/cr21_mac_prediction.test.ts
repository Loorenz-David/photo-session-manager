/**
 * CR21·U2 — the Mac's prediction against the Mac's services (`plans/CR21_instant_standard.md` row CR21·C8(a);
 * `master_plan_corrections.md` §5 IA6). Every case of `features/workspace/__tests__/fixtures/mac_prediction_cases.json`
 * (recorded from Rust by `cr21_mac_prediction_cases.rs`) is predicted by `predictWorkspace`; the fields the prediction
 * owns must equal the case's `after`: each photo's classification and position, each template photo's slot,
 * `next_shot`; or the refusal code. CR22·C2 (`plans/CR22_instant_everywhere.md`): 18 cases; a framing case also owns
 * each photo's composition values and revision.
 */
import { describe, expect, it } from 'vitest';
import cases from '@/features/workspace/__tests__/fixtures/mac_prediction_cases.json';
import { predictWorkspace, type WorkspaceAction, type WorkspacePhoto, type WorkspaceShown } from '@/features/workspace/instantWorkspace';

type Case = { name: string; before: WorkspaceShown; action: WorkspaceAction; after: WorkspaceShown | { refused: string } };

/** A photo's composition as a framing case owns it (values and revision). */
const framing = (c: WorkspacePhoto['composition']) => c && ({ kind: c.kind, shape: c.shape, orientation: c.orientation, quarter_turns: c.quarter_turns, flip: c.flip, straighten: c.straighten, rect: c.rect, revision: c.revision });

/** The fields the prediction owns, keyed by photo id (the Mac lists photos in its own order). */
function owned(shown: WorkspaceShown) {
  return {
    photos: Object.fromEntries(shown.view.photos.map(photo => [photo.id, { classification: photo.classification, position: photo.position, ...(photo.composition ? { composition: framing(photo.composition) } : {}) }])),
    slots: Object.fromEntries((shown.template?.photos ?? []).map(entry => [entry.photo_id, entry.slot])),
    next_shot: shown.template?.next_shot ?? null,
  };
}

describe('CR21·C8 the Mac predicts what its services answer', () => {
  it('cr21_c8a_every_mac_case_is_predicted', () => {
    const all = cases as unknown as Case[];
    expect(all).toHaveLength(18);
    for (const entry of all) {
      const predicted = predictWorkspace(entry.before, entry.action);
      if ('refused' in entry.after) {
        expect(predicted, entry.name).toEqual({ refused: entry.after.refused });
        continue;
      }
      expect('view' in predicted, entry.name).toBe(true);
      if (!('view' in predicted)) continue;
      expect(owned(predicted.view), entry.name).toEqual(owned(entry.after));
    }
  });
});
