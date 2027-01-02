---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-squeegee-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-squeegee-stencil', '@openblocks-squeegee-stencil-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: squeegee: data files (content)

Write the item model and the shaped recipe for squeegee under mods/openblocks/content/: sss / ' w ' / ' w ' with sponge, wooden rods (c:rods/wooden), and the slimeball (c:slime_balls) variant when there is no sponge. Its item texture is not in the Java: name it as open in the For base list and note it in your notes; do not invent a file.

Size: ~20k tokens.
Covers: squeegee
Read first: spec squeegee
Files: mods/openblocks/content/models/item/squeegee.json, mods/openblocks/content/recipes/squeegee.json

## Comments

### 2026-12-30T12:08:13Z · @content-author

[content-author] done: Item, model, recipe and creative entry of the squeegee.
Files: mods/openblocks/content/data/openblocks/horizon/item/squeegee.json, mods/openblocks/content/assets/openblocks/items/squeegee.json, mods/openblocks/content/assets/openblocks/models/item/squeegee.json, mods/openblocks/content/data/openblocks/recipe/squeegee.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: make check-mods OK. Final build native-050b304-3c4455a1bca6. Two given stay two stacks (tt13). The recipe takes OpenBlocks' own sponge; its corrected scenario passes (tt18). Pictures: in a slot, in the hand, on the ground. DEFERRED: none.

## Resolution

### 2026-12-30T12:08:13Z · @conductor

Item, model, recipe and creative entry of the squeegee.
