import type { Level2, NavItem } from '@/components/settings-kit';
import type { SettingsSection } from './SettingsNav';

/** Settings' categories, in the order the drawer lists them (SH.2). */
export const CATEGORIES: { id: SettingsSection; label: string }[] = [
  { id: 'capture-one', label: 'Capture One' },
  { id: 'camera', label: 'Camera' },
  { id: 'phone', label: 'Phone' },
  { id: 'export-and-previews', label: 'Export and previews' },
  { id: 'shopify', label: 'Shopify' },
  { id: 'pricing', label: 'Pricing' },
  { id: 'manager', label: 'Manager' },
  { id: 'storage', label: 'Storage' },
  { id: 'research', label: 'Research' },
  { id: 'writer', label: 'Writer' },
  { id: 'ai-spending', label: 'AI spending' },
  { id: 'shooting-templates', label: 'Shooting templates' },
  // NE11 (book 10K §Design 4): Settings › Looks, directly after the templates that pick a look.
  { id: 'looks', label: 'Looks' },
  // SC8 (book 10L §Design): Settings › Studio set, directly after Looks.
  { id: 'studio-set', label: 'Studio set' },
  { id: 'dimensions', label: 'Dimensions' },
  // MT2 (book 10I MC-MT5): the measuring tape, after Dimensions.
  { id: 'tape', label: 'Tape' },
  { id: 'illustrator', label: 'Illustrator' },
];

/** The categories listed only when research is set up. */
const NEEDS_RESEARCH: SettingsSection[] = ['research', 'writer', 'ai-spending', 'illustrator'];

/** The drawer's Level 1 rows. */
export function levelOne(showResearch: boolean): NavItem[] {
  return CATEGORIES.filter(category => showResearch || !NEEDS_RESEARCH.includes(category.id));
}

/** What a category's Level 2 is built from: Dimensions' config comes from `useDimensionsNav` (its reads are hooks). */
export type LevelTwoContext = { dimensions: Level2 };

/** A category's Level 2 (its sub-pages), or null for a category that is one page and renders its old page in the slot
 *  (VA-D2). Dimensions is the first with one (VA2: Measurements and the Views group). */
export function levelTwo(category: SettingsSection, context: LevelTwoContext): Level2 | null {
  return category === 'dimensions' ? context.dimensions : null;
}
