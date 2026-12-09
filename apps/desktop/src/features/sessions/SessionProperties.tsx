import { useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { clearAttribute, setAttributeValue, type FormField } from '@/services/attributes';
import { INPUTS } from '@/features/form/MetafieldInput';
import { kindOf, type Kind } from '@/features/form/kinds';
import { isEmptyValue, storedValue } from '@/features/form/useFormState';

// CR9 NS (book 10G §11 rule 4, A16): before a new session opens, the properties the type's rules
// use, prefilled from the item and saved to it as the item form saves them.

/** Kinds typed into a box: saved when the box is left (or on Open session); the others save on change. */
const TYPED: Kind[] = ['text', 'textarea', 'int', 'decimal', 'decimal_list', 'money', 'dimension', 'weight', 'url', 'date', 'color', 'tags'];

export function SessionProperties({ itemId, title, itemType, fields, onOpen }:
  { itemId: number; title: string; itemType: string; fields: FormField[]; onOpen: () => void }) {
  const [values, setValues] = useState<Record<string, unknown>>(() =>
    Object.fromEntries(fields.map(field => [field.definition.key, storedValue(field)])));
  const [error, setError] = useState<string | null>(null);
  const dirty = useRef(new Set<string>());

  const save = async (key: string, value: unknown) => {
    dirty.current.delete(key);
    try {
      if (isEmptyValue(value)) await clearAttribute(itemId, key);
      else await setAttributeValue(itemId, key, value);
      setError(null);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  };
  const open = async () => {
    // A value typed but not yet left is saved before the session opens.
    for (const key of [...dirty.current]) await save(key, values[key]);
    onOpen();
  };

  return <form className="sku-entry" onSubmit={event => { event.preventDefault(); void open(); }}>
    <h3 className="text-sm font-semibold">Properties for the shots</h3>
    <p className="text-sm">{title}</p>
    <p className="health-detail">These decide which set of the {itemType} template you shoot.</p>
    {fields.map(field => {
      const definition = field.definition;
      const key = definition.key;
      const kind = kindOf(definition);
      const Input = INPUTS[kind];
      const id = `session-field-${key}`;
      const typed = TYPED.includes(kind);
      return <div key={key} className="flex flex-col gap-2" data-field={key} data-kind={kind}>
        <label htmlFor={id} className="text-sm font-semibold">{definition.label}</label>
        <Input id={id} label={definition.label} kind={kind} definition={definition} value={values[key]}
          onChange={value => {
            setValues(current => ({ ...current, [key]: value }));
            if (typed) dirty.current.add(key);
            else void save(key, value);
          }}
          onBlur={() => { if (dirty.current.has(key)) void save(key, values[key]); }} />
      </div>;
    })}
    {error && <p className="sku-message" role="alert">{error}</p>}
    <div className="flex justify-end">
      <Button type="submit">Open session</Button>
    </div>
  </form>;
}
