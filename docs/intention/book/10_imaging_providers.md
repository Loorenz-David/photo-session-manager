# 10 — Camera and editing providers

> **Amended 2026-12-19 by 10K (changelog N10).** Native development is not a second editing provider: it is Session Manager's own engine behind its ports (10K MC-ND4). This chapter's editing provider is retired in the steps of 10K §Migration; until then a photo's `development.source` says which one developed it.

Two of the three integration families (commerce is chapter 09). Same rule for each:
`core → service → provider interface → adapter`; adapters declare capabilities; core never names
a manufacturer or an application (H7). One adapter per family in the MVP; no plugin loader.

## Camera provider
Capabilities an adapter may declare: `camera.discover`, `camera.connect`, `camera.status`,
`camera.capture`, `camera.transfer`, `camera.settings.read`, `camera.settings.write`. The UI
hides what is absent: the header dot needs `camera.status`, the capture button `camera.capture`.

**Direct adapter (R42, owner 2026-11-06): Session Manager controls the camera** through the camera maker's
SDK in a sidecar, receives files over the cable and by the camera's Auto FTP, and keeps ownership of the camera: chapter 10E
(MC-31…MC-34). The research item below is resolved by `evidence/sony_camera_lab.md`. The adapter described next is retired once
10E's hardware acceptance passes on the work Mac.

**Former MVP adapter (A2, R27): camera through Capture One.** Capture One holds the USB tether to the
Sony ZV-E10, and one host owns that connection. The adapter reports status from the document's
`camera` and `available camera identifiers`, fires the shutter with the `capture` command, and
"transfer" is Capture One writing the RAW into the capture folder. It declares `camera.status`,
`camera.capture`, `camera.transfer`. A direct Sony adapter (Camera Remote SDK or PTP) was a research item (owner memo,
2026-10-24); feasible on the A7R V, adopted as chapter 10E (2026-11-06). The physical link (USB today, wireless under exploration) is the
adapter's concern and changes nothing above the interface.

## Editing provider
Capabilities: `document.inspect` (open document, kind, folders), `capture_folder.set`,
`events.capture_done`, `events.processing_done`, `events.variant_adjusted`,
`render.preview(recipe)`, `render.export(recipe)`, `review.mirror` (color-tag write; read-back
optional), `import`, `style.apply`. Capture One is the only editing adapter in the MVP (C5).

### Capture One adapter
- Transport: `osascript -l JavaScript` spawned from the Rust process, script files in the repo,
  one serial queue, timeout and duration logged per call. Dictionary facts and VERIFY items in
  `evidence/capture_one_16.8.6.md`.
- Startup (provisioning — launch, create/open the document, recipes, style — is chapter 10C MC-26): find the open document; require kind `session`; set `capture done script`,
  `processing done script` and `primary variant adjusted script` to our scripts; read the two
  recipes and the style by name; report what is missing on the health screen.
- Per session: set the document's capture folder to `Capture/<SKU>/` (D1, resolved yes).
- Per capture: receive the hook (VERIFY-8), copy the embedded JPEG out of the RAW (byte copy,
  H3), request `process` with the preview recipe, receive processing-done, record the adjusted
  path.
- **Live adjusted preview (owner rule, 2026-10-24).** When `primary variant adjusted script`
  fires for a photo we know, or as fallback its settings sidecar changes under the watcher
  (VERIFY-9), the photo is marked *preview stale*. A stale photo is re-rendered with the preview
  recipe when either happens first: **15 s** have passed since its last adjusted event (setting,
  range 10–30 s; a retouch step takes the photographer 5–10 s, so one render per pause, not per
  slider move), or **the Session Manager window becomes visible or focused again**, which renders
  every stale photo at once because returning to the app is a request to see the previews. The UI
  swaps the file with the usual crossfade. Capture One's own render cache is never read: its
  format is undocumented, and reproducing its rendering would be pixel processing (H3).
- Per publish/export: `process` each main and condition photo with the web recipe into the
  export folder under our filename, wait for processing-done, verify the file exists. Rendering
  happens only at publish or export time, never at approve (D4, resolved R28).
- Tags: write `color tag` on classification; batched read only if read-back is enabled (D2).
- Basic layer: the style and masks on arrival are Capture One's Next Capture Adjustments,
  configured in S1 and named in settings. Scripted autocrop is CH-only. The crop shape on arrival
  is set by the app through Capture One's crop ratio: chapter 10B MC-25 (owner 2026-10-29).

## Not scriptable (manual in Capture One)
Brush strokes, healing, AI Eraser. The app never needs to know a retouch happened beyond the
adjusted hook: the preview refreshes, and the export at publish time carries the latest edits.
