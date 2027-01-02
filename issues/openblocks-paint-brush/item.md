---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-paintbrush-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-paint-paint', '@openblocks-paint-paint-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: paint brush: data files (content)

Write the data files for paint_brush under mods/openblocks/content/: the item model with two layers (the brush, and the paint layer tinted by the colour component), the shaped recipe w / s / s (wool any colour, wooden rods) and the sixteen shapeless recipes (any brush plus one c:dyes/<colour>, giving that colour) in recipes/paint_brush_dye.json. Textures items/paintbrush and items/paintbrush_paint in the For base list, never in this ticket's files.

Size: ~25k tokens.
Covers: paint_brush
Read first: spec paintbrush
Files: mods/openblocks/content/models/item/paint_brush.json, mods/openblocks/content/recipes/paint_brush.json, mods/openblocks/content/recipes/paint_brush_dye.json

## Comments

### 2026-12-30T12:07:59Z · @content-author

[content-author] done: Item, model of two layers, 17 recipes and 17 creative entries of the paint brush.
Files: mods/openblocks/content/data/openblocks/horizon/item/paint_brush.json, mods/openblocks/content/assets/openblocks/items/paint_brush.json, mods/openblocks/content/assets/openblocks/models/item/paint_brush.json, mods/openblocks/content/data/openblocks/recipe/paint_brush.json, mods/openblocks/content/data/openblocks/recipe/paint_brush_<colour>.json (16), mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: make check-mods OK. Final build native-050b304-3c4455a1bca6. Crafting from wool and sticks and from a brush and cyan dye passed (tt7); the other 15 dye recipes are the same file with another colour and were not played. Pictures: plain, red, green, blue, white in slots and in the hand (tt2, tt16). DEFERRED: none.

## Resolution

### 2026-12-30T12:07:59Z · @conductor

Item, model of two layers, 17 recipes and 17 creative entries of the paint brush.
