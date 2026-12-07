import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import { templateRuleFields, templateRulesList } from '@/services/templateRules';
import { templateComparisonsList, type Comparison } from '@/services/templateComparisons';

// CR12·U5 — the crop previews together (corrections master plan §5 CP5a; book 10G §12 rule 6 amended): row CR12·C18.
// Mocks copy `cr11_compare.test.tsx`: Armchairs (id 8) with containers 1–3; card B (2) compared with the Dining chair's
// D3 "Corner" (example "/tmp/203.jpg").

vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/templateComparisons', () => ({
  templateComparisonsList: vi.fn(), templateComparisonSet: vi.fn(), templateComparisonRemove: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const presets = (zoom = 0, frame_position = { x: 50, y: 50 }) => ({ split: false, shape: null as string | null, zoom, frame_position });
const c = (id: number, name: string, final_no = id, shoot_no = final_no) => ({
  id, final_no, shoot_no, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const armchairs = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const D3 = { ...c(203, 'Corner', 3), presets: presets(30, { x: 0, y: 50 }) };
const chair = (): Template => ({ id: 9, item_type: 'Dining chair', containers: [c(201, 'Front', 1), c(202, 'Side', 2), D3] });
const compared = (container_id: number): Comparison => ({
  rule_id: null, container_id, other_template_id: 9, other_item_type: 'Dining chair', other_rule_id: null,
  other_set_name: 'Original', other_shot: D3,
});

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([
    { id: 8, item_type: 'Armchairs', container_count: 3 }, { id: 9, item_type: 'Dining chair', container_count: 3 },
  ]);
  vi.mocked(getTemplate).mockImplementation(async type => (type === 'Dining chair' ? chair() : armchairs()));
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockResolvedValue([]);
  vi.mocked(templateComparisonsList).mockResolvedValue([compared(2)]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

async function open() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId('template-card-1');
  await waitFor(() => expect(screen.getByTestId('template-card-2')).toHaveAttribute('data-comparing'));
}
const card = (id: number) => screen.getByTestId(`template-card-${id}`);
const resultSrcs = (root: Element) => Array.from(root.querySelectorAll('.preset-result')).map(r => r.querySelector('img')?.getAttribute('src'));

it('cr12_c18a_the_two_crop_previews_sit_together_under_the_two_pictures', async () => {
  await open();
  const results = within(card(2)).getAllByTestId('compare-results');
  expect(results).toHaveLength(1);
  const own = within(card(2)).getByTestId('compare-own');
  const other = within(card(2)).getByTestId('compare-other');
  expect(own.compareDocumentPosition(results[0]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(other.compareDocumentPosition(results[0]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(resultSrcs(results[0])).toEqual(['asset:/tmp/2.jpg', 'asset:/tmp/203.jpg']);
  expect(own.querySelector('.preset-result')).toBeNull();
  expect(other.querySelector('.preset-result')).toBeNull();
});

it('cr12_c18b_without_a_comparison_the_result_stays_in_the_picture_block', async () => {
  await open();
  const a = card(1);
  expect(within(a).queryByTestId('compare-results')).not.toBeInTheDocument();
  const result = a.querySelectorAll('.preset-result');
  expect(result).toHaveLength(1);
  expect(result[0].closest('.preset-preview')).not.toBeNull();
  expect(resultSrcs(a)).toEqual(['asset:/tmp/1.jpg']);
});

/** Every declaration of the rules whose selector list names exactly `selector`, in stylesheet order. */
function declarations(css: string, selector: string): Map<string, string> {
  const found = new Map<string, string>();
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const [, selectors, body] of withoutComments.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
    if (!selectors.split(',').map(s => s.trim()).includes(selector)) continue;
    for (const declaration of body.split(';')) {
      const [property, ...value] = declaration.split(':');
      if (property.trim()) found.set(property.trim(), value.join(':').trim());
    }
  }
  return found;
}

it('cr12_c18c_the_results_row_is_two_equal_touching_columns_and_the_other_column_has_no_border', async () => {
  // @ts-expect-error Node types are deliberately absent from the desktop UI tsconfig.
  const css: string = await import('node:fs/promises').then(fs => fs.readFile('src/styles/globals.css', 'utf8'));
  const results = declarations(css, '.template-compare-results');
  expect(results.get('gap')).toBe('0');
  expect(results.get('grid-template-columns')).toBe('1fr 1fr');
  expect(results.get('align-items')).toBe('stretch');
  const other = declarations(css, '.template-compare-other');
  expect(other.size).toBeGreaterThan(0);
  expect(other.has('padding-left')).toBe(false);
  expect(other.has('border-left')).toBe(false);
});
