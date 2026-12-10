import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  DangerTextButton, Dialog, Menu, PageHeader, QuietButton, QuietSelect, SaveStatus, UndoButton, useSaveStatus, useUndoStack, type MenuItem,
} from '@/components/settings-kit';
import { freshRead, qk, reads, useWindowQuery, windowClient, writeAnswer } from '@/lib/query';
import {
  dimensionGuideLineRemove, dimensionGuideLineSet, dimensionGuideLineSumAdd, dimensionGuideReferenceRemove, dimensionGuideSetLeaveOut, dimensionGuideSetLineSet,
  dimensionGuideSetLineSumAdd, dimensionGuideSetRestore, dimensionGuideSetViewAdd, dimensionGuideSetViewUpdate, dimensionGuideViewAdd,
  dimensionGuideViewRemove, dimensionGuideViewUpdate, dimensionGuideViewsReorder, type DimensionGuide, type GuideSetView, type GuideShot,
} from '@/services/dimensionGuide';
import {
  viewDraftAdd, viewDraftRemove, viewDraftUpdate, viewExampleMake, viewExampleUse, type ExampleSource, type LineDraft, type ViewExample,
} from '@/services/viewSetup';
import { inverseOfViews, type GuideCommands, type ViewsChange } from './guideUndo';
import { NewViewDialog, type NewView } from './NewViewDialog';
import { ShotSelect } from './ShotSelect';
import { ViewCanvas, type Showing } from './ViewCanvas';
import { exampleReason, type GuideView } from './words';

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}

/** What the page shows when a change's turn comes: the guide being edited (the Original's, or the open set's effective
 *  one), the view, the set and the view's drafts. */
export type Now = { guide: DimensionGuide; view: GuideView | null; set: GuideSetView | null; drafts: LineDraft[] };

/** What a change answers: its inverse (UD.4: a change `guideUndo.ts` inverts, or the inverse itself), `'clear'` for a
 *  change that cannot be undone (UD.5), or nothing (nothing changed). */
export type Outcome = ViewsChange | (() => Promise<void>) | 'clear' | null;

/** A change's step: the commands of one change of the page, run when its turn comes. `moveTo` opens another view as
 *  part of the change (a view just created): the change then belongs to that view's undo stack. */
export type Step = (now: Now, at: { moveTo: (viewId: number) => void }) => Promise<Outcome>;

/** One change of the page: tracked by the save status, undoable as its step answers. */
export type Change = (label: string, step: Step) => void;

/**
 * Settings → Dimensions → a view (book 08E VA-D7–VA-D10, VA-D14, VA-D16, VA-D19; master_plan_settings.md §4.2, §5 EX,
 * UD): one view of an item type's guide on the Settings kit. The header names the view (click to rename), its shot by
 * its photo, the set being edited when the type's template has sets, and "⋯" (move, remove, the kept drawing; in a set:
 * leave out, the Original's shot, bring back); the stage shows the view's example drawing (`ViewCanvas`). Always saved (VA-D3): every change is a
 * step of existing commands followed by the header's save status, with its inverse on the page's undo stack
 * (`guideUndo.ts`); a paid action, a confirmed removal and another item type, set or view clear the stack (UD.5).
 * "+ New view" in the drawer opens the New view dialog here; the view shown stays behind it.
 */
export function ViewsPage({ itemType, viewId, setId = null, newView = false, onNewViewOpened, onView, onSet, onOpenTemplates }: {
  /** The item type from the drawer's scope picker; empty when no type has a template. */
  itemType: string;
  /** The view the drawer asked for; `null` is the guide's first view. */
  viewId: number | null;
  /** The open set; `null` is the Original. */
  setId?: number | null;
  /** The drawer's "+ New view" was clicked: the page opens its dialog and says so (`onNewViewOpened`). */
  newView?: boolean;
  onNewViewOpened?: () => void;
  /** The page opened another view itself (one it created): the drawer marks its row. */
  onView?: (viewId: number) => void;
  /** The header's "Set" select asks for another set (`null`: the Original). */
  onSet?: (setId: number | null) => void;
  /** "Shooting templates": the page asks the shell for that category. */
  onOpenTemplates?: () => void;
}) {
  const save = useSaveStatus();
  const undo = useUndoStack(save);
  const typed = itemType !== '';
  const inSet = setId !== null;
  // Read again at each open and each choice of a type (they follow the template).
  const guideRead = useWindowQuery({ ...reads.dimensionGuide(itemType), enabled: typed, staleTime: 0 });
  const groups = useWindowQuery({ ...reads.dimensionShots(itemType), enabled: typed, staleTime: 0 }).data;
  const templateId = useWindowQuery({ ...reads.templates(), enabled: typed }).data?.find(summary => summary.item_type === itemType)?.id;
  const rulesRead = useWindowQuery({ ...reads.rules(templateId ?? 0), enabled: typed && templateId !== undefined });
  const sets = useMemo(() => rulesRead.data ?? [], [rulesRead.data]);
  const setRead = useWindowQuery({ ...reads.dimensionSet(itemType, setId ?? 0), enabled: typed && inSet, staleTime: 0 });
  const original = guideRead.data ?? null;
  const setView = inSet ? setRead.data ?? null : null;
  // The guide being edited: the Original, or the open set's effective guide (GS.2).
  const shown = inSet ? setView?.guide ?? null : original;

  // The view shown: the drawer's, until the page opens one itself (a view it created).
  const [opened, setOpened] = useState<{ asked: number | null; id: number | null }>({ asked: viewId, id: viewId });
  if (opened.asked !== viewId) setOpened({ asked: viewId, id: viewId });
  const currentId = opened.asked === viewId ? opened.id : viewId;
  const view = shown?.views.find(candidate => candidate.id === currentId) ?? shown?.views[0] ?? null;
  const container = view?.container_id ?? null;
  const exampleRead = useWindowQuery({ ...reads.viewExample(view?.id ?? 0, container ?? 0), enabled: view !== null && container !== null, staleTime: 0 });
  const example = view !== null && container !== null ? exampleRead.data : null;
  // EX.2: the free drawings on offer, asked only while the view's shot has no example.
  const sources = useWindowQuery({ ...reads.viewExampleSources(itemType, view?.id ?? 0, container ?? 0), enabled: view !== null && container !== null && example === null, staleTime: 0 }).data ?? [];
  const [showing, setShowing] = useState<Showing>('drawing');
  const [removing, setRemoving] = useState<GuideView | null>(null);

  const [error, setError] = useState<string | null>(null);
  const [dialog, setDialog] = useState(false);

  // What the Mac last answered: a change is built from it when its turn comes.
  const latest = useRef<DimensionGuide | null>(original);
  latest.current = original;
  const latestSet = useRef<GuideSetView | null>(setView);
  latestSet.current = setView;
  const viewNow = useRef<number | null>(view?.id ?? null);
  viewNow.current = view?.id ?? null;

  // UD.5: the stack belongs to one item type, one set and one view. `scope` is where the page is; `settled` the scope
  // the stack was last cleared for (a view the page opens itself is settled at once, so its first entry stays).
  const keyOf = useCallback((id: number | null) => `${itemType}|${setId ?? ''}|${id ?? ''}`, [itemType, setId]);
  const scopeKey = keyOf(view?.id ?? null);
  const scope = useRef(scopeKey);
  scope.current = scopeKey;
  const settled = useRef(scopeKey);
  const { clear } = undo;
  const leave = useCallback(() => {
    clear();
    setError(null);
    setShowing('drawing');
    setRemoving(null);
  }, [clear]);
  useEffect(() => {
    if (settled.current === scopeKey) return;
    settled.current = scopeKey;
    leave();
  }, [scopeKey, leave]);
  // A set deleted in Shooting templates while it was open here: back to the Original.
  const setGone = inSet && rulesRead.data !== undefined && !rulesRead.data.some(rule => rule.id === setId);
  useEffect(() => { if (setGone) onSet?.(null); }, [setGone, onSet]);
  // The drawer's "+ New view".
  useEffect(() => {
    if (!newView) return;
    setDialog(true);
    onNewViewOpened?.();
  }, [newView, onNewViewOpened]);

  const turns = useRef<Promise<unknown>>(Promise.resolve());
  const inTurn = useCallback(<T,>(step: () => Promise<T>): Promise<T> => {
    const result = turns.current.then(step, step);
    turns.current = result.catch(() => undefined);
    return result;
  }, []);
  const show = useCallback((next: DimensionGuide) => {
    latest.current = next;
    // QC7: the answered guide is the kept one (the drawer's rows follow it); the lines on the example follow the guide.
    writeAnswer(qk.dimensionGuide(next.item_type), next);
    void windowClient().invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'lines' });
    setError(null);
  }, []);
  const showSet = useCallback((next: GuideSetView) => {
    latestSet.current = next;
    writeAnswer(qk.dimensionSet(next.guide.item_type, next.set_id), next);
    void windowClient().invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'lines' });
    setError(null);
  }, []);
  const showExample = useCallback((next: ViewExample) => {
    writeAnswer(qk.viewExample(next.view_id, next.container_id), next);
    if (next.state !== 'ready') return;
    // EX.7: a new drawing has another outline, and the guide's lines land elsewhere on it.
    const client = windowClient();
    void client.invalidateQueries({ queryKey: qk.viewOutline(next.view_id, next.container_id), exact: true });
    void client.invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'lines' && query.queryKey[2] === next.view_id });
  }, []);
  const draftsOf = useCallback((id: number) => windowClient().getQueryData<LineDraft[]>(qk.viewDrafts(id, setId)) ?? [], [setId]);

  /** The page's commands (`guideUndo.ts` `GuideCommands`): the Original's, or the open set's (GS.3). */
  const commands = useMemo<GuideCommands>(() => {
    const ofOriginal = (answer: Promise<DimensionGuide>) => answer.then(next => { show(next); return next; });
    const ofSet = (answer: Promise<GuideSetView>) => answer.then(next => { showSet(next); return next.guide; });
    const drafts = (id: number, next: (drafts: LineDraft[]) => LineDraft[]) => { writeAnswer(qk.viewDrafts(id, setId), next(draftsOf(id))); };
    return {
      guide: () => (setId === null ? latest.current : latestSet.current?.guide ?? null),
      viewAdd: (name, containerId, detailOf) => (setId === null
        ? ofOriginal(dimensionGuideViewAdd(itemType, name, containerId, detailOf)) : ofSet(dimensionGuideSetViewAdd(setId, name, containerId, detailOf))),
      viewUpdate: (id, name, containerId) => (setId === null
        ? ofOriginal(dimensionGuideViewUpdate(id, name, containerId)) : ofSet(dimensionGuideSetViewUpdate(setId, id, name, containerId))),
      viewDrop: id => (setId === null ? ofOriginal(dimensionGuideViewRemove(id)) : ofSet(dimensionGuideSetLeaveOut(setId, 'view', id))),
      viewsReorder: ids => ofOriginal(dimensionGuideViewsReorder(itemType, ids)),
      lineSet: (id, dimensionId, spec) => (setId === null
        ? ofOriginal(dimensionGuideLineSet(id, dimensionId, spec)) : ofSet(dimensionGuideSetLineSet(setId, id, dimensionId, spec))),
      lineSumAdd: (id, dimensionIds) => (setId === null
        ? ofOriginal(dimensionGuideLineSumAdd(id, dimensionIds)) : ofSet(dimensionGuideSetLineSumAdd(setId, id, dimensionIds))),
      lineDrop: id => (setId === null ? ofOriginal(dimensionGuideLineRemove(id)) : ofSet(dimensionGuideSetLeaveOut(setId, 'line', id))),
      lineRestore: id => ofSet(dimensionGuideSetRestore(setId ?? 0, 'line', id)),
      draftAdd: async (id, draft) => {
        const added = await viewDraftAdd(id, setId, draft);
        drafts(id, all => [...all, added]);
        return added;
      },
      draftUpdate: async (id, patch) => {
        const next = await viewDraftUpdate(id, patch);
        drafts(next.view_id, all => all.map(draft => (draft.id === id ? next : draft)));
        return next;
      },
      draftRemove: async id => {
        await viewDraftRemove(id);
        if (viewNow.current !== null) drafts(viewNow.current, all => all.filter(draft => draft.id !== id));
      },
    };
  }, [draftsOf, itemType, setId, show, showSet]);

  /**
   * UD.1, UD.4: one change. Its step runs when its turn comes, from what the Mac last answered; the save status follows
   * it (a failed one can be retried). What the step answers goes on the undo stack, or clears it (UD.5). A change
   * whose turn comes after the page left its item type, set or view is not made and is not reported as saved.
   */
  const change = useCallback<Change>((label, step) => {
    let asked = scope.current;
    const at = {
      moveTo: (id: number) => {
        asked = keyOf(id);
        scope.current = asked;
        settled.current = asked;
        leave();
        setOpened(current => ({ ...current, id }));
        onView?.(id);
      },
    };
    const fail = (cause: unknown): never => { setError(message(cause)); throw cause; };
    const attempt = () => inTurn(async () => {
      if (asked !== scope.current) throw new Error('The page moved on before this change was saved.');
      const guide = commands.guide();
      if (!guide) return;
      const now: Now = { guide, view: guide.views.find(candidate => candidate.id === viewNow.current) ?? null, set: latestSet.current, drafts: viewNow.current === null ? [] : draftsOf(viewNow.current) };
      const outcome = await step(now, at).catch(fail);
      if (asked !== scope.current || outcome === null) return;
      let inverse: (() => Promise<void>) | null = null;
      try {
        inverse = outcome === 'clear' ? null : typeof outcome === 'function' ? outcome : inverseOfViews(outcome, guide, commands);
      } catch {
        // No inverse can be built from what was shown: the change stays, the history goes (UD.5).
      }
      if (inverse) { const run = inverse; undo.push({ label, undo: () => inTurn(() => run().catch(fail)) }); } else undo.clear();
    });
    save.track(attempt(), attempt);
  }, [commands, draftsOf, inTurn, keyOf, leave, onView, save, undo]);

  if (!typed) return <div className="sk-page">
    <PageHeader title="Views" />
    <div className="sk-page-body"><div className="sk-page-column">
      <p className="sk-page-lead">Make a shooting template first.</p>
      <div><QuietButton onClick={onOpenTemplates}>Shooting templates</QuietButton></div>
    </div></div>
  </div>;

  /**
   * EX.4: the example drawing of a view's shot is made (about 3¢): a paid action, so the undo stack is cleared (UD.5).
   * A call refused before it starts (no key, the day's limit, offline) leaves a ready drawing as it is and says why.
   */
  const makeExample = (id: number, containerId: number) => change('Make the example drawing', async () => {
    const answered = await viewExampleMake(id, containerId);
    const kept = windowClient().getQueryData<ViewExample | null>(qk.viewExample(id, containerId));
    if (answered.state === 'failed' && kept?.state === 'ready') {
      setError(`The example drawing could not be made: ${exampleReason(answered.reason)}`);
      return null;
    }
    showExample(answered);
    return 'clear';
  });
  /** EX.3: a free drawing becomes the view's example. */
  const useExample = (id: number, containerId: number, source: ExampleSource) => change('Use a drawing as the example', async () => {
    showExample(await viewExampleUse(id, containerId, source));
    return null;
  });
  /** VA-D9: the view is added, the page opens it, and its example drawing is made (or a free one used). */
  const create = (asked: NewView) => {
    setDialog(false);
    change('Add a view', async (now, at) => {
      const known = new Set(now.guide.views.map(candidate => candidate.id));
      const added = (await commands.viewAdd(asked.name, asked.containerId, asked.detailOf)).views.find(candidate => !known.has(candidate.id));
      if (!added) return null;
      at.moveTo(added.id);
      if (asked.source) useExample(added.id, asked.containerId, asked.source);
      else makeExample(added.id, asked.containerId);
      return asked.source ? { kind: 'view_added', viewId: added.id } : 'clear';
    });
  };

  // The shots a view of this guide can use: in the Original every set's (a view may use a shot a set added, GS.4), in
  // a set that set's.
  const shots: GuideShot[] = [];
  for (const group of groups ?? []) {
    if (inSet && group.set_id !== setId) continue;
    for (const shot of group.shots) if (!shots.some(other => other.container_id === shot.container_id)) shots.push(shot);
  }
  const readError = guideRead.error ?? (inSet ? setRead.error : null) ?? exampleRead.error;
  const markOf = (entity: 'view' | 'line' | 'dimension', id: number) => setView?.marks.find(mark => mark.entity === entity && mark.id === id)?.mark ?? null;
  const viewMark = view ? markOf('view', view.id) : null;
  const shot = container === null ? null : shots.find(candidate => candidate.container_id === container)
    ?? (groups ?? []).flatMap(group => group.shots).find(candidate => candidate.container_id === container) ?? null;

  /** UD.6: the view's name (in a set only a view the set added is named here, GS.3). */
  const rename = (name: string) => change('Rename the view', async now => {
    if (!now.view || now.view.name === name) return null;
    await commands.viewUpdate(now.view.id, name, now.view.container_id);
    return { kind: 'view_update', viewId: now.view.id };
  });
  /**
   * VA-D9, EX.6: the view is drawn from another shot. A shot the view already has a drawing of costs nothing and can
   * be undone; one it has none of (or a failed one) gets its example made, which is paid.
   */
  const changeShot = (containerId: number | null) => change('Change the shot', async now => {
    const current = now.view;
    if (!current || current.container_id === containerId) return null;
    await commands.viewUpdate(current.id, current.name, containerId);
    if (containerId === null) return { kind: 'view_update', viewId: current.id };
    const kept = await freshRead(reads.viewExample(current.id, containerId));
    if (kept && kept.state !== 'failed') return { kind: 'view_update', viewId: current.id };
    makeExample(current.id, containerId);
    return 'clear';
  });
  const move = (delta: -1 | 1) => change('Move the view', async now => {
    const ids = now.guide.views.map(candidate => candidate.id);
    const from = now.view ? ids.indexOf(now.view.id) : -1;
    const to = from + delta;
    if (from < 0 || to < 0 || to >= ids.length) return null;
    ids.splice(to, 0, ids.splice(from, 1)[0]);
    await commands.viewsReorder(ids);
    return { kind: 'views_order' };
  });
  /** VA-D19: the view goes, with its lines and its drawings on pieces; confirmed in the dialog, so not undoable (UD.5). */
  const remove = (target: GuideView) => change('Remove the view', async () => {
    await commands.viewDrop(target.id);
    return 'clear';
  });
  const forgetReference = () => change('Remove the kept drawing', async now => {
    if (!now.view) return null;
    show(await dimensionGuideReferenceRemove(now.view.id));
    return 'clear';
  });
  /** GS.3: the set's change of the view is cleared (its shot is the Original's again), or a left-out view comes back. */
  const restoreView = (id: number, undoable: boolean) => change('Use the Original', async () => {
    showSet(await dimensionGuideSetRestore(setId ?? 0, 'view', id));
    return undoable ? { kind: 'view_update', viewId: id } : 'clear';
  });

  const actions: (MenuItem & { run: () => void })[] = [];
  if (view && !inSet) {
    const at = shown?.views.findIndex(candidate => candidate.id === view.id) ?? 0;
    actions.push({ id: 'earlier', label: 'Move earlier', disabled: at <= 0, run: () => move(-1) });
    actions.push({ id: 'later', label: 'Move later', disabled: at >= (shown?.views.length ?? 0) - 1, run: () => move(1) });
    if (shown?.references.some(reference => reference.view_id === view.id)) actions.push({ id: 'reference', label: 'Remove the kept drawing', run: forgetReference });
    actions.push({ id: 'remove', label: 'Remove view', run: () => setRemoving(view) });
  }
  if (inSet) {
    if (view && viewMark === 'changed') actions.push({ id: 'original-shot', label: "Use the Original's shot", run: () => restoreView(view.id, true) });
    if (view) actions.push({ id: 'leave-out', label: 'Leave out of this set', run: () => remove(view) });
    for (const gone of setView?.left_out.views ?? []) actions.push({ id: `back-${gone.id}`, label: `Bring back ${gone.name}`, run: () => restoreView(gone.id, false) });
  }
  // The header's select offers the shots of the guide being edited, and the view's own shot when it is another set's.
  const offered = shot && !shots.some(candidate => candidate.container_id === shot.container_id) ? [...shots, shot] : shots;

  return <div className="sk-page sk-views-page">
    <PageHeader title={view?.name ?? 'Views'} onRename={view && (!inSet || viewMark === 'added') ? rename : undefined}
      source={view ? <ShotSelect shots={offered} value={container} allowNone={!inSet} onChange={changeShot} /> : undefined}>
      {sets.length > 0 && <>
        <QuietSelect aria-label="Set" value={setId === null ? '' : String(setId)}
          options={[{ value: '', label: 'Original' }, ...sets.map(rule => ({ value: String(rule.id), label: rule.display_name }))]}
          onChange={value => onSet?.(value === '' ? null : Number(value))} />
        <PageHeader.Divider />
      </>}
      {actions.length > 0 && <>
        <Menu trigger="⋯" aria-label="View actions" items={actions.map(({ id, label, disabled }) => ({ id, label, disabled }))}
          onSelect={id => actions.find(action => action.id === id)?.run()} />
        <PageHeader.Divider />
      </>}
      <UndoButton stack={undo} />
      <SaveStatus save={save} />
    </PageHeader>
    {(error ?? readError) && <p role="alert" className="sk-page-alert sk-views-alert">{error ?? message(readError)}</p>}
    <div className="sk-views-body">
      <div className="sk-views-main">
        {shown && !view && <div className="sk-views-none">
          <p className="sk-page-lead">No view yet. A view is one drawing of the piece, made from one shot of the template.</p>
          <div><QuietButton onClick={() => setDialog(true)}>+ New view</QuietButton></div>
        </div>}
        {view && <ViewCanvas view={view} shot={shot} example={example} sources={sources} showing={showing} onShowing={setShowing}
          onMake={() => { if (container !== null) makeExample(view.id, container); }}
          onUse={source => { if (container !== null) useExample(view.id, container, source); }} />}
      </div>
    </div>
    <Dialog open={removing !== null} onOpenChange={open => { if (!open) setRemoving(null); }} title={`Remove ${removing?.name ?? ''}?`}
      footer={<>
        <QuietButton onClick={() => setRemoving(null)}>Cancel</QuietButton>
        <DangerTextButton onClick={() => { const target = removing; setRemoving(null); if (target) remove(target); }}>Remove</DangerTextButton>
      </>}>
      <p>Its drawings on pieces go too.</p>
    </Dialog>
    <NewViewDialog open={dialog} onClose={() => setDialog(false)} itemType={itemType} shots={shots} views={shown?.views ?? []} onCreate={create} />
  </div>;
}
