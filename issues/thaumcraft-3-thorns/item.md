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

# thaumrust_3: Thorns does not answer a frost shard's hit

Severity low. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, strike(): only hurts the victim. EntityFrostShard:228-233 calls xp.a(shooter, victim, random), the armour's Thorns against the shooter. Fix: run the victim's post-attack enchantment effects on the shooter if the mod API offers it, else log a horizon gap.

## Resolution

### 2026-12-28T21:54:29Z · @conductor

In tc3-shards.
