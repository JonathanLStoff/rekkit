---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: register block tint sources for greatwood and silverwood leaves

Content cannot tint a placed block. The leaf models have tintindex 0 on every face; the glue must call register_block_tint_sources: greatwood the biome's foliage colour, silverwood the constant 8899AA (BlockMagicalLeaves:45-75). Until then silverwood may show the oak template's foliage colour or none. Neither open ticket (magical_trees.rs) names the tint.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
