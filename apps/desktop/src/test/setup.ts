// jsdom lacks the pointer-capture and scroll calls Radix dropdowns make; harmless no-ops for every test.
if (typeof Element !== 'undefined') {
  Element.prototype.scrollIntoView ??= function scrollIntoView() {};
  Element.prototype.hasPointerCapture ??= () => false;
  Element.prototype.releasePointerCapture ??= () => undefined;
}

// CR22 (IA8 view cache): the window's memory of views lasts one app run; each test is a fresh run. Imported when the
// test ends, so the module is the one the test file loaded (with its own service mocks), never a fresh copy.
import { afterEach } from 'vitest';
afterEach(async () => {
  const { forgetViews } = await import('@/lib/instant/changes');
  forgetViews();
});
