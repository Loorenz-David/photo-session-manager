import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { toast } from 'sonner';
import { ANSWERED_WITHOUT_REV, Lane, laneOf, registerLane } from '@/lib/instant/lane';
import type { Pending } from '@/lib/instant/pending';
import type { AttributeValue, Form, FormField } from '@/services/attributes';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { publishShown } from '@/lib/query/shown';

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

/**
 * UCj (WR, book 08A §7B.3–7B.4): whether a value waits for the owner's review — the server's answer
 * (`waits_for_review`: untrusted, or a conflict), on an `ai` + `suggested` value only. A value built without it
 * (fixtures, older answers) waits whenever it is suggested. The one place the window decides listing and counting.
 */
export function waitsForReview(value: AttributeValue | null | undefined): value is AttributeValue {
  return !!value && suggested(value) && (value.waits_for_review ?? true);
}

/** UCj (08A §7B.3): a suggestion the owner trusts — filled in, `ai` + `suggested`, and not waiting for review. */
export function trustedSuggestion(value: AttributeValue | null | undefined): boolean {
  return !!value && suggested(value) && value.waits_for_review === false;
}

/** IR1: the field as the decision leaves it (a field the decision no longer applies to is left as stored). */
function decided(field: FormField, kind: DecisionKind): FormField {
  const value = field.value;
  switch (kind) {
    case 'accept':
    case 'accept_all':
      return suggested(value) ? { ...field, value: { ...value, ai_status: 'accepted', conflict: false, waits_for_review: false } } : field;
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

/** What Accept all accepts (MC-A12; UCj: never a trusted row): a waiting suggestion that is neither low nor a conflict. */
export function acceptedByAll(value: AttributeValue | null | undefined): boolean {
  return waitsForReview(value) && value.ai_confidence !== 'low' && !value.conflict;
}

/** What Accept all accepts at the tap (MC-A12): every waiting suggestion that is neither low nor a conflict. */
export function acceptAllKeys(form: Form | null): string[] {
  return (form?.groups ?? [])
    .flatMap(group => group.fields)
    .filter(field => acceptedByAll(field.value))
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
  answered: (action: FormAction) => void;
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
      // IA5 (a) by answer, CR29 KS5 (QC7): a decision's answer row becomes the kept form's field (the dialog open or not).
      if (action.kind !== 'write') storeAnswer(itemId, action, answer);
      slot.owner?.answered(action);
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
function withAnswers(form: Form, answers: ReadonlyMap<string, AttributeValue | null>): Form {
  if (answers.size === 0) return form;
  return {
    ...form,
    groups: form.groups.map(group => (group.fields.some(field => answers.has(field.definition.key))
      ? { ...group, fields: group.fields.map(field => (answers.has(field.definition.key) ? { ...field, value: answers.get(field.definition.key)! } : field)) }
      : group)),
  };
}

/**
 * A decision's answer laid over the kept form: a row answered is stored as it is; Clear and Accept all answer none, so
 * the field is as the decision leaves it.
 */
function storeAnswer(itemId: number, action: FormAction, answer: unknown): void {
  windowClient().setQueryData<Form>(qk.form(itemId), form => {
    if (!form) return form;
    const fields = new Map(form.groups.flatMap(group => group.fields).map(field => [field.definition.key, field]));
    const rows = new Map<string, AttributeValue | null>();
    for (const key of action.keys) {
      const field = fields.get(key);
      if (isRow(answer) && action.keys.length === 1) rows.set(key, answer);
      else if (field && action.kind !== 'write') rows.set(key, decided(field, action.kind).value);
    }
    return withAnswers(form, rows);
  });
}

/**
 * The pending decisions of one item's form, on its lane. `reload` reads the form. `decide` returns at once (a resolved
 * promise: no busy button); `act` puts another write on the same lane (the form is read after it) and resolves when it
 * has left the lane.
 */
export function useReviewDecisions(itemId: number, form: Form | null, reload: () => Promise<unknown>) {
  const slot = slotOf(itemId);
  const [pending, setPending] = useState<readonly Pending<FormAction>[]>(() => slot.lane.pending);
  // CR29 (KS5, IA2): the stored part the lane folds over is the kept form (a decision's answer row is written into it);
  // read from the client at each render, so an answer written there and the lane's settle show in the same render.
  const stored = windowClient().getQueryData<Form>(qk.form(itemId)) ?? form;
  const reloadRef = useRef(reload);
  reloadRef.current = reload;

  useEffect(() => {
    const owner: Owner = {
      changed: setPending,
      answered: action => {
        if (action.kind === 'write') void reloadRef.current();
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
  // QC5: the lane's shown form is written into the window's client (`useShown('form:<item>')`).
  useEffect(() => {
    if (shown) publishShown(`form:${itemId}`, shown);
  }, [shown, itemId]);

  const decide = useCallback((kind: DecisionKind, key: string | null, call: (requestId: string) => Promise<unknown>, failure: string): Promise<void> => {
    const keys = kind === 'accept_all' ? acceptAllKeys(shownRef.current) : key === null ? [] : [key];
    slot.lane.add({ kind, keys, call, failure });
    return Promise.resolve();
  }, [slot]);

  const act = useCallback((call: (requestId: string) => Promise<unknown>, failure: string): Promise<void> =>
    new Promise(resolve => { slot.lane.add({ kind: 'write', keys: [], call, failure, done: resolve }); }), [slot]);

  return { shown, decide, act };
}
