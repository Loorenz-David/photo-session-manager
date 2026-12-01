import { useCallback, useMemo, useRef, useState, type MutableRefObject } from 'react';
import { toast } from 'sonner';
import type { AttributeValue, Form, FormField } from '@/services/attributes';

/**
 * CR17 IR (book 08A §7 (a) amendment 2026-12-01): an AI review decision shows its result at the tap. Each decision
 * becomes a pending one applied to the shown form (IR1); the work goes to the backend in the order made, one at a time,
 * on the form's queue, and the form is read again once, when the queue is empty (IR2); a refusal drops that decision
 * only, with its reason (IR3); nothing waits for the queue (IR4).
 */

/** accept: Looks right / Use the suggestion; keep_previous: back to the prior; clear: Dismiss / Clear; accept_all. */
export type DecisionKind = 'accept' | 'keep_previous' | 'clear' | 'accept_all';

type Decision = { id: number; kind: DecisionKind; keys: string[] };

const suggested = (value: AttributeValue | null): value is AttributeValue =>
  value?.provenance === 'ai' && value.ai_status === 'suggested';

/** IR1: the field as the decision leaves it (a field the decision no longer applies to is left as stored). */
function decided(field: FormField, kind: DecisionKind): FormField {
  const value = field.value;
  switch (kind) {
    case 'accept':
    case 'accept_all':
      return suggested(value) ? { ...field, value: { ...value, ai_status: 'accepted', conflict: false } } : field;
    case 'keep_previous': {
      if (!suggested(value)) return field;
      const prior = value.ai_prior;
      if (!prior) return { ...field, value: null };
      return {
        ...field,
        value: {
          ...value,
          value: prior.value,
          valid: prior.valid,
          provenance: prior.provenance,
          ai_status: prior.provenance === 'ai' ? 'accepted' : null,
          ai_confidence: null,
          ai_reason: null,
          ai_sources: null,
          ai_prior: null,
          ai_evidence: undefined,
          conflict: false,
        },
      };
    }
    case 'clear':
      return value?.provenance === 'ai' && value.ai_status !== 'cleared' ? { ...field, value: null } : field;
  }
}

/** The stored form with the pending decisions applied, in the order made. */
export function predictForm(form: Form | null, decisions: readonly Decision[]): Form | null {
  if (!form || decisions.length === 0) return form;
  return {
    ...form,
    groups: form.groups.map(group => {
      let changed = false;
      const fields = group.fields.map(field => {
        let next = field;
        for (const decision of decisions) {
          if (decision.keys.includes(field.definition.key)) next = decided(next, decision.kind);
        }
        if (next !== field) changed = true;
        return next;
      });
      return changed ? { ...group, fields } : group;
    }),
  };
}

/** What Accept all accepts at the tap (MC-A12): every suggestion that is neither low nor a conflict. */
export function acceptAllKeys(form: Form | null): string[] {
  return (form?.groups ?? [])
    .flatMap(group => group.fields)
    .filter(field => suggested(field.value) && field.value!.ai_confidence !== 'low' && !field.value!.conflict)
    .map(field => field.definition.key);
}

/**
 * The pending decisions of one form. `queue` is the form's one-at-a-time action queue; `reload` reads the form.
 * `decide` returns at once (a resolved promise: no busy button).
 */
export function useReviewDecisions(form: Form | null, reload: () => Promise<unknown>, queue: MutableRefObject<Promise<unknown>>) {
  const [decisions, setDecisions] = useState<Decision[]>([]);
  const nextId = useRef(0);
  const waiting = useRef(0);
  /** Decisions whose call finished (stored); they leave once a read after them is applied. */
  const settled = useRef(new Set<number>());

  const shown = useMemo(() => predictForm(form, decisions), [form, decisions]);
  const shownRef = useRef(shown);
  shownRef.current = shown;

  const decide = useCallback((kind: DecisionKind, key: string | null, call: () => Promise<unknown>, failure: string): Promise<void> => {
    const keys = kind === 'accept_all' ? acceptAllKeys(shownRef.current) : key === null ? [] : [key];
    const id = ++nextId.current;
    setDecisions(current => [...current, { id, kind, keys }]);
    waiting.current += 1;
    queue.current = queue.current.then(async () => {
      try {
        await call();
        settled.current.add(id);
      } catch (error) {
        // IR3: only this decision goes; later ones still go.
        setDecisions(current => current.filter(d => d.id !== id));
        toast.error(`${failure}: ${(error as Error).message}`);
      } finally {
        waiting.current -= 1;
      }
      if (waiting.current > 0) return;
      // IR2: one read once the queue is empty; the decisions stored before it then leave.
      const stored = new Set(settled.current);
      await reload();
      settled.current = new Set([...settled.current].filter(done => !stored.has(done)));
      setDecisions(current => current.filter(d => !stored.has(d.id)));
    });
    return Promise.resolve();
  }, [queue, reload]);

  return { shown, decide };
}
