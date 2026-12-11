import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { Assistant, AssistantProvider, useAssistantRegistration, type AssistantItem, type Registration } from '@/components/settings-kit';

afterEach(() => { cleanup(); });

const OFFLINE = "Assistant is off · you're offline. Everything still works by hand.";
const EMPTY_TEXT = 'Select a line to edit it. To add one, use + Add line, or just draw on the example.';

/** A page that registers what the test gives it. */
function TestPage({ name, select, pending = [], selection = null, unavailable = null }: {
  name: string;
  select: (id: string) => void;
  pending?: AssistantItem[];
  selection?: string | null;
  unavailable?: string | null;
}) {
  const registration: Registration = {
    contextLabel: `Dimensions · ${name}`,
    emptyText: EMPTY_TEXT,
    unavailable,
    pending,
    selection,
    select,
    renderSubject: id => <span>{`${name} subject ${id}`}</span>,
    renderBody: id => <p>{`${name} body ${id ?? 'none'}`}</p>,
  };
  useAssistantRegistration(name, registration);
  return <p>{`page ${name}`}</p>;
}

const P1_PENDING: AssistantItem[] = [{ id: '1', name: 'Leg gap', state: 'question', at: 1 }];
const P2_PENDING: AssistantItem[] = [{ id: '2', name: 'Width', state: 'proposed', at: 2 }, { id: '3', name: 'Depth', state: 'unplaced', at: 0 }];

type P2 = { pending?: AssistantItem[]; selection?: string | null; unavailable?: string | null };

function tree(calls: { p1: (id: string) => void; p2: (id: string) => void }, show: { p1?: boolean; p2?: boolean }, p2: P2 = {}) {
  return <AssistantProvider>
    {show.p1 !== false && <TestPage name="P1" select={calls.p1} pending={P1_PENDING} />}
    {show.p2 !== false && <TestPage name="P2" select={calls.p2} pending={p2.pending ?? P2_PENDING} selection={p2.selection ?? null} unavailable={p2.unavailable ?? null} />}
    <Assistant />
  </AssistantProvider>;
}
function setup(p2: P2 = {}) {
  const calls = { p1: vi.fn(), p2: vi.fn() };
  const shown = render(tree(calls, {}, p2));
  return { calls, change: (show: { p1?: boolean; p2?: boolean }, next: P2 = {}) => shown.rerender(tree(calls, show, next)) };
}

function circle() { return screen.getByRole('button', { name: 'Assistant' }); }
function card() { return screen.queryByRole('region', { name: 'Assistant' }); }
function pill() { return screen.getByRole('button', { name: /needs your answer|has a proposal|can't tell what it is/ }); }

it('va1_c15a_no_registration_no_assistant', () => {
  render(<AssistantProvider><p>page</p><Assistant /></AssistantProvider>);
  expect(screen.queryByLabelText('Assistant')).toBeNull();
  expect(screen.queryByText(/Assistant/)).toBeNull();
  expect(screen.queryAllByRole('button')).toEqual([]);
});

it('va1_c15b_mounted_once_for_two_pages', () => {
  setup();
  expect(screen.getByText('page P1')).toBeInTheDocument();
  expect(screen.getByText('page P2')).toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: 'Assistant' })).toHaveLength(1);
});

it('va1_c16a_badge_and_pill', () => {
  setup();
  expect(within(circle()).getByText('3')).toBeInTheDocument();
  expect(pill()).toHaveTextContent('Width');
  expect(pill()).toHaveTextContent('has a proposal');
  expect(pill()).not.toHaveTextContent('Leg gap');
  expect(card()).toBeNull();
});

it('va1_c16b_the_pill_selects_on_its_page', () => {
  const { calls } = setup();
  fireEvent.click(pill());
  expect(card()).not.toBeNull();
  expect(calls.p2.mock.calls).toEqual([['2']]);
  expect(calls.p1).not.toHaveBeenCalled();
});

it('va1_c16c_never_forced_open', () => {
  const { change } = setup();
  change({}, { pending: [...P2_PENDING, { id: '4', name: 'Height', state: 'question', at: 5 }] });
  expect(card()).toBeNull();
  expect(within(circle()).getByText('4')).toBeInTheDocument();
});

it('va1_c16d_opens_on_selection_and_folds', () => {
  const { change } = setup();
  expect(card()).toBeNull();
  change({}, { selection: '2' });
  const open = card()!;
  expect(open).not.toBeNull();
  expect(within(open).getByText('✦ Assistant')).toBeInTheDocument();
  expect(within(open).getByText('Dimensions · P2')).toBeInTheDocument();
  expect(within(open).getByText('P2 subject 2')).toBeInTheDocument();
  expect(within(open).getByText('P2 body 2')).toBeInTheDocument();
  expect(within(open).queryByText(EMPTY_TEXT)).toBeNull();
  const minimise = within(open).getByRole('button', { name: 'Minimise' });
  expect(minimise.textContent).toBe('–');
  fireEvent.click(minimise);
  expect(card()).toBeNull();
  expect(circle()).toBeInTheDocument();
  change({}, { selection: '2' });
  expect(card()).toBeNull();
});

it('va1_c16e_unavailable_and_nothing_selected', () => {
  const available = setup();
  expect(circle()).not.toHaveAttribute('data-unavailable');
  available.change({}, { unavailable: OFFLINE });
  expect(circle()).toHaveAttribute('data-unavailable', 'true');
  fireEvent.click(circle());
  const open = card()!;
  expect(within(open).getByText(OFFLINE)).toBeInTheDocument();
  expect(within(open).queryByText(EMPTY_TEXT)).toBeNull();
  expect(within(open).getByText('P2 body none')).toBeInTheDocument();
  fireEvent.click(within(open).getByRole('button', { name: 'Minimise' }));
  available.change({}, { unavailable: null });
  fireEvent.click(circle());
  expect(within(card()!).getByText(EMPTY_TEXT)).toBeInTheDocument();
});

it('va1_c17a_a_page_that_leaves_unregisters', () => {
  const { change } = setup();
  expect(within(circle()).getByText('3')).toBeInTheDocument();
  change({ p2: false });
  expect(within(circle()).getByText('1')).toBeInTheDocument();
  expect(pill()).toHaveTextContent('Leg gap');
  expect(pill()).toHaveTextContent('needs your answer');
  change({ p1: false, p2: false });
  expect(screen.queryByLabelText('Assistant')).toBeNull();
  expect(screen.queryByText(/Assistant/)).toBeNull();
});
