---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: e2e game log: 'Native entity parts asked off a game thread: a mob built there keeps no mod goals'

Seen once in make e2e-mod MOD=thaumrust_3 ONLY=burial_mound ([mod_vocab::parts::entities], horizon-worker-12, 23:09:42, before any mound was placed). It fails the run, and a mob built that way has no mod goals. Which mob, and whether the mod or horizon is at fault, was not looked into.

## Resolution

### 2026-12-29T20:10:53Z · @conductor

The engine's own line (horizon-chunk-generation): it asks for the parts of any mob it builds while making a chunk. None of ours is built that way.
