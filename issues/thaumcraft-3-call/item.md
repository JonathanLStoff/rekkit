---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call glue::entities::register from hooks/src/lib.rs

Thaumcraft3Hooks::register in mods/thaumrust_3/hooks/src/lib.rs is empty, so no entity ticket's registration will run, and the build gives 5 dead-code warnings. Rename its _r and _ctx to r and ctx and call glue::entities::register(r, ctx).

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
