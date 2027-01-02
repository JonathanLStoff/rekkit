---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-xpdrain-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-xpdrain-contract', '@openblocks-xpdrain-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpdrain: data files (content)

Write the data files for xpdrain under mods/openblocks/content/: block, blockstate with four horizontal facings, block model (the default block rendering, the plate 1/16 tall), item model, loot table, recipe: shaped, output 1, three rows of minecraft:iron_bars (nine bars). Textures are named in the For base list, never in this ticket's files.

Size: ~30k tokens.
Covers: xpdrain
Read first: spec xpdrain
Files: mods/openblocks/content/blocks/xpdrain.json, mods/openblocks/content/blockstates/xpdrain.json, mods/openblocks/content/models/block/xpdrain.json, mods/openblocks/content/models/item/xpdrain.json, mods/openblocks/content/loot_tables/xpdrain.json, mods/openblocks/content/recipes/xpdrain.json

## Comments

### 2026-12-30T08:01:56Z · @content-author

[content-author] done: The xp drain has its thin grate, recipe, drop, tags and tab entry.
Files: mods/openblocks/content/data/openblocks/horizon/block/xpdrain.json, mods/openblocks/content/data/openblocks/recipe/xpdrain.json, mods/openblocks/content/data/openblocks/loot_table/blocks/xpdrain.json, mods/openblocks/content/assets/openblocks/blockstates/xpdrain.json, mods/openblocks/content/assets/openblocks/items/xpdrain.json, mods/openblocks/content/assets/openblocks/models/block/xpdrain.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract xpdrain.json, on the last content: 3 of 7 passed as written (xpM), and one of those, 'finds no tank through an opaque stone block', proves nothing as written. The other four fail through their own steps. My corrected versions of those four and of the stone one all passed (5 of 5, xpM). Also passed in xpM: a chest between drain and tank is passed, glass stops it, three orbs lying as one count for all three, a player with one level loses 7 points and no more. So did 40 points in ten counted ticks. Recipe: passed (xpN). PICTURE (xpG and xpL): a flat grate of grey-brown bars with holes to look through, like the original's texture. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: Nothing. SHARED FILES: pickaxe.json and the creative tab: only my lines. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK.

## Resolution

### 2026-12-30T08:01:56Z · @conductor

The xp drain has its thin grate, recipe, drop, tags and tab entry.
