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

# thaumrust_3: call the blocks, entities and items register functions from the hooks crate's entry point

The hooks build warns that glue::blocks::register, glue::entities::register and glue::items::register are never used, so nothing registered under them (the new mobs included) will reach the game until the entry point calls them. It also gives a dead_code warning for every stub.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
