import { useState } from 'react';
import { ArrowRight, Check, CheckCheck, PencilLine, Sparkles, Undo2, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { ResearchLink } from '@/components/ResearchLink';
import { cn } from '@/lib/utils';
import type { FormField, Group } from '@/services/attributes';
import type { ResearchStatus } from '@/services/research';
import type { WriterStatus } from '@/services/writer';
import { requestTexts } from '@/features/sessions/reviewQueue';
import { CONFIDENCE_LABEL, displayValue, jsonText, priorOrigin, type ConflictActions } from './AiPopover';
import { STEP_LABEL } from './StepTabs';
import { WriterBlock, writing } from './WriterBlock';
import { MentionText } from '@/components/photo/PhotoMention';
import { EvidenceLine, readFromPhotos } from './EvidenceLine';
import { ReviewDrawings } from './ReviewDrawings';
import { trustedNote } from './reviewWords';

/** A field holding an AI suggestion to confirm, and the step it is on. */
export type ReviewEntry = { field: FormField; group: Group };

/** Why the AI review tab is empty (A11): nothing pending, said in the words of the research state. */
export function emptyReason(status: ResearchStatus | null, anyAi: boolean, writer: WriterStatus | null = null): string {
  const run = status?.run ?? null;
  if (run && (run.state === 'running' || run.state === 'queued')) return 'Research is running. Its suggestions appear here as they come in.';
  // W3: the writer is drafting the texts; they arrive here as suggestions.
  if (writing(writer)) return 'The writer is writing the texts. They appear here when they are ready.';
  if (anyAi) return 'Every AI suggestion on this item has been checked.';
  if (!run) {
    if (status?.reason?.sentence) return `Research hasn't run for this item yet. ${status.reason.sentence}`;
    return "Research hasn't run for this item yet.";
  }
  return 'The last research run suggested nothing to confirm.';
}

/** The site a source address is on, for its chip. */
function siteOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, '');
  } catch {
    return url;
  }
}

/** W3: a text written as paragraphs (description, condition report): shown as paragraphs, not on one line. */
function isLongText(entry: ReviewEntry): boolean {
  const type = entry.field.definition.core_type;
  return type === 'rich_text' || type === 'textarea' || displayValue(entry.field.value!).includes('\n');
}

function Paragraphs({ text, className }: { text: string; className?: string }) {
  const paragraphs = text.split(/\n\s*\n/).map(p => p.trim()).filter(Boolean);
  return (
    <div className={cn('flex flex-col gap-1.5', className)}>
      {paragraphs.map((paragraph, index) => <p key={index}>{paragraph}</p>)}
    </div>
  );
}

/** W3 (WC4.5): the writer's reason ends with "Check: …" when its post-check still found something: shown on its own. */
function splitCheck(reason: string): { reason: string; check: string | null } {
  const lines = reason.split('\n');
  const check = lines.find(line => line.startsWith('Check:')) ?? null;
  return { reason: lines.filter(line => !line.startsWith('Check:')).join('\n').trim(), check };
}

/** Reasons longer than this show their first lines with "More". */
const LONG_REASON = 140;

const CONFIDENCE_TONE: Record<string, string> = {
  high: 'bg-(--ai-muted) text-(--ai-foreground)',
  medium: 'bg-(--ai-muted)/70 text-(--ai-foreground)',
  low: 'bg-[color-mix(in_oklch,var(--warn)_18%,transparent)] text-[color-mix(in_oklch,var(--warn),var(--color-text)_45%)]',
};

type RowActions = {
  onAccept: () => Promise<unknown>;
  /** Present when the field held a value before: the suggestion goes and that value comes back. */
  onKeepPrevious?: () => Promise<unknown>;
  /** Present when the field was empty: the suggestion goes and the field stays empty. */
  onDismiss?: () => Promise<unknown>;
  onEdit: () => void;
  onSeeResearch: () => void;
};

/**
 * A18 (owner 2026-11-18): one suggestion, quiet and readable: the field and its step; what it held → what AI suggests;
 * how sure AI is in words; why, in one sentence (more on demand); where from, as small site chips; and three clear
 * actions: Accept, Keep previous (or Dismiss when the field was empty, so "keep what I had" is always one tap), Edit.
 */
function ReviewRow({ entry, conflict, actions, sessionId }: { entry: ReviewEntry; conflict: boolean; actions: RowActions; sessionId?: number }) {
  const { definition } = entry.field;
  const value = entry.field.value!;
  const prior = value.ai_prior;
  const [more, setMore] = useState(false);
  const { reason, check } = splitCheck(value.ai_reason?.trim() ?? '');
  const long = isLongText(entry);
  const longReason = reason.length > LONG_REASON;
  const confidence = value.ai_confidence ?? '';
  const sources = value.ai_sources ?? [];
  return (
    <li data-review-row={definition.key} aria-label={definition.label} className="flex flex-col gap-3 rounded-xl border bg-card px-4 py-3.5 shadow-(--shadow-sm)">
      <EvidenceLine value={value} sessionId={sessionId} />
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
        <span className="text-sm font-semibold">{definition.label}</span>
        <span className="text-xs text-muted-foreground">· {STEP_LABEL[entry.group]}</span>
        <span className="ml-auto flex items-center gap-1.5">
          {conflict && (
            <span className="rounded-full bg-[color-mix(in_oklch,var(--warn)_18%,transparent)] px-2 py-0.5 text-[11px] font-medium text-[color-mix(in_oklch,var(--warn),var(--color-text)_45%)]" title="It replaces a value the field already had">
              Conflict
            </span>
          )}
          <span className={cn('rounded-full px-2 py-0.5 text-[11px] font-medium', CONFIDENCE_TONE[confidence] ?? CONFIDENCE_TONE.medium)} data-confidence-label>
            {CONFIDENCE_LABEL[confidence] ?? 'AI suggestion'}
          </span>
        </span>
      </div>

      {long ? (
        // W3: a long text shows what it held and the suggestion as paragraphs.
        <div className="flex flex-col gap-2 text-sm" data-change data-long-text>
          {prior ? (
            <div className="flex flex-col gap-1 text-muted-foreground" data-conflict-prior>
              <span className="text-[11px]">Previous text ({priorOrigin(prior.provenance)})</span>
              <Paragraphs text={jsonText(prior.value)} className="line-through decoration-muted-foreground/40" />
            </div>
          ) : (
            <span className="text-muted-foreground italic" data-prior-empty>
              The field was empty
            </span>
          )}
          <div className="flex flex-col gap-1" data-suggested>
            <span className="text-[11px] text-muted-foreground">Suggested</span>
            <Paragraphs text={displayValue(value)} className="rounded-md bg-(--ai-muted)/60 px-2 py-1.5 text-foreground" />
          </div>
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-2 text-sm" data-change>
          {prior ? (
            <span className="flex min-w-0 items-center gap-1.5 text-muted-foreground" data-conflict-prior title={`Replaces ${jsonText(prior.value)} · ${priorOrigin(prior.provenance)}`}>
              <span className="truncate line-through decoration-muted-foreground/50">{jsonText(prior.value)}</span>
              <span className="sr-only">Replaces {jsonText(prior.value)} · {priorOrigin(prior.provenance)}</span>
              <span className="shrink-0 text-[11px]">({priorOrigin(prior.provenance)})</span>
            </span>
          ) : (
            <span className="text-muted-foreground italic" data-prior-empty>
              The field was empty
            </span>
          )}
          <ArrowRight className="size-3.5 shrink-0 text-muted-foreground" aria-hidden />
          <span className="min-w-0 rounded-md bg-(--ai-muted)/60 px-2 py-0.5 font-semibold text-foreground" data-suggested>
            {displayValue(value)}
          </span>
        </div>
      )}

      {check && (
        <p className="text-[13px] font-medium text-[color-mix(in_oklch,var(--warn),var(--color-text)_45%)]" data-check>
          {check}
        </p>
      )}

      {(reason || sources.length > 0) && (
        <div className="flex flex-col gap-1.5">
          {reason && (
            <p className="text-[13px] leading-relaxed text-muted-foreground">
              <span className={cn('whitespace-pre-line', longReason && !more && 'line-clamp-2')} data-reason><MentionText text={reason} /></span>
              {longReason && (
                <button type="button" className="ml-1 text-xs font-medium text-foreground underline-offset-2 hover:underline" onClick={() => setMore(m => !m)}>
                  {more ? 'Less' : 'More'}
                </button>
              )}
            </p>
          )}
          <div className="flex flex-wrap items-center gap-1.5" aria-label="Sources">
            {!readFromPhotos(value) && sources.map(source => (
              <ResearchLink key={source} href={source} sessionId={sessionId} className="inline-flex h-6 max-w-[220px] items-center rounded-full border bg-background px-2 text-[11px] no-underline hover:bg-muted">
                <span className="truncate">{siteOf(source)}</span>
              </ResearchLink>
            ))}
            <button type="button" className="inline-flex h-6 items-center gap-1 rounded-full px-1.5 text-[11px] text-(--ai-foreground) hover:bg-(--ai-muted)" onClick={actions.onSeeResearch}>
              <Sparkles className="size-3" aria-hidden /> See research
            </button>
          </div>
        </div>
      )}

      <div className="flex flex-wrap items-center gap-2 border-t pt-3">
        {/* CR17 IR1: a decision shows its result at the tap; the work runs behind, so no button waits. */}
        <Button size="sm" onClick={() => void actions.onAccept()} title="Use the suggested value">
          <Check /> Accept
        </Button>
        {actions.onKeepPrevious ? (
          <Button size="sm" variant="outline" onClick={() => void actions.onKeepPrevious?.()} title={prior ? `Keep ${jsonText(prior.value)}` : 'Keep the previous value'}>
            <Undo2 /> Keep previous
          </Button>
        ) : actions.onDismiss ? (
          <Button size="sm" variant="outline" onClick={() => void actions.onDismiss?.()} title="Don't use the suggestion; the field stays empty">
            <X /> Dismiss
          </Button>
        ) : null}
        <Button size="sm" variant="ghost" onClick={actions.onEdit} title="Type your own value in the field">
          <PencilLine /> Edit
        </Button>
        {!reason && sources.length === 0 && (
          <Button size="sm" variant="ghost" className="ml-auto text-(--ai-foreground)" onClick={actions.onSeeResearch}>
            <Sparkles /> See research
          </Button>
        )}
      </div>
    </li>
  );
}

type AiReviewTabProps = {
  entries: ReviewEntry[];
  /** What Accept all would accept (neither low nor a conflict). */
  acceptable: number;
  /** UCj (08A §7B.3): the trusted suggestions filled in without waiting (said under the empty state). */
  trusted?: number;
  status: ResearchStatus | null;
  /** Some field holds an AI value (accepted ones included). */
  anyAi: boolean;
  onLooksRight: (field: FormField) => Promise<unknown>;
  onClear: (field: FormField) => Promise<unknown>;
  /** A18: the field gets back the value it held before the suggestion (any suggestion with a prior). */
  onKeepPrevious: (field: FormField) => Promise<unknown>;
  conflictActions: (entry: ReviewEntry) => ConflictActions | undefined;
  onSeeResearch: (key: string | null) => void;
  onShowField: (entry: ReviewEntry) => void;
  onAcceptAll: () => Promise<unknown>;
  /** A19: the review queue: how many other sessions wait, and opening the next one (or the Sessions page). */
  nextToReview?: { left: number; onNext: () => void };
  /** W3: the item's session ("Next to review →" asks the writer for its texts). */
  sessionId?: number;
  /** W3: the writer's status (its block at the top of the tab) and a re-read after an answer or a dismissal. */
  writer?: { status: WriterStatus | null; reload: () => Promise<unknown> };
  /** UCd (RV.4): where the Drawings section's large view opens (over the form's media column). */
  drawingsContainer?: HTMLElement | null;
};

/**
 * AI review (A11, owner 2026-11-18; A18 redesign): every field holding an unchecked AI suggestion in one place, in step
 * and form order. Each row offers Accept, Keep previous (or Dismiss when the field was empty) and Edit, under the
 * pill's rules and undo. A row leaves the list once its suggestion is checked.
 */
export function AiReviewTab(props: AiReviewTabProps) {
  const block = props.writer ? <WriterBlock status={props.writer.status} onChanged={props.writer.reload} sessionId={props.sessionId} /> : null;
  return (
    <>
      {block}
      <ReviewBody {...props} />
      {/* UCd (RV.2, 08D §29): the drawings that need the owner, last in every branch. */}
      <ReviewDrawings sessionId={props.sessionId} container={props.drawingsContainer} />
    </>
  );
}

function ReviewBody({ entries, acceptable, trusted = 0, status, anyAi, onLooksRight, onClear, onKeepPrevious, conflictActions, onSeeResearch, onShowField, onAcceptAll, nextToReview, sessionId, writer }: AiReviewTabProps) {
  const running = status?.run?.state === 'running' || status?.run?.state === 'queued';
  if (entries.length === 0 && anyAi && !running && nextToReview) {
    // A19: the last suggestion is checked: on to the next session waiting for review.
    return (
      <div className="flex flex-col items-center gap-3 py-12 text-center" data-review-empty data-all-checked>
        <span className="flex size-11 items-center justify-center rounded-full bg-(--ai-muted) text-(--ai-foreground)" aria-hidden>
          <CheckCheck className="size-5" />
        </span>
        <div>
          <p className="text-base font-semibold">All checked ✓</p>
          {trusted > 0 && <p className="text-sm text-muted-foreground" data-trusted-note>{trustedNote(trusted)}</p>}
          <p className="text-sm text-muted-foreground">
            {nextToReview.left === 0
              ? 'No other session waits for review.'
              : nextToReview.left === 1
                ? '1 more session waits for review.'
                : `${nextToReview.left} more sessions wait for review.`}
          </p>
        </div>
        <Button
          onClick={() => {
            // W3 (WC3, A19): the writer drafts the texts in the background; moving on never waits for it.
            if (sessionId !== undefined) requestTexts(sessionId, 'next_to_review');
            nextToReview.onNext();
          }}
        >
          {nextToReview.left === 0 ? 'Back to sessions' : 'Next to review'} <ArrowRight />
        </Button>
      </div>
    );
  }
  if (entries.length === 0) {
    return (
      <div className="flex flex-col items-start gap-2 py-6" data-review-empty>
        <p className="text-sm font-semibold">Nothing to confirm</p>
        {trusted > 0 && <p className="text-sm text-muted-foreground" data-trusted-note>{trustedNote(trusted)}</p>}
        <p className="text-sm text-muted-foreground">{emptyReason(status, anyAi, writer?.status ?? null)}</p>
        <Button size="sm" variant="ghost" className="text-(--ai-foreground)" onClick={() => onSeeResearch(null)}>
          <Sparkles /> See research
        </Button>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center gap-2">
        <div className="mr-auto">
          <p className="text-sm font-semibold">{entries.length === 1 ? '1 suggestion to check' : `${entries.length} suggestions to check`}</p>
          <p className="text-xs text-muted-foreground">Accept all leaves low-confidence fields and conflicts for you.</p>
        </div>
        <Button size="sm" variant="ghost" className="text-(--ai-foreground)" onClick={() => onSeeResearch(null)}>
          <Sparkles /> See research
        </Button>
        <Button size="sm" disabled={acceptable === 0} onClick={() => void onAcceptAll()}>
          <Check /> Accept all{acceptable > 0 ? ` (${acceptable})` : ''}
        </Button>
      </div>
      <ul className="flex flex-col gap-3" aria-label="Suggestions to confirm">
        {entries.map(entry => {
          const field = entry.field;
          const conflict = conflictActions(entry);
          const hasPrior = field.value?.ai_prior != null;
          // W3: the writer's texts (Product step, long texts) take the plain Accept, the same backend action as Use
          // suggestion; research's conflicts keep Use suggestion.
          const writerText = entry.group === 'product' || isLongText(entry);
          const actions: RowActions = {
            onAccept: conflict && !writerText ? conflict.onUseSuggestion : () => onLooksRight(field),
            onKeepPrevious: conflict ? conflict.onKeepPrevious : hasPrior ? () => onKeepPrevious(field) : undefined,
            onDismiss: hasPrior ? undefined : () => onClear(field),
            onEdit: conflict ? conflict.onEdit : () => onShowField(entry),
            onSeeResearch: () => onSeeResearch(field.definition.key),
          };
          return <ReviewRow key={field.definition.key} entry={entry} conflict={conflict !== undefined} actions={actions} sessionId={sessionId} />;
        })}
      </ul>
    </div>
  );
}
