---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-scaffold-openblocks', '@openblocks-shared-content']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage item and luggage mob: content (data)

The item file (stack size 1, creative tab OpenBlocks, the default texture name luggage), its item model (the special bag model, not a flat icon), the recipe (shaped sds / scs / sss: c:rods/wooden, c:gems/diamond, c:chests/wooden; result 1), and the mob's entity definition (id luggage_mob, registry name Luggage, tracking range 64, update every tick, velocity sent, size 0.5 x 0.5, AI move speed 0.7, no breeding). Texture and sound files are base's (asset-map), not written here. Done: the content files exist and make contract-check passes for luggage and luggage_mob at the content level.

Size: ~80k tokens.
Covers: luggage, luggage_mob
Read first: spec luggage, luggage_mob: shape, speed, owner, Recipes
Files: mods/openblocks/content/items/luggage.json, mods/openblocks/content/models/item/luggage.json, mods/openblocks/content/recipes/luggage.json, mods/openblocks/content/entities/luggage_mob.json

## Comments

### 2026-12-30T16:57:23Z · @content-author

[content-author] done: Luggage content: item, two bag models, recipe, mob type, two menus.
Files: mods/openblocks/content/assets/openblocks/models/item/luggage.json, mods/openblocks/content/assets/openblocks/models/item/luggage_special.json, mods/openblocks/content/assets/openblocks/items/luggage.json, mods/openblocks/content/data/openblocks/horizon/item/luggage.json, mods/openblocks/content/data/openblocks/recipe/luggage.json, mods/openblocks/content/data/openblocks/horizon/entity_type/luggage_mob.json, mods/openblocks/content/data/openblocks/horizon/menu/luggage.json, mods/openblocks/content/data/openblocks/horizon/menu/luggage_special.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Stack size and recipe passed in lug9. Pictures looked at: slot, hand and ground, plain and special (lug5, lug6). The ticket names the old folder layout; the files follow the finished blocks. The mob is a data type with minecraft:wolf as template (only a tamable one can have an owner).

## Resolution

### 2026-12-30T16:57:23Z · @conductor

Luggage content: item, two bag models, recipe, mob type, two menus.
