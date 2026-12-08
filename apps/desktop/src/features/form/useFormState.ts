import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { toast } from 'sonner';
import { clearAttribute, getForm, setAttributeValue, type Form, type FormField } from '@/services/attributes';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { kindOf } from './kinds';

/** Quiet time after the last keystroke before a field is written (delegated choice; ch08 "values save as typed"). */
export const SAVE_DEBOUNCE_MS = 300;

export type SaveState = 'idle' | 'saving' | 'saved' | 'error';

/** No value: nothing typed, an empty list, or null. Emptying a field clears it instead of storing "". */
export function isEmptyValue(value: unknown): boolean {
  return value === null || value === undefined || (typeof value === 'string' && value.trim() === '') || (Array.isArray(value) && value.length === 0);
}

/** The stored value of a field in its core form, or undefined when there is none or it is invalid (MC-9). */
export function storedValue(field: FormField): unknown {
  const value = field.value;
  if (!value || !value.valid) return undefined;
  try {
    return JSON.parse(value.value);
  } catch {
    return undefined;
  }
}

/** P67: the latest read of each item's form; an older read answers the newest one's form (the latest read wins). */
const latestRead = new Map<number, { n: number; promise: Promise<Form> }>();

/** One read of the item's form; whatever answers first, every read in flight answers the newest one's result. */
export function readForm(itemId: number): Promise<Form> {
  const n = (latestRead.get(itemId)?.n ?? 0) + 1;
  const newest = (own: () => Promise<Form>) => {
    const latest = latestRead.get(itemId);
    return latest && latest.n !== n ? latest.promise : own();
  };
  const promise = Promise.resolve()
    .then(() => getForm(itemId))
    .then(form => newest(async () => form), error => newest(async () => { throw error; }));
  latestRead.set(itemId, { n, promise });
  return promise;
}

/**
 * The form of one item: `form_get`, local edits shown at once, each field written 300 ms after its last edit
 * (`attribute_values_set`), and the whole form re-fetched when a field loses focus (counts, provenance). CR29 (KS5, KS2,
 * QC3): the stored form is kept in the window's client (`qk.form(item)`, with `meta.session`): a kept form shows at the
 * first render and is read again at each mount; every stored answer (a read, `reload`, a decision's answer row) replaces
 * it; the window's bridge reads it again on its session's changes while Details is closed.
 */
export function useFormState(itemId: number, sessionId?: number) {
  const key = qk.form(itemId);
  const query = useWindowQuery<Form>({ queryKey: key, queryFn: () => readForm(itemId), meta: { session: sessionId }, refetchOnMount: 'always' });
  const form = query.data ?? null;
  const [drafts, setDrafts] = useState<Record<string, unknown>>({});
  const [saveState, setSaveState] = useState<SaveState>('idle');
  const timers = useRef(new Map<string, number>());
  const pending = useRef(new Map<string, unknown>());
  const inFlight = useRef(new Set<Promise<unknown>>());
  const alive = useRef(true);

  useEffect(() => {
    if (query.error) toast.error(`Could not load the product details: ${(query.error as Error).message}`);
  }, [query.error]);

  // Only the latest re-fetch is shown (P67: the read of the linked product reloads while the first fetch may still run).
  const reload = useCallback(async () => {
    try {
      const next = await readForm(itemId);
      windowClient().setQueryData(qk.form(itemId), next);
    } catch (error) {
      toast.error(`Could not load the product details: ${(error as Error).message}`);
    }
  }, [itemId]);

  // Drafts already written are now in the form; only edits still waiting keep their draft.
  useEffect(() => {
    if (form) setDrafts(current => Object.fromEntries(Object.entries(current).filter(([draft]) => pending.current.has(draft))));
  }, [form]);

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  const write = useCallback(
    (key: string) => {
      const handle = timers.current.get(key);
      if (handle !== undefined) window.clearTimeout(handle);
      timers.current.delete(key);
      if (!pending.current.has(key)) return Promise.resolve();
      const value = pending.current.get(key);
      pending.current.delete(key);
      setSaveState('saving');
      const call = (isEmptyValue(value) ? clearAttribute(itemId, key) : setAttributeValue(itemId, key, value))
        .then(() => alive.current && setSaveState('saved'))
        .catch(error => {
          if (alive.current) setSaveState('error');
          toast.error(`Could not save: ${(error as Error).message}`);
        });
      inFlight.current.add(call);
      void call.finally(() => inFlight.current.delete(call));
      return call;
    },
    [itemId],
  );

  /** A human edit: shown at once, written after the debounce. */
  const edit = useCallback(
    (key: string, value: unknown) => {
      setDrafts(current => ({ ...current, [key]: value }));
      pending.current.set(key, value);
      const handle = timers.current.get(key);
      if (handle !== undefined) window.clearTimeout(handle);
      timers.current.set(
        key,
        window.setTimeout(() => void write(key), SAVE_DEBOUNCE_MS),
      );
    },
    [write],
  );

  /** Writes every waiting edit now and waits for the writes in flight. */
  const flush = useCallback(async () => {
    await Promise.all([...pending.current.keys()].map(key => write(key)));
    await Promise.all([...inFlight.current]);
  }, [write]);

  /** A field lost focus: write it now, then re-fetch the form. */
  const blur = useCallback(async () => {
    await flush();
    await reload();
  }, [flush, reload]);

  // Closing the form never loses an edit: whatever is still waiting is written at once.
  useEffect(() => {
    const waiting = pending.current;
    return () => {
      for (const key of [...waiting.keys()]) void write(key);
    };
  }, [write]);

  const fields = useMemo(() => form?.groups.flatMap(group => group.fields) ?? [], [form]);

  /** What the field shows: the local edit, else the stored value. */
  const valueOf = useCallback(
    (field: FormField) => {
      if (field.definition.key in drafts) return drafts[field.definition.key];
      if (field.value && !field.value.valid && ['text', 'textarea', 'url', 'int', 'decimal'].includes(kindOf(field.definition))) {
        try {
          const parsed: unknown = JSON.parse(field.value.value);
          return typeof parsed === 'string' ? parsed : field.value.value;
        } catch {
          return field.value.value;
        }
      }
      return storedValue(field);
    },
    [drafts],
  );
  const isEdited = useCallback((key: string) => key in drafts, [drafts]);

  return { form, fields, saveState, edit, flush, blur, reload, valueOf, isEdited };
}

export type FormState = ReturnType<typeof useFormState>;
