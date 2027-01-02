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

# thaumrust_3: flux events must call zombies::spawn_giant and zombies::spawn_angry

Both are written in hooks/src/glue/entities/mobs/zombies.rs but nothing calls them, so the giant never appears in play (only flux events make it) and clippy warns of dead code. The caller picks the spot and tells the players only when the call returns true. Skip if already filed from the earlier partial report.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o2-flux-mobs (its text names this issue).
