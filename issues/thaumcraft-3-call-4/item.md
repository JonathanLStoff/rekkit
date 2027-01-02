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

# thaumrust_3: call the blocks, items and entities glue register functions from the hooks crate's entry point

cargo check on mods/thaumrust_3/hooks warns that register in glue/blocks/mod.rs, glue/items/mod.rs and glue/entities/mod.rs is never used. Until something calls them, no hook added to those modules will run. Ignore if a later ticket already covers this wiring.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
