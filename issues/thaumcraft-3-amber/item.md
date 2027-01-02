---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: amber_block and amber_bricks light opacity 3, solid sides and see-through drawing

BlockCosmeticOpaque:34-37 gives light opacity 3, :44-46 draws in the translucent pass and :67-73 makes it a normal cube, solid on every side. The block JSON uses the minecraft:glass template and sets none of these: I found no light-opacity property in the block JSON I read or by a name search of the SDK surface. Check in game how light, redstone and the alpha behave; if the engine has no property for it, it is a horizon: gap.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-content-loose-3.
