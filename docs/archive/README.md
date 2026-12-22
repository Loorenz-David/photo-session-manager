# Archive

Finished material that the guide does not need, compacted so it stays out of searches and reading.
Git history keeps every file as well: `git log --all -- <path>` and `git show <commit>:<path>` reach them.

| File | Holds | Taken out |
|---|---|---|
| `pipeline_artifacts_2026-12-19.zip` | `docs/implementation/handoffs/`, `prompts/` and `archive/` of every phase up to UCp_writer_voice (P00…P70, R*, W*, C*, T*, H*, L*, CR*, ID*, IC*, LV*, VA*, MG*, MT*, UC*): 1,356 files | 2026-12-19, last commit before: `541b5f25` |
| `pipeline_artifacts_2026-12-22.zip` | `docs/implementation/handoffs/` and `prompts/` of the native engine and studio clean-up (NE1…NE20, SC1…SC12, the 10M inventory and the native plan): 196 files | 2026-12-22, last commit before: `92e38db1` |

Older narratives, plans and STATUS files still link to `docs/implementation/handoffs/…` and
`docs/implementation/prompts/…`. Those files are in the zip, under the same paths minus
`docs/implementation/`. Read one without unpacking:

```
unzip -l docs/archive/pipeline_artifacts_2026-12-19.zip | grep <phase>
unzip -p docs/archive/pipeline_artifacts_2026-12-19.zip handoffs/reviewer/handoff_<phase>_r1.md
unzip -p docs/archive/pipeline_artifacts_2026-12-22.zip handoffs/reviewer/handoff_<NE|SC phase>_review_r1.md
```

`docs/implementation/state/` was **not** archived: `run_phase.sh all` reads `state/<phase>.json` to
skip approved phases. The runner recreates `handoffs/` and `prompts/` for new phases, and
`run_phase.sh archive <ID>` still writes to `docs/implementation/archive/`.
