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

# thaumrust_3: call the glue modules' register functions from hooks/src/lib.rs

Thaumcraft3Hooks::register in mods/thaumrust_3/hooks/src/lib.rs has an empty body, so blocks, entities, items and worldgen register functions are never called: anything later tickets put in them will do nothing in game, and the build gives a dead-code warning per module. lib.rs is not in this ticket's files. Skip if another ticket already covers it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
