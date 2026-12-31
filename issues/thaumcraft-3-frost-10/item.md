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

# thaumrust_3: a frost shard's hit uses arrow damage instead of thrown damage

Severity low. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, strike(): victim.hurt("minecraft:arrow"). EntityFrostShard:211-216 calls lh.a(this, shooter) with two plain entities; the shard is no arrow, so that is the thrown source. The death message differs ('shot by' instead of 'pummeled by'). Fix: minecraft:thrown.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
