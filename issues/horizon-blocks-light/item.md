---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a block's light dampening cannot be set (block JSON or BlockPart)

Amber block and amber bricks have light opacity 3 (BlockCosmeticOpaque:34-37). Horizon only derives dampening from the template or shape (horizon-client/src/mod_content.rs:2231-2265), so amber copied from glass has 0. A `light_dampening` property in block JSON would do.
