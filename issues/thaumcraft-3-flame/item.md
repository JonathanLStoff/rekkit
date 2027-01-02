---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: flame and lava particle sprites for the Wand of Fire need a way into the block atlas

check-mods refuses assets/minecraft/atlases/blocks.json as outside the mod's namespaces, so either pack_mod.py allows atlas additions there or the pipeline must sample the particle atlas. Until then the scorches are embers.

## Resolution

### 2026-12-28T20:24:19Z · @conductor

Now in ticket tc3-fire-sprites.
