---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-8
closed: 2026-12-28
---

# soul_shards: check in the game that the crystal's layers blend

The original draws with alpha blending and the texture's alpha is 209 to 244 where not 0. model_part's doc does not say whether it blends, and textured_quad's translucent render type is documented for dynamic textures. If the screenshot shows opaque layers, file 'horizon: a translucent model_part'.

## Resolution

### 2026-12-29T02:42:15Z · @issuectl

Live photos crystal_1 and crystal_2: what is behind shows through the layers, and the crystal turns.
