import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { toast } from 'sonner';
import { ANSWERED_WITHOUT_REV, Lane, laneOf, registerLane } from '@/lib/instant/lane';
import type { Pending } from '@/lib/instant/pending';
import type { AttributeValue, Form, FormField } from '@/services/attributes';

/**
 * CR17 IR (book 08A §7 (a) amendment 2026-12-01), on the instant standard since CR22 (book 11 "Instant actions, one
 * standard" decision 3; `master_plan_corrections.md` §5 IA1, IA2, IA5; IR v12): an AI review decision shows its result
 * at the tap (IR1: each pending decision applied to the shown form); the decisions, and the dialog's other writes, go
 * on the item's lane `form:<item>`, one at a time in the order made, each with its request id; a decision's answer row
 * becomes the stored field (IA5 (a) by answer: no form read for a decision); a refusal drops that decision only, with
 * its reason (IR3), and the form is read once; nothing waits for the lane (IR4), which outlives the dialog.
 */

/** accept: Looks right / Use the suggestion; keep_previous: back to the prior; clear: Dismiss / Clear; accept_all. */
export type DecisionKind = 'accept' | 'keep_previous' | 'clear' | 'accept_all';

type Decision = { kind: DecisionKind; keys: string[] };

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

/** An action on the item's lane: a decision (predicted), or another write of the dialog (`write`: the form is read after). */
type FormAction = {
  kind: DecisionKind | 'write';
  keys: string[];
  call: (requestId: string) => Promise<unknown>;
  failure: string;
  /** Called when the action leaves the lane, answered or refused. */
  done?: () => void;
};

/** The dialog showing the item's form, while one is open: where the lane's news goes. */
type Owner = {
  changed: (pending: readonly Pending<FormAction>[]) => void;
  answered: (action: FormAction, answer: unknown) => void;
  refused: (action: FormAction) => void;
};
type Slot = { lane: Lane<FormAction>; owner: Owner | null };
/** IA1: one lane per item for this window (it outlives the dialog: what was decided is still sent, IR4). */
const slots = new Map<number, Slot>();

function slotOf(itemId: number): Slot {
  const existing = slots.get(itemId);
  if (existing && laneOf(existing.lane.subject) === existing.lane) return existing;
  const slot = { owner: null } as Slot;
  slot.lane = new Lane<FormAction>(`form:${itemId}`, {
    send: async (action, requestId) => {
      const answer = await action.call(requestId);
      slot.owner?.answered(action, answer);
      action.done?.();
      return ANSWERED_WITHOUT_REV;
    },
    changed: pending => slot.owner?.changed(pending),
    // IA5 (a) by answer: the answered action leaves; its row is already the stored field.
    answered: entry => slot.lane.settle(list => list.filter(other => other.request_id !== entry.request_id)),
    // IR3: only this action goes, with its reason; later ones still go.
    refused: (entry, error, list) => {
      toast.error(`${entry.action.failure}: ${(error as Error)?.message ?? String(error)}`);
      slot.owner?.refused(entry.action);
      entry.action.done?.();
      return list.filter(other => other.request_id !== entry.request_id);
    },
  });
  registerLane(slot.lane);
  slots.set(itemId, slot);
  return slot;
}

/** A stored row: the backend's answer to Looks right / Use the suggestion / Keep previous. */
const isRow = (answer: unknown): answer is AttributeValue => typeof answer === 'object' && answer !== null && 'provenance' in answer;

/** `form` with the answered fields laid over it (each key's value as its answer stored it). */
function withAnswers(form: Form | null, answers: ReadonlyMap<string, AttributeValue | null>): Form | null {
  if (!form || answers.size === 0) return form;
  return {
    ...form,
    groups: form.groups.map(group => (group.fields.some(field => answers.has(field.definition.key))
      ? { ...group, fields: group.fields.map(field => (answers.has(field.definition.key) ? { ...field, value: answers.get(field.definition.key)! } : field)) }
      : group)),
  };
}

/**
 * The pending decisions of one item's form, on its lane. `reload` reads the form. `decide` returns at once (a resolved
 * promise: no busy button); `act` puts another write on the same lane (the form is read after it) and resolves when it
 * has left the lane.
 */
export function useReviewDecisions(itemId: number, form: Form | null, reload: () => Promise<unknown>) {
  const slot = slotOf(itemId);
  const [pending, setPending] = useState<readonly Pending<FormAction>[]>(() => slot.lane.pending);
  /** The answered rows, laid over the form they were answered on (a later read of the form holds them). */
  const [answers, setAnswers] = useState<{ form: Form | null; rows: ReadonlyMap<string, AttributeValue | null> }>({ form: null, rows: new Map() });
  const stored = useMemo(() => withAnswers(form, answers.form === form ? answers.rows : new Map()), [form, answers]);
  const storedRef = useRef(stored);
  storedRef.current = stored;
  const formRef = useRef(form);
  formRef.current = form;
  const reloadRef = useRef(reload);
  reloadRef.current = reload;

  useEffect(() => {
    const owner: Owner = {
      changed: setPending,
      answered: (action, answer) => {
        if (action.kind === 'write') { void reloadRef.current(); return; }
        const fields = new Map((storedRef.current?.groups ?? []).flatMap(group => group.fields).map(field => [field.definition.key, field]));
        const rows = new Map<string, AttributeValue | null>();
        for (const key of action.keys) {
          const field = fields.get(key);
          // A row answered is stored as it is; Clear and Accept all answer none: the field as the decision leaves it.
          if (isRow(answer) && action.keys.length === 1) rows.set(key, answer);
          else if (field) rows.set(key, decided(field, action.kind).value);
        }
        const base = formRef.current;
        setAnswers(current => ({ form: base, rows: new Map([...(current.form === base ? current.rows : []), ...rows]) }));
      },
      refused: () => { void reloadRef.current(); },
    };
    slot.owner = owner;
    setPending(slot.lane.pending);
    return () => { if (slot.owner === owner) slot.owner = null; };
  }, [slot]);

  const decisions = useMemo(() => pending.flatMap(entry => (entry.action.kind === 'write' ? [] : [{ kind: entry.action.kind, keys: entry.action.keys }])), [pending]);
  const shown = useMemo(() => predictForm(stored, decisions), [stored, decisions]);
  const shownRef = useRef(shown);
  shownRef.current = shown;

  const decide = useCallback((kind: DecisionKind, key: string | null, call: (requestId: string) => Promise<unknown>, failure: string): Promise<void> => {
    const keys = kind === 'accept_all' ? acceptAllKeys(shownRef.current) : key === null ? [] : [key];
    slot.lane.add({ kind, keys, call, failure });
    return Promise.resolve();
  }, [slot]);

  const act = useCallback((call: (requestId: string) => Promise<unknown>, failure: string): Promise<void> =>
    new Promise(resolve => { slot.lane.add({ kind: 'write', keys: [], call, failure, done: resolve }); }), [slot]);

  return { shown, decide, act };
}
