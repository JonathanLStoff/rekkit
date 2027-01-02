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

# thaumrust_3: world_generation.json sets regen_key before the chunks unload

The scenario 'in a flat world 144 chunks fit for them get no tree and no structure, but do get cinnabar' sets regen_key flat_world, then removes the forceload. EventHandler:96-100 writes the current key at every save, so in the original those chunks may be saved with the new key and never queued (:176-191). Set it after 'execute if loaded 16096 20 48096' fails, as ore_veins and chunk_regeneration do. Contracts are the test-smith's, so it was not changed.

## Resolution

### 2026-12-29T02:23:20Z · @conductor

The key is now set after the chunks have gone.
