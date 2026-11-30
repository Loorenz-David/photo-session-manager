# Backlog: CR8_property_rules (reviewer notes; none of them blocks)

- **CR8 reviewer r1 (note): the `template.rule` line is written before the reading transaction commits.**
  - `template_rules::settle` logs the change of rule inside the caller's transaction, after its writes (handoff
    Assumption 11). If the caller then fails (for example a hand action that returns an error after `template_of`),
    the writes roll back but the line stays in the log; the next read logs the same change again.
  - Why it matters: a log read during a bug hunt could show two `reason=first` lines for one session, or a change that
    never took effect. No wrong photo placement follows from it. Route: backlog. Fix shape: collect the line and emit it
    after `store.transaction` returns `Ok` (for example through a returned value or an after-commit hook), or note in
    `05_working.md` that a repeated line means the first attempt rolled back.
- **CR8 reviewer r1 (note): planner lesson for CR9, RE1's options check and stale values.**
  - RE1's table refuses an `any_of` value "not among `choices`", while RE3 (CR9) shows stale values ticked and saves the
    whole condition list on every pick. Taken literally, any pick on a condition holding a stale option would fail. The
    implementer resolved it (Assumption 4): a value the rule already stores for that key is accepted again; new unknown
    values are refused.
  - Why it matters: CR9's editor depends on this behaviour. Route: lesson for the planner (state it in RE1 before CR9's
    projection or implementation, so the editor's plan and its tests rely on a written rule, not an assumption).
