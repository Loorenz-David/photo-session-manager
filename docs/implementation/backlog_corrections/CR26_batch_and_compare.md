# Backlog: CR26_batch_and_compare (reviewer notes; none of them blocks)

- **CR26 reviewer r1 N1 (note, route: verification; destination: the CR26 fix session if it touches the file, else any
  later research-batch phase): `cr26_c1a` does not assert "exactly one new run".** It checks the last run of S1 and S2
  is `queued` `manual` and S1's failed run is unchanged, but two new runs per session would also pass. Why it matters:
  the row's outcome says "exactly one", and a duplicate queue would run research twice for one click. One
  `assert_eq!(runs(&a, s).len(), n)` per session closes it.
- **CR26 reviewer r1 N2 (note, route: environment; destination: orchestrator): `psm-illustrate`
  `id1_clearing::id1_c2b_vision_cutout` stops `cargo test --workspace` on this Mac** (macOS Vision cannot load its
  subject-lifting ANE model; the isolated test repeats it). No CR26 path is in that crate. Why it matters: every
  closing gate on this machine will report it until the OS model loads again or the test is gated. The suite still
  depends on a local OS model there.
- **CR26 reviewer r1 N3 (process, route: plan; destination: orchestrator, implement prompt template): a "pre-existing"
  failure was not checked on the parent commit.** The handoff called `h2_c9f_a` pre-existing, but it passes 3/3 on
  the parent `dc767747` and fails 3/3 on `cefca8d7` (review r1 F1). Why it matters: a red test labelled unrelated
  goes unseen into main. The template should ask for one run of the failing file on the phase's parent commit before
  calling a failure pre-existing.
