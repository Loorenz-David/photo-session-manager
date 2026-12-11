# Backlog: VA1_kit_and_shell (reviewer notes; none of them blocks)

- **VA1 reviewer r1 (note): a page that both registers with the Assistant and reads `useAssistant()` re-renders without end.**
  - `AssistantProvider.tsx` `useAssistantRegistration` calls `store.update(page, registration)` after **every** render,
    and `update` publishes a new state whenever the registration object is not the same object (`===`). A page that also
    calls `useAssistant()` (it subscribes to that state through `useSyncExternalStore`) and builds its registration
    inline gets: render → new object → update → new state → render again → … No page does both in VA1 (no page
    registers), so nothing loops today.
  - Why it matters: VA4b is the first page to register, and it will want `useAssistant()` too (to open the card on a
    question). The loop would freeze the Views page. Route: VA4b (plan) or a kit fix before it. Fix shape: the page
    memoizes its registration, or `update` compares the registration's fields before publishing.
- **VA1 reviewer r1 (note): while the Assistant's card is open, every Esc folds the card, wherever the focus is.**
  - `Assistant.tsx` listens to Esc on `window` in the capture phase and stops it, unless a menu, a select's list or a
    dialog is open. An Esc pressed in a field being edited (the page title's "Esc puts the saved name back"), on an armed
    add ("Drawing Width… (Esc to cancel)", §4.9) or on a selected line never reaches the page, and the app header's
    "Esc goes back" waits for a second press. VA-D18 lists the armed field and the selection as layers of their own.
  - Why it matters: no page registers in VA1, so it cannot happen yet. On the Views page (VA3b/VA4b) the card is open
    whenever a line is selected, so an Esc meant to cancel the armed add or revert a rename would fold the card instead.
    Route: VA4b (plan: name the order of Esc between the card, an armed add, a field and the selection). Fix shape: do
    not take Esc whose target is a field, and let the page say whether it has a layer above the card.
- **VA1 reviewer r1 (note): `SettingsShell` is a frame; the routing state SH.1 gives it lives in `SettingsPage`.**
  - Master plan §5 SH.1 says the shell "owns `{category, subPage, params}`"; plan task 3 gives it `{header, nav,
    children}` and task 4 keeps the section in `SettingsPage` (implementer assumption 1). `subPage` and `params` do not
    exist yet.
  - Why it matters: VA2 is the first Level 2 and needs `subPage` and `params.itemType`. Route: orchestrator, fold SH.1
    (and the VA2 plan) to say where that state lives before VA2 is dispatched.
- **VA1 reviewer r1 (note): fold the built signatures into master plan §4.1 / §5 UD.** `track(promise, retry?,
  outcome?)`, `useUndoStack(save?)`, `SaveStatus {save}`, `UndoButton {stack}`, `PageHeader {title, onRename?, source?,
  children}`, `useAssistantRegistration(page, null)` (implementer's "For the orchestrator" list). Why it matters: VA2 and
  VA3b plans cite UD.1/UD.2 as written (no arguments) and would ask for a different call shape. Route: orchestrator.
- **VA1 reviewer r1 (note): ⌘Z reaches the page's undo stack while a dialog is open over it.**
  - `useUndoStack` listens on `window` and skips only fields. With a kit `Dialog` open (a New view dialog, a removal
    confirmation), ⌘Z pressed on the dialog's buttons undoes the last change of the page behind it.
  - Why it matters: UD.2 says "on the page"; a change can be undone while the owner is looking at a dialog about
    something else. No page has a stack in VA1. Route: VA2 (first caller). Fix shape: skip ⌘Z while a
    `[role="dialog"]` is open, as the Assistant's Esc already does.
