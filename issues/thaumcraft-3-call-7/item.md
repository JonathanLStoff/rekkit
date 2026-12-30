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

# thaumrust_3: call the glue register functions from hooks/src/lib.rs

The register method in mods/thaumrust_3/hooks/src/lib.rs (line 12) has an empty body, so blocks, entities, items and worldgen register functions are never called (dead_code warnings on all of them). Until it is wired, anything later tickets put in those modules will not run in game. lib.rs is outside this ticket's files.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
