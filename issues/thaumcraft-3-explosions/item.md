---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: explosions and cactus do not destroy a magic or following item

Severity low. Owner hook-engineer. hooks/src/glue/entities/special_items.rs, tick(): only lava (4) and fire (1) at its middle take from its 5 health. EntitySpecialItem:109-117 takes any damage, so an explosion or a cactus also destroys it, and burning goes on after it leaves the fire. Fix: take the damage from the engine's entity-hurt hook if one fires for a thrown type, else count cactus with the blocks it touches and log the explosion as a horizon gap.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
