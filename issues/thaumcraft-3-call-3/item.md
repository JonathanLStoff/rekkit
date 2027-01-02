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

Thaumcraft3Hooks::register in mods/thaumrust_3/hooks/src/lib.rs has an empty body, so glue::blocks::register, glue::items::register and glue::entities::register are never called: nothing later tickets put in those modules will reach the game, and the build warns dead_code for each. lib.rs is outside this ticket's files. Skip if a ticket already covers it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
