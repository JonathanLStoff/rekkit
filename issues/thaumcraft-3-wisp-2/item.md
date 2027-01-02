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

# thaumrust_3: wisp behaviour on the phantom template

hooks/src/glue/entities/mobs/wisp.rs is an empty stub. Needs phantom goals and steering suppressed (check that its move control does not fight the wisp's own movement; Horizon refuses PathfinderMob goals on a phantom, native_mob_goals.rs:62), the waypoint flight, the zap, the Type aspect saved, fire immunity for a fire wisp only, and creative players ignored (Horizon exempts phantoms from its creative target check, mobs/ai.rs:1129).

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket ent-wisp (its text names this issue).
