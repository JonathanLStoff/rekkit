---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-materials-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot, recipes

Write planning/mods/oxidized_shards.contract_b/<name>.json for the 5, from the Java: every attribute of the outline gets a scenario at its level. Items: sprite (soulshards-i.png#1, #3, #18, #34), max_stack 64, durability null. Craft in the player's grid or a crafting table through its slots; smelt soul sand in a vanilla furnace. The soul forge's own recipes are not here. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~80k tokens.
Covers: vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot, recipes
Read first: spec Materials, 7. Recipes
Java: SoulShards#init
Files: planning/mods/oxidized_shards.contract_b/vile_dust.json, planning/mods/oxidized_shards.contract_b/corrupted_essence.json, planning/mods/oxidized_shards.contract_b/corrupted_fragment.json, planning/mods/oxidized_shards.contract_b/corrupted_ingot.json, planning/mods/oxidized_shards.contract_b/recipes.json

## Comments

### 2026-12-28T15:50:04Z · @test-smith

[test-smith] done: Wrote the 5 contract_b files (8 level-2 scenarios); every outlined attribute is in a scenario's covers. JSON is valid; no scenario has been played, because the mod has no crate yet.
Files: planning/mods/oxidized_shards.contract_b/vile_dust.json, planning/mods/oxidized_shards.contract_b/corrupted_essence.json, planning/mods/oxidized_shards.contract_b/corrupted_fragment.json, planning/mods/oxidized_shards.contract_b/corrupted_ingot.json, planning/mods/oxidized_shards.contract_b/recipes.json, mods/oxidized_shards/tests/e2e_actions.json
STATUS: done
TESTS: 8 scenarios added, none played. cargo test could not run: mods/oxidized_shards/Cargo.toml does not exist yet (step 2, before any code).
E2E: dry-run could not run: 'no mod oxidized_shards under mods/'.
UNTESTED: no outlined attribute lacks a scenario. The no-experience check (SoulShards#init line 132, 0.0F) is weak: it smelts only two items, so a small fractional experience value could still round to 0 points; the recipe JSON should be checked for experience 0. Sprite, max_stack 64 and durability null are facts for contract-check and the harness, not scenarios.
Slot ids: crafting grid 100-108 and result 200 come from equivalent_rust_2.contract/klein_star_ein.json; furnace 300 input, 301 fuel, 302 result come from lines of scripts/e2e_probes.py shown by a grep. A full read of that script was refused by the hook and not retried. A live run has not confirmed them here.
make e2e-gen, one of the brief's checks, wrote mods/oxidized_shards/tests/e2e_actions.json, which is not among this ticket's files. Its draft entries were not reviewed and still carry the draft mark.
Independence: I did not open or search oxidized_shards.contract.

## Resolution

### 2026-12-28T15:50:08Z · @conductor

Wrote the 5 contract_b files (8 level-2 scenarios); every outlined attribute is in a scenario's covers. JSON is valid; no scenario has been played, because the mod has no crate yet.
