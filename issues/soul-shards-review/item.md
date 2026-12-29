---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: review the draft entries in tests/e2e_actions.json

make e2e-gen drafted 3 trigger_items, 21 stage_3_interactions and 1 stage_5_neighbors while the contracts were still being written; each must be checked against the Java and its draft mark removed, best after the contracts are merged.

## Comments

### 2026-12-28T16:38:18Z · @conductor

Covers soul-shards-review-2 and -3: check every draft entry of tests/e2e_actions.json against the Java and take its draft mark off, once the code is in.

### 2026-12-28T17:54:09Z · @conductor

From soul-shards-piston: make e2e-gen MOD=soul_shards drafts 46 more stage_3_interactions and the custom recipe type soul_shards:soul_forge that the committed file lacks. Check each: many list minecraft:air as a target block, which looks wrong.

### 2026-12-28T21:28:49Z · @conductor

Do: go through mods/oxidized_shards/tests/e2e_actions.json (74 stage_3_interactions, 1 stage_5_neighbors, trigger_items, custom_recipe_types). Keep an interaction only if the item really does something to that block (spec, or the Java in DIR=D:/Programming/rekkit/assets/decompiled/soulshards): a typed shard on a soul cage and on a spawner of its mob, a shard refused, forge input and fuel. Remove the ones on minecraft:air and those that repeat one kind of use for another mob or damage value: the contract scenarios already play these. Then take every draft mark off.
Files: mods/oxidized_shards/tests/e2e_actions.json. Done when: no draft mark is left, make check-mods MOD=oxidized_shards and make e2e-mod MOD=oxidized_shards DRY_RUN=1 pass. The live run is the conductor's; that does not make this ticket partial.

### 2026-12-28T21:33:56Z · @test-smith

[test-smith] done: tests/e2e_actions.json checked against the Java: 74 stage 3 entries cut to 7 and 2 forge entries added, trigger_items cut to soul_shard, no draft mark left. Do not commit the output of a later make e2e-gen: it puts the removed drafts back.
Files: mods/oxidized_shards/tests/e2e_actions.json
STATUS: done
TESTS: 0 added; cargo test 66 pass, 0 fail
E2E: dry-run pass (25489 steps); check-mods pass. Both run on the final file. No live run was made.

Kept, from ItemShard.java:48-96 and canSpawnhere 158-169 (accept/refuse of tier 1-3 assumes the run is in the Overworld):
- cage accepts: pig 256 souls (damage 768, tier 3 at home); blaze 512 souls (damage 512, tier 4, away from home).
- cage refuses: blaze 256 souls (damage 768, away from home); pig 63 souls (damage 961, tier 0); untyped (damage 0).
- pig spawner absorbed by a pig shard (damage 924); spider and zombie spawners not absorbed by a pig shard (damage 500).
Added because the ticket names forge input and fuel and the draft had none: diamond and corrupted_essence on soul_forge. A click only opens the GUI, whatever is held (BlockSoulForge.java:27-34); it does not insert the item, so these two do not prove smelting.
Removed: all minecraft:air targets; glass, stone, obsidian, redstone_block, chest, tnt and soul_crystal targets; stick, stone and flint_and_steel; repeats for other mobs, damages and the special flag; blank_soul_shard on spawners (ItemBlankShard has no use code).
trigger_items: blank_soul_shard and vile_sword removed, neither class has use code of its own.
custom_recipe_types soul_forge is right (TESoulForge.java:215-230).
stage_5_neighbors: kept with the draft mark off. The hopper above is valid (plain IInventory, any slot from any side). The chest below is the harness's usual layout but shows nothing here: the forge never pushes items out, so extraction is not covered by this entry.

make e2e-gen was run as the brief asks: it added 2 trigger_items and 67 stage_3_interactions back as drafts. The reviewed file was then restored from target/fleet/scratch/soul-shards-review/reviewed.json.

UNTESTED by this file: the special flag (wither skeleton, zombie villager), left to the contract scenarios as the ticket says (I did not open the contracts to confirm); taking items out of the forge from below, see above.

## Resolution

### 2026-12-28T21:33:56Z · @conductor

tests/e2e_actions.json checked against the Java: 74 stage 3 entries cut to 7 and 2 forge entries added, trigger_items cut to soul_shard, no draft mark left. Do not commit the output of a later make e2
