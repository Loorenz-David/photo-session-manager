import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { ArrowLeft, ArrowRight, Bookmark, BookmarkCheck, Globe, LayoutGrid, Loader2, Minus, Plus, RotateCw, X } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Toaster } from '@/components/ui/sonner';
import { cn } from '@/lib/utils';
import type { FormField } from '@/services/attributes';
import type { Photo, SessionView } from '@/services/photos';
import { freshRead, reads } from '@/lib/query';
import { previewUrl } from '@/services/sessions';
import {
  askAi,
  browserStep,
  closeTab,
  openAiReview,
  putBack,
  giveUpLens,
  goTo,
  onSearchEvents,
  placeBrowser,
  putText,
  putValue,
  readSelection,
  removePage,
  savePage,
  keepLink,
  startLens,
  visualSearch,
  zoomPage,
  type AskFound,
  type AskMode,
  type LensEvent,
  type PutText,
  type SavedPage,
  type SourceField,
  type VisualMatch,
  type ZoomAction,
} from '@/services/search';
import { Thumb } from '@/features/workspace/PhotoTile';
import { orientationTransform } from '@/features/workspace/StageImage';
import { displayOrder } from '@/features/workspace/order';
import { useTheme } from '@/features/shell/ThemeToggle';
import { SelectionBar, type AskOutcome, type Selected } from './SelectionBar';
import { AnswerCard, type TabAnswer } from './AnswerCard';
import { ZoomablePhoto } from '@/components/zoom/ZoomablePhoto';

/** How often the window asks the current tab's page what is selected (ms). */
export const SELECTION_POLL_MS = 700;
/** A18: the most search tabs one window keeps open (the app refuses more too). */
export const MAX_TABS = 8;

function selectionKey(selection: Selected): string {
  return `${selection.url}\n${selection.text}`;
}

/** Whether two addresses are the same page (only the #fragment may differ). */
export function samePage(a: string, b: string): boolean {
  return a.split('#')[0] === b.split('#')[0];
}

/**
 * A15: the selection the bar keeps after one reading of the page. The selection taken stays until the owner selects
 * something else, dismisses it, or the page changes: a reading with nothing selected never drops it (the page's
 * selection goes as soon as the owner clicks into the app's own bar, e.g. to find a field or type for AI).
 * A selection too long to take is something else selected, so it replaces the one kept and its reason shows.
 */
export function keptSelection(
  current: Selected | null,
  answer: { selection: Selected | null; refused: string | null },
  dismissed: { current: string | null },
): Selected | null {
  if (answer.refused) return null;
  const next = answer.selection;
  if (!next) {
    // Nothing selected on the page any more: selecting the dismissed text again shows it again.
    dismissed.current = null;
    return current;
  }
  const key = selectionKey(next);
  if (key === dismissed.current) return current;
  return current && selectionKey(current) === key ? current : next;
}
/** How long the window waits for Google's results before it shows its own list (ms). */
export const LENS_WAIT_MS = 30_000;

/** `#/search/<session>/<photo>`: the search window's route (A12). */
export function searchRoute(hash: string): { sessionId: number; photoId: number; url?: string } | null {
  const match = hash.match(/^#\/search\/(\d+)\/(\d+)(?:\?url=([^&]+))?$/);
  return match ? { sessionId: Number(match[1]), photoId: Number(match[2]), ...(match[3] ? { url: decodeURIComponent(match[3]) } : {}) } : null;
}

/** The host of a web address, for labels. */
export function hostOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, '');
  } catch {
    return url;
  }
}

const NOT_FILLABLE = new Set(['media_list', 'reference', 'rich_text', 'money', 'rating', 'tags', 'decimal_list']);
const FIRST = /manufactur|designer|maker|brand|producer/i;

/** The fields "Put in" offers: writable fields that take text, Manufacturer and Designer (and the like) first. */
export function putFields(fields: FormField[]): FormField[] {
  const usable = fields.filter(f => f.definition.writable && !NOT_FILLABLE.has(f.definition.core_type));
  return [...usable.filter(f => FIRST.test(f.definition.label)), ...usable.filter(f => !FIRST.test(f.definition.label))];
}

type Mode = 'web' | 'list';
type Page = { url: string; title: string; loading: boolean };
type LensState = LensEvent['state'];

/**
 * A18: one search tab: the photo it searched, its own page, Google route, fallback list, page zoom and AI answer.
 * Every tab is its own page webview in the app, so its history and scroll stay as they were while another shows.
 */
export type SearchTab = {
  id: number;
  photoId: number;
  page: Page | null;
  lens: LensState | null;
  waiting: boolean;
  mode: Mode;
  matches: VisualMatch[] | null;
  matchesOrigin: 'research' | 'search' | null;
  searching: boolean;
  zoom: number;
  answer: TabAnswer | null;
};

function newTab(id: number, photoId: number): SearchTab {
  return { id, photoId, page: null, lens: 'opening', waiting: true, mode: 'web', matches: null, matchesOrigin: null, searching: false, zoom: 1, answer: null };
}

/** A18: what a tab is called in the tab strip: the site it shows, or what it is doing. */
export function tabLabel(tab: SearchTab): string {
  if (tab.mode === 'list') return 'Matches';
  if (tab.waiting || tab.lens === 'opening' || tab.lens === 'uploading') return 'Searching…';
  if (tab.lens === 'consent') return 'Google';
  if (tab.page && /^https?:/.test(tab.page.url)) {
    const host = hostOf(tab.page.url);
    return /(^|\.)google\./.test(host) ? 'Google results' : host;
  }
  return 'New search';
}

/**
 * A13: the browser area's place as sent to the app: the element's box in this page's CSS pixels,
 * which are logical points at any screen scale (never multiplied by `devicePixelRatio`), rounded
 * to whole points so the page webview never sits a fraction off.
 */
export function browserBounds(rect: { left: number; top: number; width: number; height: number }): { x: number; y: number; width: number; height: number } {
  const whole = (v: number) => (Number.isFinite(v) ? Math.round(v) : 0);
  return { x: whole(rect.left), y: whole(rect.top), width: Math.max(1, whole(rect.width)), height: Math.max(1, whole(rect.height)) };
}

function PinnedPhoto({ photo }: { photo: Photo }) {
  if (photo.adjusted_preview_path) {
    return <img src={previewUrl(photo.adjusted_preview_path)} alt="Pinned photo" className="max-h-full max-w-full object-contain" draggable={false} />;
  }
  // QP4 v9: the quick picture (the live frame at the exposure) before the camera's embedded JPEG.
  if (photo.quick_preview_path) {
    return <img src={previewUrl(photo.quick_preview_path)} alt="Pinned photo" className="max-h-full max-w-full object-contain" draggable={false} />;
  }
  if (photo.original_preview_path) {
    return (
      <img
        src={previewUrl(photo.original_preview_path)}
        alt="Pinned photo"
        className="max-h-full max-w-full object-contain"
        style={{ transform: orientationTransform(photo.orientation) }}
        draggable={false}
      />
    );
  }
  return <p className="text-xs text-muted-foreground">No preview yet</p>;
}

function lensNote(lens: LensState | null, waiting: boolean): string | null {
  if (lens === 'consent') return 'Google asks about cookies. Make your choice in the page — the search starts right after.';
  if (waiting || lens === 'opening' || lens === 'uploading') return 'Searching Google for this photo…';
  return null;
}

/**
 * The "Search this photo" window (owner corrections A12–A18): the photo pinned on the left (zoomable; pinning another
 * photo never searches by itself), and on the right search tabs, each a browser with Google's results for the photo
 * it searched, saved pages, and what is selected on the page with its actions. Each tab's page is a separate webview
 * placed over the browser area; this page never reads it except for the selected text of the current tab.
 */
export function SearchWindow({ sessionId, initialPhotoId, initialUrl }: { sessionId: number; initialPhotoId: number; initialUrl?: string }) {
  const [theme] = useTheme();
  const [view, setView] = useState<SessionView | null>(null);
  const [fields, setFields] = useState<FormField[]>([]);
  const [source, setSource] = useState<SourceField | null>(null);
  const askedPages = useRef(new Set<string>());
  const [pinnedId, setPinnedId] = useState(initialPhotoId);
  const [tabs, setTabs] = useState<SearchTab[]>([]);
  const [activeId, setActiveId] = useState<number | null>(null);
  const [pages, setPages] = useState<SavedPage[]>([]);
  const [selected, setSelected] = useState<Selected | null>(null);
  const [refused, setRefused] = useState<string | null>(null);
  // A15: the selection the owner dismissed with ✕, so the page still reporting it does not bring the bar back.
  const dismissedKey = useRef<string | null>(null);
  const browserArea = useRef<HTMLDivElement>(null);
  const searchedPhotos = useRef(new Set<number>());
  const nextTabId = useRef(1);
  const tabsRef = useRef(tabs);
  tabsRef.current = tabs;
  const activeRef = useRef(activeId);
  activeRef.current = activeId;
  const waitTimers = useRef(new Map<number, number>());

  const itemId = view?.item?.id;
  const photos = useMemo(() => {
    if (!view) return [];
    const order = displayOrder(view.photos);
    return [...order.main, ...order.unreviewed, ...order.condition];
  }, [view]);
  const photoOf = useCallback((id: number) => photos.find(p => p.id === id) ?? view?.photos.find(p => p.id === id) ?? null, [photos, view]);
  const pinned = photoOf(pinnedId);
  const active = tabs.find(t => t.id === activeId) ?? null;
  const offered = useMemo(() => putFields(fields), [fields]);
  const quick = offered.filter(f => FIRST.test(f.definition.label)).slice(0, 3);
  const rest = offered.filter(f => !quick.includes(f));

  const updateTab = useCallback((id: number, change: Partial<SearchTab> | ((tab: SearchTab) => Partial<SearchTab>)) => {
    setTabs(current => current.map(tab => (tab.id === id ? { ...tab, ...(typeof change === 'function' ? change(tab) : change) } : tab)));
  }, []);

  const stopWaiting = useCallback((id: number) => {
    window.clearTimeout(waitTimers.current.get(id));
    waitTimers.current.delete(id);
  }, []);
  useEffect(() => {
    const timers = waitTimers.current;
    return () => timers.forEach(timer => window.clearTimeout(timer));
  }, []);

  useEffect(() => {
    let alive = true;
    // CR30 (QC1): the search window reads through its own client (this webview's `windowClient()`), fresh at its open.
    void freshRead(reads.sourceField(sessionId)).then(field => { if (alive) setSource(field); }).catch(() => undefined);
    freshRead(reads.sessionView(sessionId))
      .then(next => {
        if (!alive) return;
        setView(next);
        document.title = `Search this photo — ${next.item ? `${next.item.item_type || next.item.title} · ${next.item.sku}` : ''}`;
        if (next.item) {
          void freshRead(reads.form(next.item.id)).then(form => alive && setFields(form.groups.flatMap(g => g.fields))).catch(() => undefined);
          void freshRead(reads.savedPages(next.item.id)).then(list => alive && setPages(list)).catch(() => undefined);
        }
      })
      .catch(error => toast.error(`Could not load the session: ${(error as Error).message}`));
    return () => { alive = false; };
  }, [sessionId]);

  // The browser area's place, so the current tab's page webview sits exactly over it (hidden while the list shows;
  // every other tab's page is hidden by the app). A13: CSS pixels of this page (logical points, never device
  // pixels); the app adds where this page sits in the window. Sent only when the place, tab or visibility changed.
  const lastPlace = useRef('');
  const activeMode = active?.mode;
  const place = useCallback(() => {
    const area = browserArea.current;
    if (!area || activeId === null) return;
    const bounds = browserBounds(area.getBoundingClientRect());
    const visible = activeMode === 'web';
    const key = JSON.stringify([activeId, bounds, visible]);
    if (key === lastPlace.current) return;
    lastPlace.current = key;
    void placeBrowser(sessionId, activeId, bounds, visible).catch(() => { lastPlace.current = ''; });
  }, [sessionId, activeId, activeMode]);
  const note = active ? lensNote(active.lens, active.waiting) : null;
  useLayoutEffect(() => {
    place();
    const area = browserArea.current;
    if (!area || typeof ResizeObserver === 'undefined') return;
    // The area moves when a bar above or below it appears, grows or goes (tabs, saved pages, the Google note, the
    // AI answer, the selection bar): watch every row of the browser column, not only the area.
    const observer = new ResizeObserver(() => place());
    observer.observe(area);
    const column = area.parentElement?.parentElement;
    if (column) for (const row of Array.from(column.children)) observer.observe(row);
    window.addEventListener('resize', place);
    return () => { observer.disconnect(); window.removeEventListener('resize', place); };
  }, [place, pages.length, note !== null, selected !== null, active?.answer != null, tabs.length]);

  const showList = useCallback(async (id: number, forPhoto: number) => {
    updateTab(id, { mode: 'list', searching: true, waiting: false });
    try {
      const known = await freshRead(reads.matches(sessionId)).catch(() => [] as VisualMatch[]);
      if (known.length > 0) {
        updateTab(id, { matches: known, matchesOrigin: 'research' });
      } else if (!searchedPhotos.current.has(forPhoto)) {
        searchedPhotos.current.add(forPhoto);
        const found = await visualSearch(sessionId, forPhoto);
        updateTab(id, { matches: found, matchesOrigin: 'search' });
      } else {
        updateTab(id, { matches: [] });
      }
    } catch (error) {
      updateTab(id, { matches: [] });
      toast.error(`Could not search: ${(error as Error).message}`);
    } finally {
      updateTab(id, { searching: false });
    }
  }, [sessionId, updateTab]);

  /** Google Lens for `forPhoto` in tab `id` (the tab's own page; the wait for results is per tab). */
  const runLens = useCallback(async (id: number, forPhoto: number) => {
    updateTab(id, { mode: 'web', lens: 'opening', waiting: true, photoId: forPhoto });
    stopWaiting(id);
    waitTimers.current.set(id, window.setTimeout(() => {
      waitTimers.current.delete(id);
      if (!tabsRef.current.find(t => t.id === id)?.waiting) return;
      void giveUpLens(sessionId, id, 'no results in 30 s').catch(() => undefined);
      void showList(id, forPhoto);
    }, LENS_WAIT_MS));
    try {
      await startLens(sessionId, id, forPhoto);
    } catch (error) {
      stopWaiting(id);
      updateTab(id, { waiting: false });
      toast.error(`Could not open Google: ${(error as Error).message}`);
      void showList(id, forPhoto);
    }
  }, [sessionId, showList, stopWaiting, updateTab]);

  /** A18: a search of `forPhoto` in a new tab; the tabs already open stay as they are. */
  const searchInNewTab = useCallback((forPhoto: number) => {
    if (tabsRef.current.length >= MAX_TABS) {
      toast.error(`At most ${MAX_TABS} searches can be open — close one first`);
      return;
    }
    const id = nextTabId.current++;
    setTabs(current => [...current, newTab(id, forPhoto)]);
    setActiveId(id);
    void runLens(id, forPhoto);
  }, [runLens]);

  const openUrlInNewTab = useCallback((url: string) => {
    if (tabsRef.current.length >= MAX_TABS) { toast.error(`At most ${MAX_TABS} searches can be open — close one first`); return; }
    const id = nextTabId.current++;
    setTabs(current => [...current, { ...newTab(id, pinnedId), page: { url, title: '', loading: true }, lens: 'idle', waiting: false }]);
    setActiveId(id);
    void goTo(sessionId, id, url).catch(error => toast.error(`Could not open the link: ${(error as Error).message}`));
  }, [pinnedId, sessionId]);

  // The window opens with one search of the photo it was opened on.
  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    if (initialUrl) openUrlInNewTab(initialUrl);
    else searchInNewTab(initialPhotoId);
  }, [initialPhotoId, initialUrl, openUrlInNewTab, searchInNewTab]);

  // The tabs' Google routes and pages: events name their tab. Without results in time a tab shows its own list.
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onSearchEvents(sessionId, {
      page: event => updateTab(event.tab, tab => ({
        page: {
          url: event.url,
          title: event.title ?? (tab.page && tab.page.url === event.url ? tab.page.title : ''),
          loading: event.loading,
        },
      })),
      lens: event => {
        const tab = tabsRef.current.find(t => t.id === event.tab);
        if (!tab) return;
        updateTab(event.tab, { lens: event.state });
        if (event.state === 'results' || event.state === 'consent') {
          stopWaiting(event.tab);
          updateTab(event.tab, { waiting: false });
        }
        if (event.state === 'failed') {
          stopWaiting(event.tab);
          void showList(event.tab, tab.photoId);
        }
      },
      // The main window searched another photo of this session: it is pinned and searched in a new tab.
      photo: next => {
        setPinnedId(next);
        searchInNewTab(next);
      },
      openUrl: url => openUrlInNewTab(url),
      zoom: action => { void zoomActive(action); },
    })
      .then(unlisten => { if (alive) off = unlisten; else unlisten(); })
      .catch(() => undefined);
    return () => { alive = false; off?.(); };
    // zoomActive reads the current tab through refs, so the first one is enough.
  }, [sessionId, showList, searchInNewTab, openUrlInNewTab, stopWaiting, updateTab]);

  // What is selected on the current tab's page, asked again and again while it shows (never the hidden tabs).
  useEffect(() => {
    if (activeId === null || activeMode !== 'web') return;
    let alive = true;
    const ask = () => {
      readSelection(sessionId, activeId)
        .then(answer => {
          if (!alive) return;
          setRefused(answer.refused);
          setSelected(current => keptSelection(current, answer, dismissedKey));
        })
        .catch(() => undefined);
    };
    ask();
    const timer = window.setInterval(ask, SELECTION_POLL_MS);
    return () => { alive = false; window.clearInterval(timer); };
  }, [sessionId, activeId, activeMode]);

  // A15: another page drops the selection taken from the one before (a change of #fragment is the same page).
  // A18: so does another tab.
  const pageUrl = active?.page?.url;
  useEffect(() => {
    setSelected(current => (current && (!pageUrl || !samePage(current.url, pageUrl)) ? null : current));
  }, [pageUrl, activeId]);

  function dismiss(selection: Selected) {
    dismissedKey.current = selectionKey(selection);
    setSelected(null);
  }

  async function zoomActive(action: ZoomAction) {
    const id = activeRef.current;
    const tab = tabsRef.current.find(t => t.id === id);
    if (id === null || !tab || tab.mode !== 'web') return;
    try {
      const zoom = await zoomPage(sessionId, id, tab.zoom, action);
      updateTab(id, { zoom });
    } catch (error) {
      toast.error((error as Error).message);
    }
  }

  function activate(id: number) {
    setActiveId(id);
  }

  async function close(id: number) {
    const index = tabsRef.current.findIndex(t => t.id === id);
    if (index < 0 || tabsRef.current.length <= 1) return;
    stopWaiting(id);
    const remaining = tabsRef.current.filter(t => t.id !== id);
    setTabs(remaining);
    if (activeRef.current === id) setActiveId(remaining[Math.min(index, remaining.length - 1)].id);
    await closeTab(sessionId, id).catch(() => undefined);
  }

  async function open(url: string) {
    if (activeId === null) return;
    updateTab(activeId, { mode: 'web' });
    try {
      await goTo(sessionId, activeId, url);
    } catch (error) {
      toast.error((error as Error).message);
    }
  }

  async function backToResults() {
    if (!active) return;
    if (await freshRead(reads.lens(sessionId, active.id)).catch(() => false)) {
      updateTab(active.id, { mode: 'web' });
      return;
    }
    if (active.matches) updateTab(active.id, { mode: 'list' });
    else void runLens(active.id, active.photoId);
  }

  async function saveCurrent() {
    const page = active?.page;
    if (!page || itemId === undefined) return;
    try {
      const saved = await savePage(itemId, page.url, page.title);
      setPages(current => (current.some(p => p.id === saved.id) ? current.map(p => (p.id === saved.id ? saved : p)) : [...current, saved]));
      toast.success('Page saved');
      // QC7: the save's answer is one page, not the list's shape: the item's saved pages are read again.
      void freshRead(reads.savedPages(itemId)).then(setPages).catch(() => undefined);
    } catch (error) {
      toast.error(`Could not save the page: ${(error as Error).message}`);
    }
  }

  async function unsave(saved: SavedPage) {
    try {
      await removePage(saved.id);
      setPages(current => current.filter(p => p.id !== saved.id));
    } catch (error) {
      toast.error((error as Error).message);
    }
  }

  /** A "Put in" confirmed by a toast whose Undo gives the field back what it held. */
  function confirmPut(key: string, label: string, shown: string, done: PutText) {
    toast.success(`Put in ${label}`, {
      description: shown.length > 80 ? `${shown.slice(0, 80)}…` : shown,
      action: {
        label: 'Undo',
        onClick: () => {
          putBack(sessionId, key, done.previous)
            .then(() => toast.message(done.previous === null ? `${label} is empty again` : `${label} has its previous value again`))
            .catch(error => toast.error(`Could not undo: ${(error as Error).message}`));
        },
      },
    });
  }

  function pageAddress(url: string): string { return url.split('#')[0]; }
  function keepable(url: string): boolean {
    try {
      const host = new URL(url).hostname;
      return /^https?:/.test(url) && host !== 'google.com' && !host.endsWith('.google.com')
        && host !== 'lens.google.com';
    } catch { return false; }
  }
  function alreadyHeld(url: string): boolean {
    const value = fields.find(field => field.definition.key === source?.key)?.value?.value;
    if (!value) return false;
    try {
      const parsed: unknown = JSON.parse(value);
      return (Array.isArray(parsed) ? parsed : [parsed]).some(entry => typeof entry === 'string' && pageAddress(entry) === pageAddress(url));
    } catch { return false; }
  }
  async function keepCurrent(url: string) {
    if (!source) return;
    const address = pageAddress(url);
    askedPages.current.add(address);
    try {
      const result = await keepLink(sessionId, address);
      if (result.stored) setFields(current => current.map(field => field.definition.key === source.key
        ? { ...field, value: result.stored } : field));
      if (result.outcome === 'already') { toast.message(`Already in ${source.label}`); return; }
      toast.success(`Link kept in ${source.label}`, { action: { label: 'Undo', onClick: () => {
        void putBack(sessionId, source.key, result.previous).then(() => {
          if (itemId !== undefined) void freshRead(reads.form(itemId)).then(form => setFields(form.groups.flatMap(g => g.fields)));
        }).catch(error => toast.error(`Could not undo: ${(error as Error).message}`));
      } } });
    } catch (error) { toast.error(`Could not keep the link: ${(error as Error).message}`); }
  }
  function offerLink() {
    const url = tabsRef.current.find(tab => tab.id === activeRef.current)?.page?.url;
    if (!source || !url || !keepable(url)) return;
    const address = pageAddress(url);
    if (askedPages.current.has(address) || alreadyHeld(address)) return;
    askedPages.current.add(address);
    toast.message(`Keep this page's link in ${source.label}?`, {
      action: { label: 'Keep link', onClick: () => void keepCurrent(address) },
      cancel: { label: 'No', onClick: () => undefined },
    });
  }

  /** "Put in <field>": the selected text. */
  async function put(field: FormField, selection: Selected) {
    const { key, label } = field.definition;
    try {
      confirmPut(key, label, selection.text, await putText(sessionId, key, selection.text));
      offerLink();
    } catch (error) {
      toast.error((error as Error).message);
    }
  }

  /** A18: "Put '<value>' in <field>" from an answer in words: the same write and Undo as "Put in". */
  async function putFound(found: AskFound) {
    try {
      confirmPut(found.key, found.label, found.value, await putValue(sessionId, found.key, found.value_json));
      offerLink();
    } catch (error) {
      toast.error((error as Error).message);
    }
  }

  /** "Ask AI…": the answer for the bar to show (null when the call failed; a toast says why). An answer in words is kept on its tab. */
  async function ask(selection: Selected, instruction: string, mode: AskMode): Promise<AskOutcome | null> {
    const tabId = activeId;
    try {
      const answer = await askAi(sessionId, selection, instruction, mode);
      if (mode === 'answer' && tabId !== null) {
        updateTab(tabId, { answer: { question: instruction, text: answer.answer, found: answer.found, host: hostOf(selection.url) } });
      }
      if (mode === 'suggest' && answer.suggested.length > 0) offerLink();
      return { mode, suggested: answer.suggested, notWritten: answer.not_written };
    } catch (error) {
      toast.error(`Ask AI: ${(error as Error).message}`);
      return null;
    }
  }

  const mode = active?.mode ?? 'web';
  const page = active?.page ?? null;
  const current = page?.url;
  const currentSaved = mode === 'web' && current !== undefined && pages.some(p => p.url === current);
  const canBrowse = active !== null && mode === 'web';

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-background text-foreground">
      <aside className="flex w-[380px] shrink-0 flex-col gap-3 border-r p-3">
        <div className="text-xs text-muted-foreground">
          {view?.item ? <><span className="font-semibold text-foreground">{view.item.item_type || view.item.title}</span> · {view.item.sku}</> : 'Loading…'}
        </div>
        <div className="min-h-0 flex-1 overflow-hidden rounded-md bg-muted" data-testid="pinned-photo" data-photo-id={pinned?.id}>
          {pinned ? (
            <ZoomablePhoto photoKey={pinned.id} onSearch={() => searchInNewTab(pinned.id)}>
              <PinnedPhoto photo={pinned} />
            </ZoomablePhoto>
          ) : null}
        </div>
        {photos.length > 1 && (
          <div className="flex shrink-0 gap-1.5 overflow-x-auto pb-1" aria-label="Other photos">
            {photos.map(photo => (
              <button
                key={photo.id}
                type="button"
                aria-label={`Pin photo ${photo.id}`}
                aria-pressed={photo.id === pinnedId}
                title="Pin this photo to compare (Search this photo on it searches it in a new tab)"
                onClick={() => setPinnedId(photo.id)}
                className={cn('size-14 shrink-0 overflow-hidden rounded border-2 bg-muted [&_img]:size-full [&_img]:object-cover', photo.id === pinnedId ? 'border-primary' : 'border-transparent')}
              >
                <Thumb photo={photo} />
              </button>
            ))}
          </div>
        )}
      </aside>

      <main className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-10 shrink-0 items-end gap-1 overflow-x-auto border-b bg-muted/40 px-2 pt-1.5" role="tablist" aria-label="Searches">
          {tabs.map(tab => {
            const on = tab.id === activeId;
            const photo = photoOf(tab.photoId);
            const label = tabLabel(tab);
            return (
              <div
                key={tab.id}
                data-tab={tab.id}
                className={cn(
                  'group relative flex h-8 max-w-[220px] min-w-[120px] shrink-0 items-center gap-1.5 rounded-t-lg border border-b-0 pr-1 pl-1.5 text-xs transition-colors',
                  on ? 'z-10 -mb-px border-border bg-background font-medium text-foreground' : 'border-transparent text-muted-foreground hover:bg-background/60 hover:text-foreground',
                )}
              >
                <button type="button" role="tab" aria-selected={on} aria-label={`Search ${label}`} title={tab.page?.title || label} onClick={() => activate(tab.id)} className="flex min-w-0 flex-1 items-center gap-1.5 text-left">
                  <span className="size-5 shrink-0 overflow-hidden rounded-[4px] bg-muted [&_img]:size-full [&_img]:object-cover" aria-hidden>
                    {photo ? <Thumb photo={photo} /> : null}
                  </span>
                  {tab.waiting || tab.page?.loading ? <Loader2 className="size-3 shrink-0 animate-spin" aria-hidden /> : null}
                  <span className="truncate">{label}</span>
                </button>
                {tabs.length > 1 && (
                  <button
                    type="button"
                    aria-label={`Close search ${label}`}
                    title="Close this search"
                    onClick={() => void close(tab.id)}
                    className={cn('flex size-5 shrink-0 items-center justify-center rounded-md hover:bg-muted', on ? 'opacity-70 hover:opacity-100' : 'opacity-0 group-hover:opacity-70')}
                  >
                    <X className="size-3" />
                  </button>
                )}
              </div>
            );
          })}
          {pinned && (
            <Button variant="ghost" size="icon-sm" className="mb-0.5 shrink-0" aria-label="New search of the pinned photo" title="Search the pinned photo in a new tab" onClick={() => searchInNewTab(pinned.id)}>
              <Plus />
            </Button>
          )}
        </div>

        <div className="flex h-12 shrink-0 items-center gap-2 border-b px-2">
          <div className="flex shrink-0 items-center rounded-lg bg-muted/70 p-0.5">
            <Button variant="ghost" size="icon-sm" aria-label="Back" title="Back" disabled={!active} onClick={() => active && void browserStep(sessionId, active.id, 'back').catch(() => undefined)}><ArrowLeft /></Button>
            <Button variant="ghost" size="icon-sm" aria-label="Forward" title="Forward" disabled={!active} onClick={() => active && void browserStep(sessionId, active.id, 'forward').catch(() => undefined)}><ArrowRight /></Button>
            <Button variant="ghost" size="icon-sm" aria-label="Reload" title="Reload" disabled={!active} onClick={() => active && void browserStep(sessionId, active.id, 'reload').catch(() => undefined)}><RotateCw /></Button>
          </div>
          <Button variant="secondary" size="sm" title="Back to this tab's results" disabled={!active} onClick={() => void backToResults()}><LayoutGrid /> Results</Button>
          <div className="flex h-8 min-w-0 flex-1 items-center gap-2 rounded-full bg-muted/60 px-3 text-xs" title={current} data-testid="address">
            {page?.loading && mode === 'web' ? <Loader2 className="size-3.5 shrink-0 animate-spin text-muted-foreground" /> : <Globe className="size-3.5 shrink-0 text-muted-foreground" />}
            <span className="min-w-0 truncate">
              {mode === 'list'
                ? <span className="text-muted-foreground">Matches for this photo</span>
                : page
                  ? <><span className="font-semibold">{hostOf(page.url)}</span>{page.title ? <span className="text-muted-foreground"> — {page.title}</span> : null}</>
                  : <span className="text-muted-foreground">…</span>}
            </span>
          </div>
          <div className="flex shrink-0 items-center rounded-lg bg-muted/70 p-0.5" role="group" aria-label="Page zoom">
            <Button variant="ghost" size="icon-sm" aria-label="Zoom out" title="Zoom out (⌘−)" disabled={!canBrowse} onClick={() => void zoomActive('out')}><Minus /></Button>
            <button
              type="button"
              className="h-7 min-w-12 rounded-md px-1 text-xs font-medium tabular-nums hover:bg-background disabled:opacity-50"
              aria-label="Actual size"
              title="Actual size (⌘0)"
              disabled={!canBrowse}
              onClick={() => void zoomActive('reset')}
              data-testid="zoom-level"
            >
              {Math.round((active?.zoom ?? 1) * 100)}%
            </button>
            <Button variant="ghost" size="icon-sm" aria-label="Zoom in" title="Zoom in (⌘+)" disabled={!canBrowse} onClick={() => void zoomActive('in')}><Plus /></Button>
          </div>
          {currentSaved ? (
            <Button variant="secondary" size="sm" disabled title="This page is saved"><BookmarkCheck /> Saved</Button>
          ) : (
            <Button variant="outline" size="sm" title="Keep this page for this item" disabled={mode !== 'web' || !page || !/^https?:/.test(page.url)} onClick={() => void saveCurrent()}><Bookmark /> Save page</Button>
          )}
          {source && <Button variant="outline" size="sm" disabled={!page || !keepable(page.url)}
            title={!page || !keepable(page.url) ? 'Open a page to keep its link' : `Keep this page's link in ${source.label}`}
            onClick={() => page && void keepCurrent(page.url)}>Keep link</Button>}
        </div>

        {pages.length > 0 && (
          <div className="flex h-10 shrink-0 items-center gap-1.5 overflow-x-auto border-b px-2" aria-label="Saved pages">
            <span className="shrink-0 px-1 text-[11px] font-medium tracking-wide text-muted-foreground uppercase">Saved</span>
            {pages.map(saved => {
              const on = mode === 'web' && current === saved.url;
              return (
                <div
                  key={saved.id}
                  data-active={on || undefined}
                  className={cn(
                    'group flex h-7 max-w-[240px] shrink-0 items-center rounded-full border pr-0.5 pl-2.5 text-xs transition-colors',
                    on ? 'border-transparent bg-foreground text-background' : 'bg-background hover:bg-muted',
                  )}
                >
                  <button type="button" className="min-w-0 truncate text-left" title={`${saved.title ? `${saved.title}\n` : ''}${saved.url}`} onClick={() => void open(saved.url)}>
                    <span className="font-semibold">{hostOf(saved.url)}</span>
                    {saved.title ? <span className={on ? 'opacity-70' : 'text-muted-foreground'}> · {saved.title}</span> : null}
                  </button>
                  <button
                    type="button"
                    aria-label={`Remove saved page ${hostOf(saved.url)}`}
                    title="Remove from saved"
                    className="ml-1 flex size-5 shrink-0 items-center justify-center rounded-full opacity-60 group-hover:opacity-100 hover:bg-current/15"
                    onClick={() => void unsave(saved)}
                  >
                    <X className="size-3" />
                  </button>
                </div>
              );
            })}
          </div>
        )}

        {note && mode === 'web' && (
          <div className="flex h-9 shrink-0 items-center gap-2 border-b bg-(--ai-muted)/50 px-3 text-xs text-(--ai-foreground)" role="status">
            {active?.lens === 'consent' ? null : <Loader2 className="size-3.5 shrink-0 animate-spin" />}
            {note}
          </div>
        )}

        <div className="relative min-h-0 flex-1">
          {/* The current tab's page webview is placed exactly over this area. */}
          <div ref={browserArea} className="absolute inset-0" data-testid="browser-area" />
          {active && mode === 'list' && (
            <div className="absolute inset-0 overflow-y-auto p-4" data-testid="match-list">
              {active.searching ? (
                <p className="flex items-center gap-2 text-sm text-muted-foreground"><Loader2 className="size-4 animate-spin" /> Looking for matches…</p>
              ) : (
                <>
                  <p className="mb-3 text-xs text-muted-foreground">
                    {active.matchesOrigin === 'research' ? 'Google could not be used here. These are the matches research found for this item.' : 'Google could not be used here. These are visual matches for the photo.'}{' '}
                    <button type="button" className="underline" onClick={() => void runLens(active.id, active.photoId)}>Try Google again</button>
                  </p>
                  {active.matches && active.matches.length === 0 && <p className="text-sm text-muted-foreground">No matches.</p>}
                  <div className="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-3">
                    {(active.matches ?? []).map(match => (
                      <button key={match.url} type="button" onClick={() => void open(match.url)} className="flex flex-col gap-1 rounded-lg border p-2 text-left shadow-(--shadow-sm) transition-colors hover:bg-muted">
                        {match.thumbnail ? <img src={match.thumbnail} alt="" className="aspect-square w-full rounded-md object-cover" /> : <div className="aspect-square w-full rounded-md bg-muted" />}
                        <span className="line-clamp-2 text-xs font-semibold">{match.title || hostOf(match.url)}</span>
                        <span className="truncate text-[11px] text-muted-foreground">{match.source || hostOf(match.url)}</span>
                      </button>
                    ))}
                  </div>
                </>
              )}
            </div>
          )}
        </div>

        <div className="shrink-0 bg-(--stage)/40 pt-2 empty:hidden">
          {active?.answer && (
            <AnswerCard answer={active.answer} onPut={found => void putFound(found)} onDismiss={() => updateTab(active.id, { answer: null })} />
          )}
        </div>
        <SelectionBar
          selected={selected}
          refused={refused}
          quick={quick}
          rest={rest}
          onPut={put}
          onAsk={ask}
          onDismiss={dismiss}
          onOpenReview={() => void openAiReview(sessionId).catch(error => toast.error((error as Error).message))}
        />
      </main>
      {/* Toasts sit over the photo panel: anything drawn over the page area would be hidden under the page. */}
      <Toaster theme={theme} position="bottom-left" offset={12} visibleToasts={3} closeButton />
    </div>
  );
}
