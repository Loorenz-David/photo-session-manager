import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { ZoomablePhoto } from '../ZoomablePhoto';
import { FIT, zoomAround } from '../zoom';

afterEach(cleanup);
function one(onSearch?: () => void) {
  render(<ZoomablePhoto photoKey="a" onSearch={onSearch}><img alt="A" /></ZoomablePhoto>);
  const element = screen.getByTestId('zoomable-photo');
  vi.spyOn(element, 'getBoundingClientRect').mockReturnValue({ left: 0, top: 0, width: 400, height: 300 } as DOMRect);
  return element;
}
function wheel(element: Element, input: WheelEventInit) {
  const event = new WheelEvent('wheel', { bubbles: true, cancelable: true, ...input });
  fireEvent(element, event);
  return event;
}
function gesture(element: Element, name: string, scale = 1) {
  const event = new Event(name, { bubbles: true, cancelable: true });
  Object.assign(event, { scale, clientX: 200, clientY: 150 });
  fireEvent(element, event);
}
it('cr2_c3a_ctrl_wheel_zooms_around_pointer', () => {
  const element = one();
  const event = wheel(element, { deltaY: -100, ctrlKey: true, clientX: 300, clientY: 150 });
  const expected = zoomAround(FIT, Math.exp(1), { x: 100, y: 0 }, { width: 400, height: 300 });
  expect(element).toHaveAttribute('data-zoom', '2.72');
  expect(element).toHaveAttribute('data-view', `${expected.scale.toFixed(2)},${expected.x.toFixed(2)},${expected.y.toFixed(2)}`);
  expect(event.defaultPrevented).toBe(true);
});
it('cr2_c3b_plain_wheel_moves_zoomed_photo', () => {
  const element = one();
  wheel(element, { deltaY: -Math.log(2) / 0.01, ctrlKey: true, clientX: 200, clientY: 150 });
  const event = wheel(element, { deltaX: 30, deltaY: 40 });
  expect(element).toHaveAttribute('data-view', '2.00,-30.00,-40.00');
  expect(event.defaultPrevented).toBe(true);
});
it('cr2_c3c_plain_wheel_at_fit_scrolls_parent', () => {
  const element = one();
  const event = wheel(element, { deltaY: 40 });
  expect(element).toHaveAttribute('data-view', '1.00,0.00,0.00');
  expect(event.defaultPrevented).toBe(false);
});
it('cr2_c3d_gesture_wins_over_wheel', () => {
  const element = one();
  gesture(element, 'gesturestart');
  gesture(element, 'gesturechange', 2);
  expect(element).toHaveAttribute('data-zoom', '2.00');
  wheel(element, { deltaY: -100, ctrlKey: true });
  expect(element).toHaveAttribute('data-zoom', '2.00');
  gesture(element, 'gestureend');
  wheel(element, { deltaY: -100, ctrlKey: true, clientX: 200, clientY: 150 });
  expect(Number(element.getAttribute('data-zoom'))).toBeGreaterThan(2);
});
it('cr2_c3e_only_the_photo_under_the_pointer_zooms', () => {
  render(<><ZoomablePhoto photoKey="a"><img alt="A" /></ZoomablePhoto><ZoomablePhoto photoKey="b"><img alt="B" /></ZoomablePhoto></>);
  const [first, second] = screen.getAllByTestId('zoomable-photo');
  wheel(first, { deltaY: -100, ctrlKey: true });
  expect(Number(first.getAttribute('data-zoom'))).toBeGreaterThan(1);
  expect(second).toHaveAttribute('data-zoom', '1.00');
});
it('cr2_c3f_search_button_is_optional', () => {
  const element = one();
  expect(screen.queryByRole('button', { name: 'Search this photo' })).toBeNull();
  cleanup();
  const onSearch = vi.fn();
  render(<ZoomablePhoto photoKey="b" onSearch={onSearch}><img alt="B" /></ZoomablePhoto>);
  fireEvent.click(screen.getByRole('button', { name: 'Search this photo' }));
  expect(onSearch).toHaveBeenCalledOnce();
  expect(element.isConnected).toBe(false);
});
