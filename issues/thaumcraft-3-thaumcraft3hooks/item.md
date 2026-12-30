---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumcraft3Hooks::register does not call the glue's register

mods/thaumrust_3/hooks/src/lib.rs has an empty register, so empty_space gets no block entity and never ticks in the game. Its 17 scenarios cannot run until this is wired. File not owned by this ticket.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
