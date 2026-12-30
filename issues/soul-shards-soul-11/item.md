---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-content-crystal
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-3', '@soul-shards-contracts-6', '@soul-shards-scaffold', '@soul-shards-spawned']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul crystal: block, shape, light, loot

soul_crystal: template minecraft:stone, light 15, requires_tool, shapes default [[0.2, 0.2, 0.2, 0.8, 2, 0.8]] (collision follows it), occludes false, render_shape ENTITYBLOCK_ANIMATED. The block model has only a particle texture, minecraft:block/grass_block_top. The item file points at that model for now: blocks-crystal-item replaces it. Loot: itself, survives_explosion. The name is already in en_us.json. No recipe (items part). Done: check-mods is clean but for the drawn faces; the outline is 0.2 to 0.8 wide and 0.2 to 2 high, the light beside the block 14.

Size: ~50k tokens.
Covers: soul_crystal
Read first: spec Block properties, Block faces, Soul crystal block
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_crystal.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_crystal.json

## Comments

### 2026-12-28T16:57:37Z · @content-author

[content-author] partial: Soul crystal content is all written as the ticket asks, but make check-mods fails: scripts/pack_mod.py rejects the block properties occludes and render_shape, which the engine source accepts.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_crystal.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_crystal.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json
STATUS: partial. COUNTS: 1 block, 0 items, 0 recipes, 1 loot table, 0 new lang keys (the name was already there). CHECK: make check-mods MOD=oxidized_shards FAIL: "unknown block properties ['occludes', 'render_shape']". With only those two keys taken out temporarily it passed (37 content files); they are back in the file, since the ticket requires them. Engine evidence: BlockProperties in horizon/crates/horizon-mod-package/src/content.rs lines 174-218 has both. This was read in the main checkout D:/Programming/rekkit/horizon because the worktree's horizon/ is empty; I could not confirm that checkout is at the commit this branch pins (the git commands needed approval). contract-check OWNER=content-author: 20 problems, 6 of them soul_crystal's: 'face <side>: the model draws nothing there', expected from the particle-only model the ticket asks for. The other 14 are not this ticket's (3 missing entries, 11 soulshards-b.png / soulshards-i.png not found in the asset-map archives). content-gen wrote a textured box model; I replaced it by hand with the particle-only one. Added the crystal to mineable/pickaxe (not listed in the ticket) so that pickaxes count as the right tool. Not checked in game: outline, light 14 beside the block, drops, pistons. MISSING: none.

### 2026-12-28T17:01:25Z · @content-author

[content-author] partial: Soul crystal content is written to the ticket, but make check-mods FAILS: the checker rejects the block properties occludes and render_shape that the ticket requires.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_crystal.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_crystal.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json
STATUS: partial. COUNTS: 1 block, 1 item, 0 recipes, 1 loot table, lang key already present (per the ticket). CHECK: make check-mods MOD=oxidized_shards FAIL, one error: soul_crystal.json: unknown block properties ['occludes', 'render_shape']. Both were left in place: they are fields of BlockProperties in the only SDK copy found here (mods/rustpower_2/.horizon/sdk/api/crates/horizon-mod-vocab/src/content/content_declarations.rs lines 32 and 37). That is another mod's SDK copy; horizon/ lists as empty in this worktree, so whether the pinned Horizon accepts them is NOT confirmed, nor is the JSON spelling ENTITYBLOCK_ANIMATED (the Rust variant is EntityblockAnimated). contract-check OWNER=content-author: 20 problems remain. 6 are soul_crystal's: 'the model draws nothing there' on each face, expected as the ticket wants a particle-only model. The other 14 are not this ticket's: soul_cage, soul_shard and vile_sword missing, and soulshards-b.png / soulshards-i.png not found in the archives of asset-map.json. content-gen: 0 written, 4 kept. Nothing was run in game: outline, light 14 beside the block and drops are untested. MISSING: none.

### 2026-12-28T17:01:26Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T17:09:11Z · @conductor

The one failing check was check-mods' outdated list of block properties; the pinned engine accepts occludes and render_shape (ENTITYBLOCK_ANIMATED). Fixed in scripts/pack_mod.py; make check-mods MOD=oxidized_shards passes. Nothing left to split. Still to prove in step 8: placement from four sides, outline, light, drops.
