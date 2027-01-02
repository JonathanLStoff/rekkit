---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-content-forge
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-2', '@soul-shards-contracts-5', '@soul-shards-scaffold', '@soul-shards-spawned']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul forge: block, facing and lit states, models, loot

soul_forge on minecraft:white_glazed_terracotta (its facing is the face that looks at the player), a boolean state lit, default false, light 0 in both, requires_tool. Eight variants over two models (minecraft:block/orientable_with_bottom, front north): textures soul_forge_bottom, _side, _top, _front, _front_lit in textures/block, particle the side. Item: the unlit model, with display.gui rotation [30, 135, 0] in soul_forge.json so the front is on the left, as in the original. Loot: itself, survives_explosion. The name is already in en_us.json. No recipe (items part). The textures come with blocks-textures. Done: check-mods is clean but for the textures; placed from four sides the front looks at the player.

Size: ~70k tokens.
Covers: soul_forge
Read first: spec Block properties, Block faces, Soul forge block
Java: BlockSoulForge#d
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_forge.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge_lit.json

## Comments

### 2026-12-28T17:00:21Z · @content-author

[content-author] partial: All soul forge content is written, but check-mods never passed: it fails on soul_crystal.json, another ticket's file, so the forge is not confirmed clean. Placement from four sides was not tried in game.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_forge.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_forge.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge_lit.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_forge.json
STATUS: partial. COUNTS: 1 block, 1 block item, 0 recipes, 1 loot table, 0 new lang keys (the name was there). CHECK: make check-mods MOD=oxidized_shards FAIL, one error, in data/oxidized_shards/horizon/block/soul_crystal.json: unknown block properties ['occludes', 'render_shape']. That file, and the soul_crystal entries in the creative tab and pickaxe tag, appeared while this ticket ran, written by another agent; left alone. No run named a soul_forge file, but it is not known whether the checker stops at its first error, so rerun it once the crystal is fixed. contract-check FAIL: for soul_forge only six 'no soulshards-b.png in the archives of asset-map.json' (one per face); the rest is other blocks and items. MISSING: the five textures soul_forge_bottom, _side, _top, _front, _front_lit (blocks-textures). NOT VERIFIED: the facing when placed, and the front being on the left in the inventory; both follow the ticket and the spec. Beyond the ticket: soul_forge added to minecraft:mineable/pickaxe, since requires_tool needs it for a pickaxe to give the drop. The generated blockstate and model were replaced by hand: the generator wrote no lit state or lit model.

### 2026-12-28T17:02:28Z · @content-author

[content-author] partial: Soul forge block, eight facing/lit variants, two models, item, loot and pickaxe tag are written; check-mods fails on soul_crystal.json (not this ticket), so the forge has no clean check-mods run, and placement was not tried in game.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_forge_lit.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_forge.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_forge.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json
STATUS: partial. COUNTS: 1 block, 1 block item, 0 recipes, 1 loot table, 0 new lang keys (name already in en_us.json). The files were written by an earlier, interrupted agent on this bead; this run read them against the ticket and changed none. CHECK: content-gen: 0 written, 4 kept; the GUI is the domain-builder's native_screen. make check-mods MOD=oxidized_shards: FAIL, its only printed error is data/oxidized_shards/horizon/block/soul_crystal.json: unknown block properties ['occludes', 'render_shape']; not known whether it stops there before checking more. make contract-check OWNER=content-author: FAIL, 20 problems, 6 on soul_forge: each face 'no soulshards-b.png in the archives of asset-map.json', so the face textures were not compared. The other 14 are soul_cage, soul_shard, vile_sword (missing), soul_crystal (model draws nothing) and five item icons (no soulshards-i.png in the archives). NOT VERIFIED: placed from four sides the front looks at the player; no test or game was run for it. horizon-mod.toml has an uncommitted version change 0.1.1 -> 0.1.2, not made in this run; origin unknown.

### 2026-12-28T17:02:29Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T17:09:10Z · @conductor

The one failing check was check-mods' outdated list of block properties; the pinned engine accepts occludes and render_shape (ENTITYBLOCK_ANIMATED). Fixed in scripts/pack_mod.py; make check-mods MOD=oxidized_shards passes. Nothing left to split. Still to prove in step 8: placement from four sides, outline, light, drops.
