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

# thaumrust_3: use the mod's own wisp and sparkle particles for the projectiles

client/particles.rs is still empty, so the trails use minecraft:dust. EntityAlumentum#j_:25-48 wants wispFX2 (size 0.3, type 5, shrinking) and sparkle (colour 6); EntityFrostShard#j_:160-168 wants sparkle (size 0.3, colour 6, gravity 0.005).

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o1-particles-a (its text names this issue).
