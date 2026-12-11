import { createContext, useContext, useEffect, useRef, useSyncExternalStore, type ReactNode } from 'react';

export type AssistantItem = { id: string; name: string; state: 'question' | 'proposed' | 'unplaced'; at: number };

/** What a page tells the app-wide Assistant (AS.2, MC-VA5). */
export type Registration = {
  /** Shown beside "✦ Assistant" ("Dimensions · flat front"). */
  contextLabel: string;
  /** What the assistant can do on this page; shown when nothing is selected. */
  emptyText: string;
  /** Why the assistant cannot run now (replaces `emptyText`), or null. */
  unavailable: string | null;
  /** The items that wait for the owner (the badge counts them; the newest is the pill). */
  pending: AssistantItem[];
  /** The page's selected item, or null. */
  selection: string | null;
  /** Selects an item on the page (the pill does this). */
  select: (itemId: string) => void;
  renderSubject: (itemId: string) => ReactNode;
  renderBody: (itemId: string | null) => ReactNode;
  /** The page holds something Esc lets go of before the card folds (an armed measurement, a selected line: VA-D18):
   *  while true, the Assistant leaves Esc to the page. */
  layer?: boolean;
};

export type AssistantEntry = { page: string; order: number; registration: Registration };
export type AssistantState = { entries: AssistantEntry[]; open: boolean };

type Store = {
  subscribe: (listener: () => void) => () => void;
  snapshot: () => AssistantState;
  register: (page: string, registration: Registration) => () => void;
  update: (page: string, registration: Registration) => void;
  setOpen: (open: boolean) => void;
};

const EMPTY: AssistantState = { entries: [], open: false };

/** Nothing of a registration changed (its parts are compared, not the object: a page builds a new one each render). */
function same(a: Registration, b: Registration): boolean {
  if (a === b) return true;
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]) as Set<keyof Registration>;
  for (const key of keys) {
    if (key === 'pending') {
      if (a.pending.length !== b.pending.length || a.pending.some((item, index) => item !== b.pending[index])) return false;
    } else if (a[key] !== b[key]) return false;
  }
  return true;
}

function createStore(): Store {
  let state = EMPTY;
  let order = 0;
  const listeners = new Set<() => void>();
  const set = (next: AssistantState) => { state = next; for (const listener of listeners) listener(); };
  return {
    subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
    snapshot: () => state,
    register(page, registration) {
      order += 1;
      const entry: AssistantEntry = { page, order, registration };
      set({ ...state, entries: [...state.entries.filter(other => other.page !== page), entry] });
      return () => {
        if (!state.entries.some(other => other.order === entry.order)) return;
        const entries = state.entries.filter(other => other.order !== entry.order);
        // The last page left: the next one starts folded.
        set({ entries, open: entries.length === 0 ? false : state.open });
      };
    },
    update(page, registration) {
      const current = state.entries.find(entry => entry.page === page);
      if (!current || same(current.registration, registration)) return;
      set({ ...state, entries: state.entries.map(entry => entry === current ? { ...entry, registration } : entry) });
    },
    setOpen(open) { if (state.open !== open) set({ ...state, open }); },
  };
}

/** The window's one assistant state (AS.1: one window, one Assistant). */
const windowStore = createStore();
const StoreContext = createContext<Store | null>(null);

/** Wraps every route (App.tsx): pages below it can register with the window's Assistant, and `<Assistant />` below it
 *  shows them. */
export function AssistantProvider({ children }: { children: ReactNode }) {
  return <StoreContext.Provider value={windowStore}>{children}</StoreContext.Provider>;
}

/** Registers a page with the window's Assistant from outside React; the answer unregisters it (MC-VA5: "Pages
 *  unregister when left"). A page already registered under this name is replaced. */
export function registerAssistant(page: string, registration: Registration): () => void {
  return windowStore.register(page, registration);
}

/** Registers the page while it is mounted and keeps the registration current on every render; `null` registers
 *  nothing (a page whose assistant is not built yet, VA-D6). Outside an `AssistantProvider` it does nothing. */
export function useAssistantRegistration(page: string, registration: Registration | null): void {
  const store = useContext(StoreContext);
  const latest = useRef(registration);
  latest.current = registration;
  const registered = registration !== null;
  useEffect(() => {
    if (!store || !registered || !latest.current) return;
    return store.register(page, latest.current);
  }, [store, page, registered]);
  useEffect(() => {
    if (store && registration) store.update(page, registration);
  });
}

const noSubscription = () => () => undefined;
const emptyState = () => EMPTY;
const noStore = (_open: boolean) => undefined;

/** The registrations and the open state, for `<Assistant />`. */
export function useAssistantState(): AssistantState & { setOpen: (open: boolean) => void } {
  const store = useContext(StoreContext);
  const state = useSyncExternalStore(store ? store.subscribe : noSubscription, store ? store.snapshot : emptyState);
  return { ...state, setOpen: store ? store.setOpen : noStore };
}

const closed = () => false;

/** For a page: whether the Assistant's card is open, and opening or folding it. It follows only the open state, so a
 *  page that registers on every render and reads this is not rendered again by its own registration. */
export function useAssistant(): { open: boolean; setOpen: (open: boolean) => void } {
  const store = useContext(StoreContext);
  const open = useSyncExternalStore(store ? store.subscribe : noSubscription, store ? () => store.snapshot().open : closed);
  return { open, setOpen: store ? store.setOpen : noStore };
}
