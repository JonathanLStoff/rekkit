---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-materials-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot, recipes

Write planning/mods/oxidized_shards.contract/<name>.json for the 5, from the Java: every attribute of the outline gets a scenario at its level. Items: sprite (soulshards-i.png#1, #3, #18, #34), max_stack 64, durability null. Craft in the player's grid or a crafting table through its slots; smelt soul sand in a vanilla furnace. The soul forge's own recipes are not here. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~80k tokens.
Covers: vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot, recipes
Read first: spec Materials, 7. Recipes
Java: SoulShards#init
Files: planning/mods/oxidized_shards.contract/vile_dust.json, planning/mods/oxidized_shards.contract/corrupted_essence.json, planning/mods/oxidized_shards.contract/corrupted_fragment.json, planning/mods/oxidized_shards.contract/corrupted_ingot.json, planning/mods/oxidized_shards.contract/recipes.json

## Comments

### 2026-12-28T16:19:48Z · @test-smith

[test-smith] done: Contracts A written for vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot and recipes: 12 scenarios, every outlined attribute covered. None has been played: the port does not exist yet.
Files: planning/mods/oxidized_shards.contract/vile_dust.json, planning/mods/oxidized_shards.contract/corrupted_essence.json, planning/mods/oxidized_shards.contract/corrupted_fragment.json, planning/mods/oxidized_shards.contract/corrupted_ingot.json, planning/mods/oxidized_shards.contract/recipes.json
STATUS: done
TESTS: 12 scenarios added (6 crafts that must work, 5 that must be refused, 1 smelt), 0 played.
CHECKS: contract-check reports only the 10 '[missing -> content-author] in the contract, not in the port' lines, nothing about the format or an uncovered attribute. e2e-gen: nothing new.
E2E: dry-run could not run ('no mod oxidized_shards under mods/'); cargo test could not run (no mods/oxidized_shards/Cargo.toml). Both need the mod's crate; rerun them once it exists.
HOW: crafts go through a vanilla crafting table (hotbar slots 0-8, grid 100-108, result 200), each checks the laid grid, the result, and that the ingredients were used up, or came back when refused. The smelt uses furnace slots 300 input, 301 fuel, 302 output. Slot ids were confirmed in horizon's inventory_slots.rs. Did not see the contract_b folder.
UNTESTED: a small experience value on the vile dust recipe. The Java gives 0.0F (SoulShards#init line 132); the scenario checks for 0 points after taking 2 dust, which catches a value of 0.5 or more for certain, but a smaller one (such as vanilla's usual 0.1) only by chance. The builder should set experience 0 in the recipe JSON and a cargo test could check it. The soul forge's own recipes are not here, as the ticket says.

## Resolution

### 2026-12-28T16:19:48Z · @conductor

Contracts A written for vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot and recipes: 12 scenarios, every outlined attribute covered. None has been played: the port does not exist yet
