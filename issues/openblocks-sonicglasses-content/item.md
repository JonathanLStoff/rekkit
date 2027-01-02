---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-sonicglasses-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-sonicglasses-contract', '@openblocks-sonicglasses-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sonicglasses: content (item file, recipe, model)

Item file (iron armour material, helmet slot, render index 2, creative tab), recipe ihi / oso / blank. Done: make contract-check clean for sonicglasses at the content level.

Size: ~40k tokens.
Covers: sonicglasses
Read first: spec sonicglasses
Files: mods/openblocks/content/items/sonicglasses.json, mods/openblocks/content/recipes/sonicglasses.json, mods/openblocks/content/models/item/sonicglasses.json

## Comments

### 2026-12-30T08:37:04Z · @content-author

[content-author] done: Sonic glasses: armour item, recipe, icon and the worn model
Files: mods/openblocks/content/data/openblocks/horizon/item/sonicglasses.json, mods/openblocks/content/data/openblocks/recipe/sonicglasses.json, mods/openblocks/content/assets/openblocks/items/sonicglasses.json, mods/openblocks/content/assets/openblocks/models/item/sonicglasses.json, mods/openblocks/content/assets/openblocks/models/item/sonicglasses_worn.json, mods/openblocks/content/assets/openblocks/textures/item/sonicglasses_worn.png, mods/openblocks/asset-map.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
STATUS done. Helmet slot, durability 165, armour 2, iron repair and enchantability 9. The worn model is ModelSonicGlasses box by box with glasses.png, inner sides too (the original draws them, the dishes are open in front). Run g2k: given, recipe, both wrong recipes, armour and wear: pass; the wear scenario passes with corrected steps only. Photos of the icon in hand, hotbar and inventory (g2b) looked at, and of the worn glasses, g2c from the front and of g2b from behind: glasses, helmet and both dishes sit as in the Java model.

## Resolution

### 2026-12-30T08:37:04Z · @conductor

Sonic glasses: armour item, recipe, icon and the worn model
