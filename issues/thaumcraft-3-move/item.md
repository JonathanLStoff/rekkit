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

# thaumrust_3: move the six aura node sheets to textures/block

The nodes' pipelines (aura_render.rs:41-83) sample thaumrust_3:block/<name>, and aura_1, aura_2, aura_3, pure, chaos and aura_lock are only in content/assets/thaumrust_3/textures/particle. Move those six PNGs to textures/block and change their six 'out' paths in asset-map.json; a search of the mod's .rs, .json and .py files found no user of the particle copies. mv needed an approval a headless session cannot get.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
