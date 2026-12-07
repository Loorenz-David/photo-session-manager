import {
  commands,
  type AttributeGroupDto,
  type AttributeValueDto_Serialize,
  type ConflictActionDto,
  type DefinitionDto_Serialize,
  type FormDto_Serialize,
  type FormFieldDto_Serialize,
  type FormGroupDto_Serialize,
  type FormReadDto,
  type ItemDto_Serialize,
} from './bindings';
import { unwrap } from './sessions';

export type Definition = DefinitionDto_Serialize;
export type AttributeValue = AttributeValueDto_Serialize;
export type Form = FormDto_Serialize;
export type FormGroup = FormGroupDto_Serialize;
export type FormField = FormFieldDto_Serialize;
export type Group = AttributeGroupDto;
/** P67: how reading one item's linked product went (`read`, `not_linked`, `failed`). */
export type FormRead = FormReadDto;
/** One field of a step layout (Customize fields); `default` is the value itself, absent when the field has none. */
export type PresetEntry = { key: string; default?: unknown };

/** The built-in Product fields (ch08 §Groups and presets: never removable). */
export const PRODUCT_TITLE = 'product.title';
export const PRODUCT_DESCRIPTION = 'product.description';
export const PRODUCT_TAGS = 'product.tags';
/** WC8.1: the two search texts, always present in the Product step (never removable either). */
export const PRODUCT_SEO_TITLE = 'product.seo_title';
export const PRODUCT_SEO_DESCRIPTION = 'product.seo_description';
export const FIXED_KEYS: readonly string[] = [
  PRODUCT_TITLE,
  PRODUCT_DESCRIPTION,
  PRODUCT_TAGS,
  PRODUCT_SEO_TITLE,
  PRODUCT_SEO_DESCRIPTION,
];

/** The item's form: Details, Condition, Product with ordered fields, values and filled/total counts. */
export async function getForm(itemId: number): Promise<Form> {
  return unwrap(await commands.formGet(itemId));
}

/** Every active definition (built-in Product fields, then the integration's). */
export async function listDefinitions(): Promise<Definition[]> {
  return unwrap(await commands.attributesDefinitionsList());
}

/**
 * A human edit of one field: `value` is the value in its core form (string, number, array, object), sent as
 * JSON text. The backend stores it canonical, or verbatim with `valid = false` when it does not fit (MC-9).
 */
export async function setAttributeValue(itemId: number, key: string, value: unknown): Promise<AttributeValue> {
  return unwrap(await commands.attributeValuesSet(itemId, key, JSON.stringify(value)));
}

/** Clears the field (an AI suggestion, or any value the photographer empties). */
export async function clearAttribute(itemId: number, key: string, requestId?: string): Promise<void> {
  unwrap(await commands.attributeAiClear(itemId, key, requestId ?? null));
}

/** "Looks right" on a suggestion (08B MC-A12): the suggestion is accepted and stays AI-owned. */
export async function acceptSuggestion(itemId: number, key: string, requestId?: string): Promise<AttributeValue> {
  return unwrap(await commands.attributeAiAccept(itemId, key, requestId ?? null));
}

/** One of a conflict's actions (08B MC-A10, MC-A12). */
export type ConflictAction = ConflictActionDto;

/** Resolves a conflict: Keep previous, Use suggestion, or Edit with `value` (the value in its core form). */
export async function resolveConflict(itemId: number, key: string, action: ConflictAction, value?: unknown, requestId?: string): Promise<AttributeValue> {
  return unwrap(await commands.attributeConflictResolve(itemId, key, action, action === 'edit' ? JSON.stringify(value) : null, requestId ?? null));
}

/** "Accept all": suggested AI values except low-confidence ones and conflicts become accepted. Returns how many. */
export async function acceptAllSuggestions(itemId: number, requestId?: string): Promise<number> {
  return unwrap(await commands.attributeAiAcceptAll(itemId, requestId ?? null));
}

/** The stored layout of one step for one item type, else every definition of the step without defaults. */
export async function getPreset(itemType: string, group: Group): Promise<PresetEntry[]> {
  const preset = unwrap(await commands.presetsGet(itemType, group));
  return preset.layout.map(field => (field.default == null ? { key: field.key } : { key: field.key, default: JSON.parse(field.default) }));
}

/** Customize fields: stores the layout of one step for one item type (presets pre-fill new sessions). */
export async function setPreset(itemType: string, group: Group, layout: PresetEntry[]): Promise<void> {
  unwrap(
    await commands.presetsSet({
      item_type: itemType,
      group,
      layout: layout.map(entry => ({ key: entry.key, default: entry.default === undefined ? null : JSON.stringify(entry.default) })),
    }),
  );
}

/** SKU / barcode edit from the form header (05B MC-22); `null` leaves that part unchanged. */
export async function updateIdentity(itemId: number, sku: string | null, barcode: string | null): Promise<ItemDto_Serialize> {
  return unwrap(await commands.itemUpdateIdentity(itemId, sku, barcode));
}

/**
 * P67 (changelog 46 (3)): reads the linked product of each item once (one request per product) so its form
 * shows the product's values. Read-only; an item without a linked product answers `not_linked`.
 */
export async function readShopValues(itemIds: number[]): Promise<FormRead[]> {
  return unwrap(await commands.formReadIntegration(itemIds));
}

/** P67 (changelog 46 (4)): "Save as default" for a field and item type; `null` removes it. Returns the stored default. */
export async function setFieldDefault(itemType: string, key: string, value: unknown): Promise<unknown> {
  const stored = unwrap(await commands.attributeDefaultSet(itemType, key, value === null || value === undefined ? null : JSON.stringify(value)));
  return stored == null ? null : JSON.parse(stored);
}

/** P67: "Save value": adds the value to the field's saved values for the item type; returns them, most recent first. */
export async function addSavedValue(itemType: string, key: string, value: unknown): Promise<unknown[]> {
  return unwrap(await commands.attributeSavedValueAdd(itemType, key, JSON.stringify(value))).map(text => JSON.parse(text));
}

/** P67: removes one saved value; returns the values left. */
export async function removeSavedValue(itemType: string, key: string, value: unknown): Promise<unknown[]> {
  return unwrap(await commands.attributeSavedValueRemove(itemType, key, JSON.stringify(value))).map(text => JSON.parse(text));
}

/** P67: "Fill defaults": every empty field with a default gets it. Returns how many were filled. */
export async function fillDefaults(itemId: number): Promise<number> {
  return unwrap(await commands.attributeFillDefaults(itemId));
}
