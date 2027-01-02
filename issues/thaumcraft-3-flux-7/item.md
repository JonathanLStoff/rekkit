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

# thaumrust_3: flux events call zombies::spawn_giant and zombies::spawn_angry

AuraManager.spawnGiant (793-810) and spawnDeath (827-845) make these zombies. The functions exist in glue/entities/mobs/zombies.rs, but nothing calls them.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o2-flux-mobs (its text names this issue).
