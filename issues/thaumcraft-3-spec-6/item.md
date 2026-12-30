---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: frost shard speed is 1.5 x (1 + Potency / 2), not 1 + Potency / 2

The spec sections 'Frost shard projectile' and 'Wand of Frost' leave out a factor. EntityFrostShard.java:78 calls c(w, x, y, par3 * 1.5F, 1.0F), and par3 (1 + Potency / 2 from ItemWandFrost:24) is only the speed: the damage field stays 1.0. A hit is ke.f(speed x damage) (line 210), which I read as rounding up as the vanilla arrow does: 2 without Potency, 4 with Potency 3. The scenario expects those numbers; a builder following the spec text would get 1 and 3.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
