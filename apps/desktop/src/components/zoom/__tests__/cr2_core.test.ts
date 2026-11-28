import { expect, it } from 'vitest';
import { FIT, wheelAction, zoomAround } from '../zoom';

const box = { width: 400, height: 300 };
const at2 = { scale: 2, x: 0, y: 0 };
it('cr2_c2a_ctrl_wheel_zooms', () => expect(wheelAction({ dx: 0, dy: -50, ctrlKey: true }, FIT, false, box)).toEqual({ kind: 'zoom', factor: Math.exp(0.5) }));
it('cr2_c2b_command_wheel_zooms', () => expect(wheelAction({ dx: 0, dy: -50, metaKey: true }, FIT, false, box)).toEqual({ kind: 'zoom', factor: Math.exp(0.5) }));
it('cr2_c2c_plain_wheel_pans', () => expect(wheelAction({ dx: 30, dy: 40 }, at2, false, box)).toEqual({ kind: 'pan', view: { scale: 2, x: -30, y: -40 } }));
it('cr2_c2d_pan_stays_inside', () => expect(wheelAction({ dx: 30, dy: 0 }, { scale: 2, x: -190, y: 0 }, false, box)).toEqual({ kind: 'pan', view: { scale: 2, x: -200, y: 0 } }));
it('cr2_c2e_plain_wheel_at_fit_passes', () => expect(wheelAction({ dx: 0, dy: 40 }, FIT, false, box)).toEqual({ kind: 'pass' }));
it('cr2_c2f_gesture_swallows_wheel', () => expect(wheelAction({ dx: 0, dy: -50, ctrlKey: true }, FIT, true, box)).toEqual({ kind: 'swallow' }));
it('cr2_c2g_near_fit_snaps_to_fit', () => expect(zoomAround({ scale: 2, x: 10, y: 0 }, 1.0005, { x: 0, y: 0 }, box)).toEqual(FIT));
