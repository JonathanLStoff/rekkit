---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: use the result of glue::aura::tick in level_tick_post (flux events and node sync)

mods/thaumrust_3/hooks/src/lib.rs has `let _ticked = glue::aura::tick(host);`: the due flux event and the node updates are dropped. The flux event ticket must perform `ticked.event` and call `glue::aura::pay` when it worked; the sync ticket must send `ticked.update` to players. Until then the L4 flux scenarios cannot pass.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o2-flux-mobs,o2-aura-sync (its text names this issue).
