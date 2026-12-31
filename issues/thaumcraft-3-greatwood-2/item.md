---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: greatwood and silverwood leaves models have no tint

content/assets/thaumrust_3/models/block/greatwood_leaves.json uses parent minecraft:block/cube, which has no tintindex, and items/greatwood_leaves.json has no tints. The contract wants the biome foliage colour for greatwood and always 8899aa for silverwood. Only the greatwood files were read; check the silverwood ones too. The sprites have transparent pixels, so they also need cutout rendering. Owner: content-author.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
