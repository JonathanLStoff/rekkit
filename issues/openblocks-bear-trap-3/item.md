---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-bear_trap-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-bear-trap', '@openblocks-bear-trap-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Bear trap: block, blockstate, models, loot and recipe files

Write the data of the bear trap: block.json (id bear_trap, rock material, not opaque), blockstate.json (TWO_DIRECTIONS; shut and open), model.json (base, the two jaws of spikes and sides, the trigger, one texture per side from base), item_model.json, loot_table.json, recipe.json (shaped: fif / fif / fif with iron_bars and c:ingots/iron, output 1). The jaw animation (1.4 radians shut, max(0, 1.4 - ticks/15) open) is code: the model names its jaw parts. Done: make contract-check is clean for the data the contract covers.

Size: ~70k tokens.
Covers: bear_trap
Read first: spec bear_trap, For base
Java: ModelBearTrap#renderAll, TileEntityBearTrapRenderer#func_147500_a
Files: mods/openblocks/content/bear_trap/block.json, mods/openblocks/content/bear_trap/blockstate.json, mods/openblocks/content/bear_trap/model.json, mods/openblocks/content/bear_trap/item_model.json, mods/openblocks/content/bear_trap/loot_table.json, mods/openblocks/content/bear_trap/recipe.json

## Comments

### 2026-12-30T04:39:42Z · @content-author

[content-author] partial: Bear trap data: block, states, models, item, recipe, loot, atlas; also the missing textures of the whole port copied into asset-map.json
Files: mods/openblocks/content/data/openblocks/horizon/block/bear_trap.json, mods/openblocks/content/assets/openblocks/blockstates/bear_trap.json, mods/openblocks/content/assets/openblocks/items/bear_trap.json, mods/openblocks/content/data/openblocks/recipe/bear_trap.json, mods/openblocks/content/data/openblocks/loot_table/blocks/bear_trap.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/models/block/bear_trap.json, mods/openblocks/content/assets/openblocks/models/block/bear_trap_base.json, mods/openblocks/asset-map.json
Also done here (the lead's first task): 19 textures copied byte for byte from the original through asset-map.json (sleeping bag model and item, sonic glasses, slimalyzer, 14 sound icons, canvas glass). Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 13 of 13 passed. From the contract as it is: 0 of 13, all by contract mistakes (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Looked at in the drawn game: open and shut trap on both axes, in the hand and in the slot. For a person: whether the open trap's teeth and colour match the original's.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 14 scenarios pass (rs1, rs3); pictures open, shut and in hand looked at.
