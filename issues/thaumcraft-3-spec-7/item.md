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

# thaumrust_3 spec: Wand of Frost shard damage and speed differ from the Java

The spec says the wand throws a shard with damage 1 + Potency / 2, and that its speed is 1 + Potency / 2. In the Java, ItemWandFrost:24 passes that number as the speed factor only; EntityFrostShard:78 multiplies it by 1.5, and the damage field stays 1.0 (:20). A hit is ceil(speed x damage) (:205-210): 2 bare, 4 with Potency 3. A builder following the spec would get about 7 with Potency 3 and fail the contract. Correct both spec sections (Wand of Frost, Frost shard projectile).

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
