// SC9·C6(a)–(d) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10L` SR17 (N14), `10M` MC-SR7 §1, §5, MC-SR11 §1):
// Take / Retake wide plate in the session's ⋯ menu for a native session only; while armed the workspace reads "Next shot
// is the wide plate…" with Cancel, and the line goes when the arm ends; the template shots carry no plate row, text or
// button. The photos, develop and studio services are mocked; the screens read through `lib/query`.
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { DndContext } from '@dnd-kit/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DevelopView } from '@/services/develop';
import type { StudioView } from '@/services/studio';
import type { Photo } from '@/services/photos';
import type { TemplateView } from '@/services/templates';

const studio = vi.hoisted(() => ({ changed: [] as (() => void)[] }));

vi.mock('@/services/photos', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/photos')>()), getSessionView: vi.fn() }));
vi.mock('@/services/develop', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/develop')>()), developGet: vi.fn() }));
vi.mock('@/services/studio', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/studio')>()),
  studioGet: vi.fn(),
  plateArm: vi.fn(),
  plateArmCancel: vi.fn(),
  cleanupGet: vi.fn(async () => { throw new Error('no clean-up'); }),
  onStudioChanged: vi.fn(async (handler: () => void) => { studio.changed.push(handler); return () => undefined; }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  sessionFilesMisplaced: vi.fn(async () => 0),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { developGet } from '@/services/develop';
import { getSessionView } from '@/services/photos';
import { plateArm, plateArmCancel, studioGet } from '@/services/studio';
import { SessionActionsMenu } from '@/features/sessions/DeleteSession';
import { WidePlateLine } from '../WidePlateLine';
import { PhotoPanel } from '../PhotoPanel';

const SESSION = 12;

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.pointerType = init.pointerType ?? 'mouse';
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

const develop = (id: number, source: 'native' | 'capture_one'): DevelopView => ({
  photo_id: id, source, native_preview: null, capture_one_preview: null, render12: null, stale: false, by_hand: false,
  pin_state: 'following', controls: { global: {}, subject: {}, background: {} },
} as DevelopView);

function studioView(plate: 'missing' | 'present', armedIn: number | null): StudioView {
  return {
    set: { id: 1, name: 'Studio', active: true, methods: ['surround'], set_region: null, reference_white: [0.9, 0.9, 0.9], even_background: false },
    sets: [], wide_plate: { state: plate, taken_at: plate === 'present' ? 1_000 : null, preview_path: null },
    armed: armedIn !== null, armed_session_id: armedIn, roller_kinds: [], contact_shadow: null,
  };
}

/** A session whose two photos develop with `source`. */
function session(source: 'native' | 'capture_one') {
  vi.mocked(getSessionView).mockResolvedValue({ session: { id: SESSION }, item: null, photos: [{ id: 1 }, { id: 2 }], rev: 1 } as never);
  vi.mocked(developGet).mockImplementation(async id => develop(id, source));
}

beforeEach(() => { studio.changed.length = 0; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

function openMenu() {
  fireEvent.pointerDown(screen.getByRole('button', { name: 'Session actions' }), { button: 0 });
}

describe('SC9·C6(a) the entry in the session menu', () => {
  it('sc9_c6a_a_native_session_without_a_wide_plate_offers_take_wide_plate', async () => {
    session('native');
    vi.mocked(studioGet).mockResolvedValue(studioView('missing', null));
    render(<SessionActionsMenu sessionId={SESSION} onDeleted={() => undefined} />);
    openMenu();
    expect(await screen.findByRole('menuitem', { name: 'Take wide plate' })).toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: 'Retake wide plate' })).toBeNull();
  });

  it('sc9_c6a_a_native_session_whose_set_has_one_offers_retake_wide_plate', async () => {
    session('native');
    vi.mocked(studioGet).mockResolvedValue(studioView('present', null));
    render(<SessionActionsMenu sessionId={SESSION} onDeleted={() => undefined} />);
    openMenu();
    expect(await screen.findByRole('menuitem', { name: 'Retake wide plate' })).toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: 'Take wide plate' })).toBeNull();
  });

  it('sc9_c6a_a_capture_one_session_has_no_wide_plate_entry', async () => {
    session('capture_one');
    vi.mocked(studioGet).mockResolvedValue(studioView('present', null));
    render(<SessionActionsMenu sessionId={SESSION} onDeleted={() => undefined} />);
    openMenu();
    await screen.findByRole('menuitem', { name: 'Delete session…' });
    await waitFor(() => expect(developGet).toHaveBeenCalledTimes(2));
    await act(async () => { await Promise.resolve(); });
    expect(screen.queryByRole('menuitem', { name: /wide plate/ })).toBeNull();
  });
});

describe('SC9·C6(b), C6(d) arming, the line and the end of the arm', () => {
  it('sc9_c6b_the_entry_arms_once_the_line_shows_and_cancel_cancels_once', async () => {
    session('native');
    vi.mocked(studioGet).mockResolvedValue(studioView('missing', null));
    vi.mocked(plateArm).mockImplementation(async () => {
      vi.mocked(studioGet).mockResolvedValue(studioView('missing', SESSION));
      return studioView('missing', SESSION);
    });
    vi.mocked(plateArmCancel).mockImplementation(async () => {
      vi.mocked(studioGet).mockResolvedValue(studioView('missing', null));
      return studioView('missing', null);
    });
    render(<><SessionActionsMenu sessionId={SESSION} onDeleted={() => undefined} /><WidePlateLine sessionId={SESSION} /></>);
    expect(screen.queryByText('Next shot is the wide plate…')).toBeNull();
    openMenu();
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Take wide plate' }));
    await waitFor(() => expect(plateArm).toHaveBeenCalledTimes(1));
    expect(plateArm).toHaveBeenCalledWith(SESSION);
    const line = await screen.findByRole('status');
    expect(line).toHaveTextContent('Next shot is the wide plate…');
    fireEvent.click(within(line).getByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(plateArmCancel).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(screen.queryByText('Next shot is the wide plate…')).toBeNull());
  });

  it('sc9_c6b_an_arm_of_another_session_shows_no_line_here', async () => {
    vi.mocked(studioGet).mockResolvedValue(studioView('missing', 99));
    render(<WidePlateLine sessionId={SESSION} />);
    await waitFor(() => expect(studioGet).toHaveBeenCalled());
    await act(async () => { await Promise.resolve(); });
    expect(screen.queryByText('Next shot is the wide plate…')).toBeNull();
  });

  it('sc9_c6d_the_arm_ends_with_a_new_wide_plate_the_line_goes_and_the_menu_reads_retake', async () => {
    session('native');
    vi.mocked(studioGet).mockResolvedValue(studioView('missing', SESSION));
    render(<><SessionActionsMenu sessionId={SESSION} onDeleted={() => undefined} /><WidePlateLine sessionId={SESSION} /></>);
    expect(await screen.findByText('Next shot is the wide plate…')).toBeInTheDocument();
    // The exposure became the set's wide plate: the studio announces the change.
    vi.mocked(studioGet).mockResolvedValue(studioView('present', null));
    await waitFor(() => expect(studio.changed.length).toBeGreaterThan(0));
    act(() => studio.changed.forEach(handler => handler()));
    await waitFor(() => expect(screen.queryByText('Next shot is the wide plate…')).toBeNull());
    openMenu();
    expect(await screen.findByRole('menuitem', { name: 'Retake wide plate' })).toBeInTheDocument();
  });
});

describe('SC9·C6(c) no plate on the template shots', () => {
  const container = (id: number, n: number, name: string) => ({
    id, final_no: n, shoot_no: n, example_file: null, example_path: null,
    presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name, description: null,
  });
  const template: TemplateView = {
    rev: 0, templated: true, template_id: 8, containers: [container(101, 1, 'Front'), container(102, 2, 'Side'), container(103, 3, 'Back')],
    photos: [{ photo_id: 1, slot: 1, differs: false }], differs: 0, can_shift_back: false, next_shot: 2, rule_name: null, item_type: 'Chair', incoming: [],
  } as unknown as TemplateView;
  const photo = { id: 1, session_id: SESSION, classification: 'main', position: 1, captured_at: 1, original_preview_path: null, adjusted_preview_path: '/p/1.jpg',
    thumbnail_path: '/p/1-thumb.jpg', composition: { photo_id: 1, kind: 'normal', shape: 'original', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: 'preview', origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null } as Photo;

  for (const [label, plate, armedIn] of [['missing', 'missing', null], ['present', 'present', null], ['armed', 'missing', SESSION]] as const) {
    it(`sc9_c6c_wide_plate_${label}_no_plate_row_text_or_button_on_any_shot`, async () => {
      session('native');
      vi.mocked(studioGet).mockResolvedValue(studioView(plate, armedIn));
      render(<DndContext><PhotoPanel photos={[photo]} templateView={template} sessionId={SESSION} onFold={() => undefined} onImport={async () => undefined}
        sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} /></DndContext>);
      const grid = document.querySelector<HTMLElement>('.container-grid')!;
      expect(grid.querySelectorAll('[data-container]')).toHaveLength(2);
      await waitFor(() => expect(studioGet).toHaveBeenCalled());
      if (armedIn !== null) await screen.findByText('Next shot is the wide plate…');
      expect(grid.textContent).not.toMatch(/plate/i);
      expect(within(grid).queryAllByRole('button').filter(button => /plate/i.test(button.textContent ?? '') || /plate/i.test(button.getAttribute('aria-label') ?? ''))).toHaveLength(0);
      expect(grid.querySelector('[class*="plate"]')).toBeNull();
    });
  }
});
