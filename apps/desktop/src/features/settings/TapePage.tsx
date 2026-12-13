import { useEffect } from 'react';
import { toast } from 'sonner';
import { ItemList, PageHeader, type ItemRow } from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { tapeChoose, tapeForget, tapeScan, type TapeCandidate, type TapeState } from '@/services/measuring';

/** Settings › Tape's words (`master_plan_tape.md` §4.9). */
export const TAPE_TEXTS = {
  page: 'Tape',
  chosen: 'Chosen tape',
  nearby: 'Nearby',
  use: 'Use this tape',
  forget: 'Forget',
  keyboard: 'In keyboard mode — switch it to APP',
  none: 'No tape found nearby. Wake the tape with a press.',
};

/** The models seen this app run, by device: a chosen tape that is connected no longer advertises its model (S6). */
const models = new Map<string, string>();

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A row's second line: its parts that are known, joined. */
function line(parts: (string | null | undefined)[]): string {
  return parts.filter((part): part is string => Boolean(part)).join(' · ');
}

/**
 * MT2·U3 (book 10I MC-MT5 "Settings › Tape", MC-MT9): the chosen tape first (name, model, its status, battery) with
 * Forget, then the tapes found nearby, each with Use this tape; a tape in keyboard mode is listed but cannot be chosen.
 * The page scans while it is shown (`active`) and stops when it is left; hidden, it renders nothing. The tape's state
 * and the candidates are the window's kept answers (`tape_changed`, `tape_candidates_changed` write them whole).
 */
export function TapePage({ active }: { active: boolean }) {
  const tape = useWindowQuery({ ...reads.tape(), enabled: active }).data;
  const candidates = useWindowQuery({ ...reads.tapeCandidates(), enabled: active, refetchOnMount: 'always' }).data ?? [];
  useEffect(() => {
    if (!active) return;
    tapeScan(true).catch(() => undefined);
    return () => { tapeScan(false).catch(() => undefined); };
  }, [active]);
  for (const candidate of candidates) if (candidate.device_id && candidate.model) models.set(candidate.device_id, candidate.model);

  const keep = (state: TapeState) => { writeAnswer(qk.tape(), state); };
  const choose = (candidate: TapeCandidate) => {
    if (!candidate.device_id) return;
    tapeChoose(candidate.device_id, candidate.name).then(keep, error => toast.error(message(error)));
  };
  const forget = () => { tapeForget().then(keep, error => toast.error(message(error))); };

  const chosenId = tape?.device_id ?? null;
  const chosen: ItemRow[] = chosenId === null ? [] : [{
    id: chosenId,
    title: tape?.name ?? chosenId,
    sub: line([models.get(chosenId), tape?.text, tape?.battery != null ? `${tape.battery}%` : null]),
    action: { label: TAPE_TEXTS.forget, name: `${TAPE_TEXTS.forget} ${tape?.name ?? 'the tape'}`, onClick: forget },
  }];
  const nearby: ItemRow[] = candidates
    .filter(candidate => candidate.device_id === null || candidate.device_id !== chosenId)
    .map((candidate, index) => ({
      id: candidate.device_id ?? `keyboard-${index}`,
      title: candidate.name,
      sub: candidate.keyboard_mode
        ? TAPE_TEXTS.keyboard
        : line([candidate.model, candidate.battery != null ? `${candidate.battery}%` : null]),
      ...(candidate.keyboard_mode || !candidate.device_id ? {} : { action: { label: TAPE_TEXTS.use, name: `${TAPE_TEXTS.use}: ${candidate.name}`, onClick: () => choose(candidate) } }),
    }));

  // Shown only while its category is open (the old pages' slot keeps the others mounted, hidden).
  if (!active) return null;
  return <div className="sk-page">
    <PageHeader title={TAPE_TEXTS.page} />
    <div className="sk-page-body"><div className="sk-page-column">
      {chosen.length > 0 && <ItemList title={TAPE_TEXTS.chosen} rows={chosen} selected={null} onSelect={() => undefined} />}
      <ItemList title={TAPE_TEXTS.nearby} count={nearby.length} rows={nearby} selected={null} onSelect={() => undefined} />
      {nearby.length === 0 && <p className="sk-page-lead">{TAPE_TEXTS.none}</p>}
    </div></div>
  </div>;
}
