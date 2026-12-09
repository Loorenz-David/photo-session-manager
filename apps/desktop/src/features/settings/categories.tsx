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
  { id: 'storage', label: 'Storage' },
  { id: 'research', label: 'Research' },
  { id: 'writer', label: 'Writer' },
  { id: 'ai-spending', label: 'AI spending' },
  { id: 'shooting-templates', label: 'Shooting templates' },
  { id: 'dimensions', label: 'Dimensions' },
  { id: 'illustrator', label: 'Illustrator' },
];

/** The categories listed only when research is set up. */
const NEEDS_RESEARCH: SettingsSection[] = ['research', 'writer', 'ai-spending', 'illustrator'];

/** The drawer's Level 1 rows. */
export function levelOne(showResearch: boolean): NavItem[] {
  return CATEGORIES.filter(category => showResearch || !NEEDS_RESEARCH.includes(category.id));
}

/** What a category's Level 2 is built from. */
export type LevelTwoContext = { onBack: () => void };

/** A category's Level 2 (its sub-pages), or null for a category that is one page. No category has one yet: each
 *  renders its old page in the slot (VA-D2); Dimensions gets the first. */
export function levelTwo(_category: SettingsSection, _context: LevelTwoContext): Level2 | null {
  return null;
}
