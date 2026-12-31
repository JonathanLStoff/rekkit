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

Thaumcraft3Hooks::register is empty, so nothing under glue/blocks (or glue/entities) will ever register, and the build gives 63 dead_code warnings. It must call glue::blocks::register(r) and glue::entities::register(r, ctx), and those of the other glue roots once they exist, before any block ticket can work in game.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
