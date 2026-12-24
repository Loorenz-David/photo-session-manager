import { vi } from 'vitest';

// VA3b: the mocked service modules of the Views page's tests (a `vi.mock` factory imports this file, so it imports no
// service itself). `va3b_fixture.tsx` gives the mocks a small pretend Mac to answer from.

export function dimensionGuide() {
  return {
    dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
    dimensionGuideDimensionField: vi.fn(), dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(),
    dimensionGuideDimensionsReorder: vi.fn(), dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(),
    dimensionGuideViewsReorder: vi.fn(), dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineSumAdd: vi.fn(),
    dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(), dimensionGuideSetGet: vi.fn(), dimensionGuideSetLeaveOut: vi.fn(),
    dimensionGuideSetRestore: vi.fn(), dimensionGuideSetDimensionAdd: vi.fn(), dimensionGuideSetDimensionField: vi.fn(), dimensionGuideSetViewAdd: vi.fn(),
    dimensionGuideSetViewUpdate: vi.fn(), dimensionGuideSetLineAdd: vi.fn(), dimensionGuideSetLineSet: vi.fn(), dimensionGuideSetLineSumAdd: vi.fn(),
    dimensionGuideShots: vi.fn(),
    // DS2: each view's Drawn at, and its commands (the fixture answers `[]` unless a test installs `installDrawnAt`).
    dimensionGuideDrawnAt: vi.fn(), dimensionGuideViewDrawnAtSet: vi.fn(), dimensionGuideSetViewDrawnAtSet: vi.fn(),
  };
}

export function viewSetup() {
  return {
    viewExampleGet: vi.fn(), viewExampleSources: vi.fn(), viewExampleMake: vi.fn(), viewExampleUse: vi.fn(), viewExampleOutline: vi.fn(),
    viewLinesOnExample: vi.fn(), viewExampleRender: vi.fn(), viewDrafts: vi.fn(), viewDraftAdd: vi.fn(), viewDraftUpdate: vi.fn(),
    viewDraftRemove: vi.fn(), viewDraftConfirm: vi.fn(), viewLineMove: vi.fn(),
    viewAssistantStatus: vi.fn(), viewSetupAsk: vi.fn(), viewSetupAnswer: vi.fn(), viewSetupByHand: vi.fn(), viewSetupFix: vi.fn(),
    viewTryCandidates: vi.fn(), viewTryOn: vi.fn(),
    // CR40: the lines that cross on the example drawing (none unless a test says so).
    viewExampleCrossings: vi.fn(async () => []),
    onGuideExampleChanged: vi.fn(async () => () => undefined), onGuideDraftsChanged: vi.fn(async () => () => undefined),
  };
}
