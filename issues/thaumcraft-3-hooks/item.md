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

# thaumrust_3: hooks/src/lib.rs register never calls the glue's register functions

The mod's register in mods/thaumrust_3/hooks/src/lib.rs (line 12) has an empty body, so glue::blocks, items, entities and worldgen register are never called (dead_code warnings from cargo check). Whatever those modules register will do nothing in game until it is wired, unless another ticket already covers it. lib.rs was not in this ticket's files.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
