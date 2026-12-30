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

# thaumrust_3: silverwood leaves' sparkle uses vanilla dust, not FXSparkle

BlockMagicalLeaves:179-188 makes an FXSparkle of size 2, type 7 from particles.png; the mod registers no particles of its own yet. When it does, replace DUST and SPARKLE_SIZE in hooks/src/glue/blocks/magical_trees.rs (animate); projectiles.rs and special_items.rs have the same stand-in.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
