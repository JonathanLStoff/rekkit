---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-5
labels:
- key:blocks-textures
- mod:oxidized_shards
- role:asset-smith
- step:5
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-contracts-2', '@soul-shards-contracts-5', '@soul-shards-contracts-3', '@soul-shards-contracts-6', '@soul-shards-item-8', '@soul-shards-soul-9', '@soul-shards-soul-10', '@soul-shards-soul-11', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Block textures: cage, forge, crystal

From assets/direwolf20/mods/soulshards.zip. Slices of soulshards-b.png (16-pixel cells) to textures/block: 0 soul_cage (keep its clear pixels), 16 soul_forge_bottom, 17 soul_forge_side, 18 soul_forge_front, 19 soul_forge_front_lit, 20 soul_forge_top. crystal.png whole to textures/entity/soul_crystal.png for the block entity, and once more to textures/block/soul_crystal.png for the item's cube: a 64 x 32 picture in the block atlas is read as an animation, so pad that one to 64 x 64 with the original in the upper half. Keep what items-textures put in asset-map.json. Done: make contract-check has no face failure for soul_cage and soul_forge.

Size: ~60k tokens.
Covers: soul_cage, soul_forge, soul_crystal
Read first: spec Block faces
Files: mods/oxidized_shards/asset-map.json

## Comments

### 2026-12-28T17:40:59Z · @asset-smith

[asset-smith] done: Soul cage, soul forge (5 faces) and soul crystal textures taken from the original and recorded in asset-map.json; contract-check has no asset-smith line. check-mods passes, but with COMPLETE=1 it fails on one test-smith placeholder scenario.
Files: mods/oxidized_shards/asset-map.json, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_cage.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_forge_bottom.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_forge_side.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_forge_front.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_forge_front_lit.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_forge_top.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/block/soul_crystal.png, mods/oxidized_shards/content/assets/oxidized_shards/textures/entity/soul_crystal.png
TEXTURES: 7 block, 0 item, 0 gui, 1 entity. SOUNDS: 0. UNMAPPED: none. GENERATED: none (block/soul_crystal.png is the original 64 x 32 picture padded with 32 clear rows below to 64 x 64; entity/soul_crystal.png is a byte copy). Slices were read back and match the sheet pixel for pixel; soul_cage keeps its 124 clear pixels. The items-textures entries in asset-map.json are kept. Checks: contract-check OWNER=asset-smith clean; check-mods passes; check-mods COMPLETE=1 FAILS on one [scenario -> test-smith] line, not an asset. Not proven: nothing was looked at in game. No model or hook uses either soul_crystal texture yet: models/block/soul_crystal.json has only a particle, and hooks/src/crystal.rs is an empty stub.

## Resolution

### 2026-12-28T17:40:59Z · @conductor

Soul cage, soul forge (5 faces) and soul crystal textures taken from the original and recorded in asset-map.json; contract-check has no asset-smith line. check-mods passes, but with COMPLETE=1 it fail
