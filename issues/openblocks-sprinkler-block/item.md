---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-sprinkler
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-sprinkler-data', '@openblocks-sprinkler-rates', '@openblocks-xpjuice-fluid']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sprinkler: block and block entity

Block BlockSprinkler and its entity: water material, two directions, on top of a solid block, render TESR only, not replaceable; a 50 mB tank (water or xpJuice, first one in sets it) filled from the block below when empty; 9 bonemeal slots; server tick: fill when empty, bonemeal consumed every 600 ticks, one mB drained every 20 ticks and enabled set by that drain, the swing counter, and fertilise through fake_player and bonemeal application in a 9 by 9 cell range from y-1 to y+1 (machines-sprinkler-rates). Saves inventory, tank, enabled flag, counter and hasBonemeal. Hooks: level_bone_meal, fake_player, can_place_item. Done: L1, L3 and L4 scenarios pass; rate 0 never runs its step.

Size: ~140k tokens.
Covers: sprinkler
Read first: spec sprinkler
Java: BlockSprinkler, TileEntitySprinkler
Files: mods/openblocks/src/machines/sprinkler.rs, mods/openblocks/hooks/src/machines/sprinkler.rs

## Comments

### 2026-12-31T00:32:54Z · @domain-builder-pro

[domain-builder-pro] done: Sprinkler block and block entity, played
Files: mods/openblocks/src/machines/sprinkler.rs, mods/openblocks/hooks/src/machines/sprinkler.rs, mods/openblocks/hooks/src/machines/mod.rs, mods/openblocks/hooks/src/lib.rs
Build 2 = native-050b304-c4070c8440bf (build 1 failed to compile). Runs: s31 22/22 trials; s32 contract's undrawn 7/11, the 4 others fail only because the harness takes more ticks than they allow, corrected as 'cc fix ...' and passed in s34 4/4; s33 drawn 5/6 (the 6th: a wrong word for the closed screen in my own trial), passed in s35 3/3. Trials: planning/mods/openblocks.contract/zz_sprinkler.json (32); 'the block close by ... and in a slot' was played in s33 under the name '... and in slot and hand'. cargo test 753+1 and clippy on both crates clean, check-mods OK. lib.rs: forwards added in block_spread, level_tick_post, server_stopped. NOT PROVEN in the game: that protected land or another mod can refuse the bone meal (it goes through the stand-in player); pipes of other mods. The rules of the old material water and isSideSolid (farmland, lava, pistons, what carries it) come from my knowledge of 1.7.10: the vanilla Java is not decompiled here.

## Resolution

### 2026-12-31T00:32:54Z · @conductor

Sprinkler block and block entity, played
