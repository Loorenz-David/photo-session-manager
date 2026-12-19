# 13 — Scope ladder

## Must ship (MVP)
Stages S2–S8 as re-expressed in this book: Tauri + Rust packaging spike (chapter 11); camera
provider interface with the direct camera adapter (chapter 10E: sidecar, FTP receiver, capture ledger, camera ownership guard,
camera support package for Sony); editing provider interface
with the Capture One adapter, capture hook + watcher, live adjusted preview; sessions, items,
photos with review, undo, order, Original/Adjusted; color-tag write mirror; unassigned, move,
copy, import; attribute schema, presets, form with provenance UI; local export; Shopify adapter
with the capability set in chapter 09; publish runs with resume and retry; notifications; health;
settings screen; packaged app (ad-hoc signed).

## Added after the MVP (owner 2026-12-19, changelog N10)
Native development (10K) and studio clean-up (10L): Session Manager develops the RAWs itself and cleans the studio out of main photos; Capture One leaves the default workflow in 10K's migration steps. "Second editing provider" below does not cover them: the engine is the app's own, not a provider. Their own non-goals are in their chapters.

## Only if cheap
Color-tag read-back from Capture One (D2: owner expects to sort only in the app). Capture trigger
from the UI (`camera.capture`). Rating display (read-only). Keychain for tokens. Phone remote:
now chapter 10J (ratified 2026-11-26). Dark mode (tokens exist).

## Explicitly deferred (non-goals for the MVP)
The AI research agent and description writing (chapter 08 ships its data model and UI states).
Any camera make other than Sony; FTPS for the receiver; camera settings beyond the store destination and what 10J
allows; capture
groups, bracketing and Pixel Shift (chapter 10E §Out of scope). Second editing
provider. Second commerce integration. Python component. Plugin system. Licensing,
subscriptions, auto-update, notarised installer. Multi-user, cloud, remote access beyond the LAN.
Catalog documents. Video. Theme work on the customer's shop.
