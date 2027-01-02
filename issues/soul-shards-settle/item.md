---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- step:2
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: settle the differences between the two contract sets

Settle the 26 differences `make contract-compare MOD=oxidized_shards` lists between planning/mods/oxidized_shards.contract/ and planning/mods/oxidized_shards.contract_b/. Correct both files of each pair until the command lists none.

Most are form, not fact: `id` or `type` written by A only, `use: null` written by B only (the format: `make contract-check SCHEMA=1`). Two are about soul_forge: A writes `faces.side`, B writes left, right and back (all the same sprite, soulshards-b.png#17); and `active_faces` is in A only. Settle these from BlockSoulForge:92-104 and 139-145 (which sprite each side has, lit and unlit), not from either file.

Do not drop or change a scenario. Do not run the --merge: the conductor does.

## Comments

### 2026-12-28T16:34:48Z · @test-smith

[test-smith] done: All 26 contract differences settled from the Java; contract-compare lists 0, all 137 + 152 scenarios unchanged.
Files: planning/mods/oxidized_shards.contract/corrupted_essence.json, planning/mods/oxidized_shards.contract/corrupted_fragment.json, planning/mods/oxidized_shards.contract/corrupted_ingot.json, planning/mods/oxidized_shards.contract/vile_dust.json, planning/mods/oxidized_shards.contract_b/blank_soul_shard.json, planning/mods/oxidized_shards.contract_b/cage_filling.json, planning/mods/oxidized_shards.contract_b/cage_spawning.json, planning/mods/oxidized_shards.contract_b/corrupted_essence.json, planning/mods/oxidized_shards.contract_b/corrupted_fragment.json, planning/mods/oxidized_shards.contract_b/corrupted_ingot.json, planning/mods/oxidized_shards.contract_b/recipes.json, planning/mods/oxidized_shards.contract_b/settings.json, planning/mods/oxidized_shards.contract_b/shard_tiers.json, planning/mods/oxidized_shards.contract_b/shard_types.json, planning/mods/oxidized_shards.contract_b/soul_cage.json, planning/mods/oxidized_shards.contract_b/soul_collection.json, planning/mods/oxidized_shards.contract_b/soul_forge.json, planning/mods/oxidized_shards.contract_b/soul_shard.json, planning/mods/oxidized_shards.contract_b/soul_stealer.json, planning/mods/oxidized_shards.contract_b/spawner_absorption.json, planning/mods/oxidized_shards.contract_b/vile_dust.json, planning/mods/oxidized_shards.contract_b/vile_sword.json
STATUS: done
TESTS: 0 added; cargo test exits clean but holds 0 tests (scaffold only)
E2E: dry-run pass; e2e-gen added nothing new
SCENARIOS: contract 137 before and after, contract_b 152 before and after; every scenario list equals the one at HEAD.
SOUL FORGE FACES (com/shadwdrgn/soulshards/BlockSoulForge.java, sheet soulshards-b.png by line 37; base index cl = 16 at line 18):
- Placed block, d(world,x,y,z,side), lines 92-104: top cl+4 = #20 (93-95); bottom cl = #16 (97-99); the side equal to the metadata is the front: cl+2 = #18 when burnTime is 0, cl+3 = #19 when burnTime > 0 (101-103); the three other sides cl+1 = #17 (103).
- Lit and unlit differ only on the front (#19 / #18).
- No world, a(side), lines 139-145 (item form): top #20, side 4 #18, every other side #17, the bottom included; never lit.
- Settled as: faces top/bottom/front/side = 20/16/18/17 and active_faces = 20/16/19/17 in both. 'side' is kept because the format defines it as every side not named, and the Java has one expression for the three; B's left/right/back were the same fact.
OTHER 21: id added to 12 files of B; type added to 5 files of B; use: null added to 4 files of A (ItemVileDust, ItemCorruptedEssence, ItemCorruptedFragment, ItemCorruptedIngot override only getTextureFile, so no right-click).
contract-compare: 0 differences; one note stays, 'cage_spawning: only A tests repeat, stall' (not a difference). contract-check (not on the ticket's list) fails with 10 'in the contract, not in the port', as no content exists yet.
UNTESTED: not assessed; this ticket adds no tests.
I read both folders, as the ticket needs; the --merge was not run.
REPORT LOCATION: the stop gate reads the main checkout's inbox, not the worktree's, so this report is in both. It is the only file written in the main checkout; 'files' are relative to the worktree soul-shards-7c1345.

### 2026-12-28T16:34:51Z · @test-smith

[test-smith] done: All 26 contract differences settled from the Java; contract-compare lists 0, all 137 + 152 scenarios unchanged.
Files: planning/mods/oxidized_shards.contract/corrupted_essence.json, planning/mods/oxidized_shards.contract/corrupted_fragment.json, planning/mods/oxidized_shards.contract/corrupted_ingot.json, planning/mods/oxidized_shards.contract/vile_dust.json, planning/mods/oxidized_shards.contract_b/blank_soul_shard.json, planning/mods/oxidized_shards.contract_b/cage_filling.json, planning/mods/oxidized_shards.contract_b/cage_spawning.json, planning/mods/oxidized_shards.contract_b/corrupted_essence.json, planning/mods/oxidized_shards.contract_b/corrupted_fragment.json, planning/mods/oxidized_shards.contract_b/corrupted_ingot.json, planning/mods/oxidized_shards.contract_b/recipes.json, planning/mods/oxidized_shards.contract_b/settings.json, planning/mods/oxidized_shards.contract_b/shard_tiers.json, planning/mods/oxidized_shards.contract_b/shard_types.json, planning/mods/oxidized_shards.contract_b/soul_cage.json, planning/mods/oxidized_shards.contract_b/soul_collection.json, planning/mods/oxidized_shards.contract_b/soul_forge.json, planning/mods/oxidized_shards.contract_b/soul_shard.json, planning/mods/oxidized_shards.contract_b/soul_stealer.json, planning/mods/oxidized_shards.contract_b/spawner_absorption.json, planning/mods/oxidized_shards.contract_b/vile_dust.json, planning/mods/oxidized_shards.contract_b/vile_sword.json
STATUS: done
TESTS: 0 added; cargo test exits clean but holds 0 tests (scaffold only)
E2E: dry-run pass; e2e-gen added nothing new
SCENARIOS: contract 137 before and after, contract_b 152 before and after; every scenario list equals the one at HEAD.
SOUL FORGE FACES (com/shadwdrgn/soulshards/BlockSoulForge.java, sheet soulshards-b.png by line 37; base index cl = 16 at line 18):
- Placed block, d(world,x,y,z,side), lines 92-104: top cl+4 = #20 (93-95); bottom cl = #16 (97-99); the side equal to the metadata is the front: cl+2 = #18 when burnTime is 0, cl+3 = #19 when burnTime > 0 (101-103); the three other sides cl+1 = #17 (103).
- Lit and unlit differ only on the front (#19 / #18).
- No world, a(side), lines 139-145 (item form): top #20, side 4 #18, every other side #17, the bottom included; never lit.
- Settled as: faces top/bottom/front/side = 20/16/18/17 and active_faces = 20/16/19/17 in both. 'side' is kept because the format defines it as every side not named, and the Java has one expression for the three; B's left/right/back were the same fact.
OTHER 21: id added to 12 files of B; type added to 5 files of B; use: null added to 4 files of A (ItemVileDust, ItemCorruptedEssence, ItemCorruptedFragment, ItemCorruptedIngot override only getTextureFile, so no right-click).
contract-compare: 0 differences; one note stays, 'cage_spawning: only A tests repeat, stall' (not a difference). contract-check (not on the ticket's list) fails with 10 'in the contract, not in the port', as no content exists yet.
UNTESTED: not assessed; this ticket adds no tests.
I read both folders, as the ticket needs; the --merge was not run.
REPORT LOCATION: the stop gate reads the main checkout's inbox, not the worktree's, so this report is in both. It is the only file written in the main checkout; 'files' are relative to the worktree soul-shards-7c1345.

### 2026-12-28T16:34:51Z · @conductor

Report filed, status not changed to done: issuectl close soul-shards-settle: Error: validation: issue soul-shards-settle already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:34:49Z · @conductor

All 26 contract differences settled from the Java; contract-compare lists 0, all 137 + 152 scenarios unchanged.
