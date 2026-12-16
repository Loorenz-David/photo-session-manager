import type { ReactNode } from 'react';
import { vi } from 'vitest';
import type { AttributeValue, Definition, FormField } from '@/services/attributes';
import type { Photo } from '@/services/photos';
import { AiPopover } from '@/features/form/AiPopover';
import { AiReviewTab } from '@/features/form/AiReviewTab';
import { FormPhotosProvider } from '@/features/form/FormPhotos';
import { FIXTURE_F } from './cr3_fixture';

export const SESSION = 3;

/** Renders `children` inside the form's photos (fixture F unless given). */
export function inForm(children: ReactNode, photos: Photo[] = FIXTURE_F) {
  return <FormPhotosProvider photos={photos}>{children}</FormPhotosProvider>;
}

export function suggestion(extra: Partial<AttributeValue> = {}): AttributeValue {
  return { item_id: 7, key: 'custom.extensions', value: '"2"', valid: true, provenance: 'ai', ai_confidence: 'medium', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true, ...extra };
}

export function popover(value: AttributeValue) {
  return inForm(<AiPopover sessionId={SESSION} label="Extension quantity" value={value} onLooksRight={async () => undefined} onClear={async () => undefined} onSeeResearch={() => undefined} />);
}

const definition: Definition = { integration: 'shopify', key: 'custom.extensions', label: 'Extension quantity', core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true };

export function reviewTab(value: AttributeValue) {
  const field: FormField = { definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
  return inForm(
    <AiReviewTab
      entries={[{ field, group: 'details' }]}
      acceptable={1}
      status={null}
      anyAi
      onLooksRight={vi.fn(async () => undefined)}
      onClear={vi.fn(async () => undefined)}
      onKeepPrevious={vi.fn(async () => undefined)}
      conflictActions={() => undefined}
      onSeeResearch={vi.fn()}
      onShowField={vi.fn()}
      onAcceptAll={vi.fn(async () => undefined)}
      sessionId={SESSION}
    />,
  );
}
