import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useEffect, useRef, useState } from 'react';
import { afterEach, expect, it } from 'vitest';
import { Assistant, AssistantProvider, useAssistant, useAssistantRegistration, type Registration } from '..';

// VA3b·U4 (plan VA3b_views_by_hand, tasks 1 and 4; master_plan_settings.md §5 AS; book 08E VA-D18): the two kit fixes
// the Views page needs of the Assistant: a page that registers on every render and reads `useAssistant()` is not
// rendered without end, and Esc is left to a field and to a page that holds a layer of its own.

afterEach(cleanup);

const registration = (extra: Partial<Registration> = {}): Registration => ({
  contextLabel: 'Dimensions · Front', emptyText: 'Select a line to edit it.', unavailable: null, pending: [], selection: null,
  select: () => undefined, renderSubject: id => <b>{id}</b>, renderBody: () => <input aria-label="Distance" />, ...extra,
});

it('va3b_a_page_that_registers_inline_and_reads_the_assistant_renders_a_bounded_number_of_times', async () => {
  let renders = 0;
  function Page() {
    renders += 1;
    const { open } = useAssistant();
    // A new registration object (and new functions) on every render, as a page writes it inline.
    useAssistantRegistration('views', registration({ selection: 'line:1' }));
    return <p>{open ? 'card open' : 'card folded'}</p>;
  }
  render(<AssistantProvider><Page /><Assistant /></AssistantProvider>);
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(renders).toBeLessThan(6);

  // Opening the card is the one thing that renders the page again.
  const before = renders;
  fireEvent.click(screen.getByRole('button', { name: 'Assistant' }));
  expect(await screen.findByText('card open')).toBeInTheDocument();
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(renders - before).toBeLessThan(4);
});

/** A page with one item selected and a layer of its own (as an armed measurement): its Esc lets the layer go. */
function LayeredPage({ seen }: { seen: string[] }) {
  const [layer, setLayer] = useState(true);
  const current = useRef(layer);
  current.current = layer;
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || !current.current) return;
      seen.push('page');
      setLayer(false);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [seen]);
  useAssistantRegistration('views', registration({ selection: 'line:1', layer }));
  return <p>{layer ? 'armed' : 'idle'}</p>;
}

it('va3b_esc_goes_to_the_pages_layer_first_and_never_leaves_a_field', async () => {
  const seen: string[] = [];
  render(<AssistantProvider><LayeredPage seen={seen} /><Assistant /></AssistantProvider>);
  fireEvent.click(screen.getByRole('button', { name: 'Assistant' }));
  expect(await screen.findByRole('region', { name: 'Assistant' })).toBeInTheDocument();

  // The page holds a layer: the press reaches the page and the card stays open.
  fireEvent.keyDown(document.body, { key: 'Escape' });
  expect(seen).toEqual(['page']);
  expect(await screen.findByText('idle')).toBeInTheDocument();
  expect(screen.getByRole('region', { name: 'Assistant' })).toBeInTheDocument();

  // From a field of the card, Esc is the field's: the card stays open.
  fireEvent.keyDown(screen.getByRole('textbox', { name: 'Distance' }), { key: 'Escape' });
  expect(screen.getByRole('region', { name: 'Assistant' })).toBeInTheDocument();

  // Nothing above the card any more: Esc folds it.
  fireEvent.keyDown(document.body, { key: 'Escape' });
  expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
  expect(screen.getByRole('button', { name: 'Assistant' })).toBeInTheDocument();
});
