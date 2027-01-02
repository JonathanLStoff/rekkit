---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: ore_veins.json and biome_info.json set regen_key before the chunk unloads

EventHandler:96-100 writes the current key on every save, so the chunk may be saved with the new key and never queued. Set the key after the chunk is unloaded, as chunk_regeneration.json now does.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
