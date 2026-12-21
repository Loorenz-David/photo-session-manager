// SC12 — the region beyond the photo's edge in the Mac's editor and in composed pictures (book `10L` §Owed 2, `10M`
// MC-SR13 §2–§4, `10D` MC-27): rows SC12·C2(a), C2(b) (the stage), C4(a) (the review state through Compose) and C6(a)
// (a composed picture). The harness registers the service mocks; it must be evaluated before this file's own imports.
import { compose, composition, FRAME, layoutStage, openWorkspace, photo, savedValues, stage, view } from './harness';
import { act, cleanup, fireEvent, render, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { setComposition, type Composition, type CompositionValues, type Rect } from '@/services/compositions';
import { ComposedPicture } from '../ComposedPicture';
import { validate } from '../geometry';
import { refit } from '../refit';

const FREE: Rect = { x: 0.2, y: 0.2, w: 0.5, h: 0.5 };
/** The stage's markup, with React's generated ids (`useId`, new on every render) made equal. */
const markup = () => stage()!.innerHTML.replace(/compose-(mask|grid)-[a-zA-Z0-9]+/g, 'compose-$1-id');
const bands = () => Array.from(document.querySelectorAll<HTMLElement>('.compose-image .outside-band'));

/** Compose opened on photo 1, whose composition is `over` (a free framing by default). */
async function editorOn(over: Partial<Composition>) {
  layoutStage();
  await openWorkspace([view([photo(1, 'main', { position: 1, composition: composition(1, { shape: 'free', rect: FREE, ...over }) }), photo(2, 'main', { position: 2 })])]);
  await compose();
}

describe('SC12·C2 the stage draws the region beyond the edge', () => {
  it('SC12·C2(a) allowance left 0.3, others 0: one band, on the left, 30 % of the picture wide, with the caption', async () => {
    await editorOn({ allowance: { left: 0.3, right: 0, top: 0, bottom: 0 } });
    const found = bands();
    expect(found.map(band => band.dataset.side)).toEqual(['left']);
    // The band is a child of the picture's box (`.compose-image`, the picture's size), beside its left edge.
    expect(found[0].parentElement).toBe(document.querySelector('.compose-image'));
    expect(found[0].style.width).toBe('30%');
    expect(found[0].style.right).toBe('100%');
    expect(found[0].style.height).toBe('100%');
    expect(found[0]).toHaveTextContent('Continued from the set');
    expect(document.querySelectorAll('.outside-caption')).toHaveLength(1);
    // The picture itself is unchanged: the one image of the photo.
    expect(document.querySelectorAll('.compose-image img')).toHaveLength(1);
  });

  it('SC12·C2(b) zero allowance: no band, and the stage markup equals today\'s (a composition with no allowance)', async () => {
    await editorOn({});
    const today = markup();
    expect(today).not.toContain('outside-band');
    cleanup();
    vi.restoreAllMocks();
    await editorOn({ allowance: { left: 0, right: 0, top: 0, bottom: 0 } });
    expect(bands()).toHaveLength(0);
    expect(markup()).toBe(today);
  });
});

describe('SC12·C4 a framing that lost its allowance', () => {
  it('SC12·C4(a) needs_review (frame) with the rect at −0.2 and allowance now 0: the review state with refit\'s proposal inside 0…1; Return sends one save with it', async () => {
    const stored: Rect = { x: -0.2, y: 0.2, w: 0.5, h: 0.5 };
    await editorOn({ rect: stored, state: 'needs_review', review_reason: 'frame' });
    expect(document.querySelector('.compose-review')).toHaveTextContent('Capture One changed this photo’s frame — check the framing and press Return');
    const values: CompositionValues = { kind: 'normal', shape: 'free', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: stored };
    const proposal = refit(values, { kind: 'reframe' }, FRAME).rect;
    expect(proposal).toEqual({ x: 0, y: 0.2, w: 0.5, h: 0.5 });
    expect(bands()).toHaveLength(0);
    expect(setComposition).not.toHaveBeenCalled();
    await act(async () => {
      fireEvent.keyDown(window, { key: 'Enter' });
    });
    expect(setComposition).toHaveBeenCalledTimes(1);
    expect(savedValues(0).rect).toEqual(proposal);
    expect(validate(savedValues(0), FRAME)).toBeNull();
    await waitFor(() => expect(stage()).toBeNull());
  });
});

describe('SC12·C6 a composed picture whose rect reaches outside', () => {
  it('SC12·C6(a) a rect at −0.2: the outside fifth of the tile is the neutral band, the picture\'s own left edge at 20 % of the tile', () => {
    const values: CompositionValues = { kind: 'normal', shape: 'free', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: { x: -0.2, y: 0, w: 1, h: 1 } };
    const { container } = render(<ComposedPicture values={values} frame={{ w: 1000, h: 800 }} className="tile-composed"><img alt="" src="/p.jpg" /></ComposedPicture>);
    const frame = container.querySelector<HTMLElement>('.composed-frame')!;
    expect(frame.style.left).toBe('20%');
    expect(frame.style.width).toBe('100%');
    const outside = Array.from(container.querySelectorAll<HTMLElement>('.composed-outside'));
    expect(outside.map(band => band.dataset.side)).toEqual(['left']);
    // Beside the frame's left edge, a fifth of the frame (here the tile's width) wide: the tile's 0…20 %.
    expect(outside[0].parentElement).toBe(frame);
    expect(outside[0].style.right).toBe('100%');
    expect(outside[0].style.width).toBe('20%');
    expect(outside[0].style.height).toBe('100%');
  });
});
