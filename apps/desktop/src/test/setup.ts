// jsdom lacks the pointer-capture and scroll calls Radix dropdowns make; harmless no-ops for every test.
if (typeof Element !== 'undefined') {
  Element.prototype.scrollIntoView ??= function scrollIntoView() {};
  Element.prototype.hasPointerCapture ??= () => false;
  Element.prototype.releasePointerCapture ??= () => undefined;
}

// CR22 (IA8 view cache), CR29 (QC1): the window's kept answers (its query client) last one app run; each test is a fresh
// run (`forgetViews()` replaces the client and ends its event bridge). Imported when the
// test ends, so the module is the one the test file loaded (with its own service mocks), never a fresh copy.
import { afterEach } from 'vitest';
// CR30: the window's client tells its screens of a change in a microtask in tests (TanStack's default is the next task,
// `setTimeout(0)`): an answer or a message's write shows within the same `act` as a direct state update did.
import { notifyManager } from '@tanstack/react-query';
notifyManager.setScheduler(queueMicrotask);
afterEach(async () => {
  const { forgetViews } = await import('@/lib/instant/changes');
  forgetViews();
  // CR22: the lanes a view keeps beyond its life (the item's form lane) belong to that run too.
  const { forgetLanes } = await import('@/lib/instant/lane');
  forgetLanes();
  // IC4 (DS1, DS3): the drawings' reads in flight and their preloads last one app run too (the drawings are the client's).
  const { forgetIllustrations } = await import('@/features/workspace/illustrationsCache');
  forgetIllustrations();
});
