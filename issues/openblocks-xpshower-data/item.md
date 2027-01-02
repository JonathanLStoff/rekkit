---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-xpshower-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-xpshower-contract', '@openblocks-xpshower-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpshower: data files (content)

Write the data files for xpshower under mods/openblocks/content/. The block has no block model: it is drawn by its block entity renderer, so the blockstate names no model file. Item model and loot table as the base fixes. Recipe: shaped, output 1, "iii" / "  o", i = c:ingots/iron, o = minecraft:obsidian. The model texture models/xpshower.png (32x32) is in the For base list, never in this ticket's files.

Size: ~30k tokens.
Covers: xpshower
Read first: spec xpshower
Files: mods/openblocks/content/blocks/xpshower.json, mods/openblocks/content/blockstates/xpshower.json, mods/openblocks/content/models/item/xpshower.json, mods/openblocks/content/loot_tables/xpshower.json, mods/openblocks/content/recipes/xpshower.json

## Comments

### 2026-12-30T08:02:07Z · @content-author

[content-author] done: The xp shower has its pipe and nozzle model, recipe, drop, spray particle, tags and tab entry.
Files: mods/openblocks/content/data/openblocks/horizon/block/xpshower.json, mods/openblocks/content/data/openblocks/recipe/xpshower.json, mods/openblocks/content/data/openblocks/loot_table/blocks/xpshower.json, mods/openblocks/content/assets/openblocks/blockstates/xpshower.json, mods/openblocks/content/assets/openblocks/items/xpshower.json, mods/openblocks/content/assets/openblocks/models/block/xpshower.json, mods/openblocks/content/assets/openblocks/particles/xp_spray.json, mods/openblocks/content/assets/openblocks/textures/particle/xpjuice.png, mods/openblocks/content/assets/openblocks/textures/particle/xpjuice.png.mcmeta, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract xpshower.json: 7 of 8 passed as written (xpN). The eighth, 'facing east fills', fails because the player standing beside it picks the orbs up; as spectator it passed (xpN, xpO). Also passed (xpN): the shower's orbs fall on a drain below and come back as 20 mB a point, no shower on a floor, the recipe. PICTURE (running: looked at in xpG; in xpL only the automatic comparison of off and running, which passed): a light grey pipe with a dark nozzle under its end, the original's two boxes and colours. Running, green spray and yellow and green orbs fall from the nozzle. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: Whether the spray is as dense and fast as the original's. SHARED FILES: asset-map.json needs an entry for the particle picture, see the follow_up. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK.

## Resolution

### 2026-12-30T08:02:08Z · @conductor

The xp shower has its pipe and nozzle model, recipe, drop, spray particle, tags and tab entry.
