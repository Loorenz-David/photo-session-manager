import { useCallback, useEffect, useId, useRef, useState } from 'react';
import { Input } from '@/components/ui/input';
import {
  FieldSelect, FormGrid, ItemList, PageHeader, QuietButton, QuietSelect, SaveStatus, SecretField, StatusPill, Switch, useSaveStatus,
} from '@/components/settings-kit';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import {
  workKeyClear, workKeySet, workPauseReasons, workSettingsSave, workTest, workTestStop, workWorkers,
  type ManagerPauseReason, type ManagerPhotographer, type WorkSettings, type WorkSettingsPatch, type WorkTest,
} from '@/services/work';
import { HeldList } from './HeldList';
import { IDLE_MAX, IDLE_MIN, TESTING, TEXTS, connectionPill, offText, switchNote, testPill } from './texts';
import './manager.css';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/**
 * A text of the page that saves by itself: on Enter and on leaving the field. An unchanged text saves nothing. `check`
 * refuses a text before anything is sent; a refusal (its, or the Mac's) shows under the field and the typed text stays.
 */
function SavedField({ id, value, onSave, check, type = 'text', narrow, suffix }: {
  id: string;
  /** The saved text. */
  value: string;
  onSave: (text: string) => Promise<unknown>;
  check?: (text: string) => string | null;
  type?: 'text' | 'url';
  narrow?: boolean;
  suffix?: string;
}) {
  const [draft, setDraft] = useState(value);
  const [refusal, setRefusal] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  // The text being saved now (Enter, then leaving the field, is one save).
  const sending = useRef<string | null>(null);
  useEffect(() => {
    if (document.activeElement !== input.current) setDraft(value);
  }, [value]);

  const commit = () => {
    const text = draft.trim();
    if (text === sending.current) return;
    if (text === value) { setRefusal(null); return; }
    const refused = check?.(text) ?? null;
    if (refused !== null) { setRefusal(refused); return; }
    sending.current = text;
    setRefusal(null);
    const settled = () => { if (sending.current === text) sending.current = null; };
    onSave(text).then(settled, error => { settled(); setRefusal(message(error)); });
  };

  return <div className="mg-field">
    <div className="mg-field-line">
      <Input ref={input} id={id} type={type} inputMode={narrow ? 'numeric' : undefined} className={narrow ? 'mg-field-narrow' : undefined} value={draft}
        autoComplete="off" spellCheck={false} aria-invalid={refusal !== null || undefined}
        onChange={event => setDraft(event.target.value)}
        onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); commit(); } }}
        onBlur={commit} />
      {suffix && <span className="mg-note">{suffix}</span>}
    </div>
    {refusal !== null && <p role="alert" className="sk-page-alert">{refusal}</p>}
  </div>;
}

/** A list of Manager's, asked once per `ask` (never on a timer, wake §2.3): its rows, or the Mac's refusal. */
type Listed<T> = { state: 'none' } | { state: 'asking' } | { state: 'rows'; rows: T[] } | { state: 'refused'; text: string };

/**
 * Settings → Manager (book 09D §4, card 7; MG2): the connection to Manager, who may shoot on this Mac, how
 * published-item work is booked, and the time tracking switch. Composed from the Settings kit only. Always saved: each
 * change is one `workSettingsSave` of that field, its answer written to the kept settings (`['work','settings']`),
 * which the header's avatar shows too. The key goes in through the kit's `SecretField` and never comes back: the page
 * only learns that one is stored. Manager's two lists are asked when the page opens (the pause reasons) and when
 * `Add photographer` is pressed (the workers); a list that cannot be read says why and is not asked again by itself.
 */
export function ManagerPage() {
  const base = useId();
  const query = useWindowQuery(reads.workSettings());
  const settings = query.data;
  const save = useSaveStatus();
  const [error, setError] = useState<string | null>(null);
  const [testing, setTesting] = useState(false);
  const [tested, setTested] = useState<WorkTest | null>(null);
  const [workers, setWorkers] = useState<Listed<ManagerPhotographer>>({ state: 'none' });
  const [reasons, setReasons] = useState<Listed<ManagerPauseReason>>({ state: 'none' });
  // Counts the answers after which the pause reasons are worth asking again (a Test connection that connected).
  const [reasonsAsk, setReasonsAsk] = useState(0);

  /** One save: tracked by the header's status, its answer kept; a refusal is the caller's to show. */
  const send = useCallback((action: () => Promise<WorkSettings>): Promise<WorkSettings> => {
    const run = () => action().then(answer => writeAnswer(qk.workSettings(), answer));
    const sent = run();
    save.track(sent, run);
    return sent;
  }, [save]);
  /** A save whose refusal shows at the top of the page (the lists, the switch, the key). */
  const change = useCallback((patch: WorkSettingsPatch) => {
    setError(null);
    send(() => workSettingsSave(patch)).catch(refused => setError(message(refused)));
  }, [send]);

  // The reasons are those of the photographer shooting now, else of the first one (09D §4).
  const keyStored = settings?.key_stored ?? false;
  const reasonsOf = settings ? settings.current ?? settings.photographers[0]?.worker_id ?? null : null;
  useEffect(() => {
    if (!keyStored || reasonsOf === null) { setReasons({ state: 'none' }); return; }
    let current = true;
    setReasons({ state: 'asking' });
    workPauseReasons(reasonsOf).then(
      rows => { if (current) setReasons({ state: 'rows', rows }); },
      refused => { if (current) setReasons({ state: 'refused', text: message(refused) }); },
    );
    return () => { current = false; };
  }, [keyStored, reasonsOf, reasonsAsk]);
  // MG4 (MC-MG15 §2): Test connection waits for a sleeping Manager only while this page is open.
  useEffect(() => () => { workTestStop().catch(() => undefined); }, []);

  if (!settings) return <div className="sk-page mg-page">
    <PageHeader title={TEXTS.page} />
    <div className="sk-page-body"><div className="sk-page-column">
      {query.error && <p role="alert" className="sk-page-alert">{message(query.error)}</p>}
    </div></div>
  </div>;

  const test = () => {
    setTesting(true);
    setError(null);
    workTest().then(
      answer => { setTested(answer); if (answer.result === 'connected') setReasonsAsk(n => n + 1); },
      refused => { setTested(null); setError(message(refused)); },
    ).finally(() => setTesting(false));
  };
  // The key changed: the last test says nothing about the new one.
  const keyChange = (action: () => Promise<WorkSettings>) => {
    setError(null);
    setTested(null);
    send(action).catch(refused => setError(message(refused)));
  };

  const addOpen = () => {
    setWorkers({ state: 'asking' });
    workWorkers().then(rows => setWorkers({ state: 'rows', rows }), refused => setWorkers({ state: 'refused', text: message(refused) }));
  };
  const chosen = settings.photographers;
  const offered = workers.state === 'rows' ? workers.rows.filter(worker => !chosen.some(photographer => photographer.worker_id === worker.worker_id)) : [];
  const add = (workerId: string) => {
    const worker = offered.find(candidate => candidate.worker_id === workerId);
    if (!worker) return;
    setWorkers({ state: 'none' });
    change({ photographers: [...chosen, worker] });
  };

  // The stored reason stays offered (and shown) when Manager's list cannot be read or no longer has it.
  const stored = settings.pause_reason;
  const listed = reasons.state === 'rows' ? reasons.rows : [];
  const reasonOptions = [...listed, ...(stored && !listed.some(reason => reason.id === stored.id) ? [stored] : [])];

  // What the switch still needs, in words (§12 SN); nothing: it may turn on (the Mac's own rule, `WorkService::save`).
  const needs = switchNote(settings);
  const complete = needs === null;
  const pill = testing ? TESTING : tested ? testPill(tested) : connectionPill(settings.status.connection, settings.status.detail);

  return <div className="sk-page mg-page">
    <PageHeader title={TEXTS.page} source={<StatusPill tone={pill.tone} detail={offText(settings.status.off)}>{pill.text}</StatusPill>}>
      <QuietButton onClick={test} disabled={!keyStored || testing}>{TEXTS.test}</QuietButton>
      <PageHeader.Divider />
      <SaveStatus save={save} />
    </PageHeader>
    <div className="sk-page-body"><div className="sk-page-column">
      {error && <p role="alert" className="sk-page-alert">{error}</p>}
      <FormGrid rows={[
        { label: TEXTS.server, id: `${base}-server`, control: <SavedField id={`${base}-server`} type="url" value={settings.server} onSave={server => send(() => workSettingsSave({ server }))} /> },
        { label: TEXTS.wake, id: `${base}-wake`, control: <SavedField id={`${base}-wake`} type="url" value={settings.wake_server} onSave={wake_server => send(() => workSettingsSave({ wake_server }))} /> },
        { label: TEXTS.key, id: `${base}-key`, control: <SecretField id={`${base}-key`} label={TEXTS.key} stored={keyStored}
          onSave={key => keyChange(() => workKeySet(key))} onRemove={() => keyChange(() => workKeyClear())} /> },
      ]} />

      <div className="mg-people">
        <ItemList title={TEXTS.photographers} count={chosen.length} selected={null} onSelect={() => undefined}
          rows={chosen.map(photographer => ({
            id: photographer.worker_id,
            title: photographer.username,
            action: { label: TEXTS.remove, name: `${TEXTS.remove} ${photographer.username}`, onClick: () => change({ photographers: chosen.filter(other => other.worker_id !== photographer.worker_id) }) },
          }))}
          add={{ label: TEXTS.add, onAdd: addOpen }} />
        {workers.state !== 'none' && <div className="mg-people-add">
          {workers.state === 'asking' && <span className="sk-spinner" aria-hidden="true" />}
          {workers.state === 'refused' && <p className="mg-note">{workers.text}</p>}
          {workers.state === 'rows' && (offered.length > 0
            ? <QuietSelect aria-label="Photographer to add" value="" onChange={add} options={offered.map(worker => ({ value: worker.worker_id, label: worker.username }))} />
            : <p className="mg-note">Every photographer in Manager is already here</p>)}
          {workers.state !== 'asking' && <QuietButton onClick={() => setWorkers({ state: 'none' })}>Cancel</QuietButton>}
        </div>}
      </div>

      <FormGrid rows={[
        { label: TEXTS.reason, id: `${base}-reason`, control: <div className="mg-field">
          {reasonOptions.length > 0 && <FieldSelect id={`${base}-reason`} value={stored?.id ?? ''} disabled={reasons.state === 'asking'}
            options={reasonOptions.map(reason => ({ value: reason.id, label: reason.name }))}
            onChange={id => { const reason = reasonOptions.find(candidate => candidate.id === id); if (reason) change({ pause_reason: { id: reason.id, name: reason.name } }); }} />}
          {reasons.state === 'refused' && <p className="mg-note">{reasons.text}</p>}
          {reasons.state === 'none' && reasonOptions.length === 0 && <p className="mg-note">{keyStored ? 'Add a photographer first' : 'Not connected'}</p>}
          {reasons.state === 'rows' && reasonOptions.length === 0 && <p className="mg-note">Manager has no pause reason for this photographer</p>}
        </div> },
        { label: TEXTS.tracking, id: `${base}-tracking`, control: <div className="mg-field-line">
          <Switch id={`${base}-tracking`} checked={settings.enabled} disabled={!complete && !settings.enabled} title={needs ?? undefined}
            onChange={enabled => change({ enabled })} />
          {needs !== null && <span className="mg-note">{needs}</span>}
        </div> },
        { label: TEXTS.idle, id: `${base}-idle`, control: <SavedField id={`${base}-idle`} narrow suffix={TEXTS.minutes} value={String(settings.idle_minutes)}
          check={text => (/^\d+$/.test(text) && Number(text) >= IDLE_MIN && Number(text) <= IDLE_MAX ? null : TEXTS.idleRange)}
          onSave={text => send(() => workSettingsSave({ idle_minutes: Number(text) }))} /> },
      ]} />

      <HeldList held={settings.held} />
    </div></div>
  </div>;
}
