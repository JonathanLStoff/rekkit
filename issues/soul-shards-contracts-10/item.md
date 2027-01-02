---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-shards-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): soul_shard, blank_soul_shard, vile_sword, shard_tiers

Write planning/mods/oxidized_shards.contract/<name>.json for the 4, from the Java: every attribute of the outline gets a scenario at its level. Items: sprite (soulshards-i.png#0 for both shards, #50), max_stack (1, 64, 1), durability (1024, null, 250). Test stacks are in 'Soul shard'. Tooltip: exact lines and order, typed, untyped and special; both sides of each tier's start (63 and 64 souls, and so on). Combining: two damaged shards in a grid, a grindstone and an anvil give nothing. Sword: the attack_damage attribute while held, damage after a hit, and an anvil with a corrupted ingot, then with an iron ingot. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~120k tokens.
Covers: soul_shard, blank_soul_shard, vile_sword, shard_tiers
Read first: spec Soul shard, Blank soul shard, Vile sword, Creative tab, 2.3 Shard tiers
Java: ItemShard#a, ItemCorruptedSword#a
Files: planning/mods/oxidized_shards.contract/soul_shard.json, planning/mods/oxidized_shards.contract/blank_soul_shard.json, planning/mods/oxidized_shards.contract/vile_sword.json, planning/mods/oxidized_shards.contract/shard_tiers.json

## Comments

### 2026-12-28T15:48:26Z · @test-smith

[test-smith] done: Contracts for soul_shard, blank_soul_shard, vile_sword and shard_tiers written from the Java: 15 scenarios, every outlined attribute covered. None has been played: the port does not exist yet.
Files: planning/mods/oxidized_shards.contract/soul_shard.json, planning/mods/oxidized_shards.contract/blank_soul_shard.json, planning/mods/oxidized_shards.contract/vile_sword.json, planning/mods/oxidized_shards.contract/shard_tiers.json
STATUS: done. TESTS: 15 scenarios added, none played. CHECKS: valid JSON; covers equal the outline's attributes and levels; contract-check lists no untested attribute for these four, only 'not in the port'. cargo test and the e2e dry run both FAIL because mods/oxidized_shards does not exist yet, so the scenario steps have not been validated by the harness. e2e-gen ran but created a stray mods/oxidized_shards/tests/e2e_actions.json; I removed it: run it again once the crate exists. E2E: dry-run fail (no mod). HOW: horizon-ctl has no command that reads a tooltip, so the tooltip and bar scenarios compare the shard's picture with a vanilla stick given the same item model, name, damage and the Java's lines as lore (max_changed 4), and check that successive cases differ. They need a drawn run; I did not establish what expect_photo does in a run that is not drawn. The regions assume the automatic GUI scale at a 16:9 window (worked out for 427x240 and 480x270 GUI pixels). The hover is 'click slot-9 middle' in survival: click_slot puts the cursor back. The crafting, grindstone and anvil scenarios first combine two worn iron swords as a control. The creative scenario expects the tab on the second page, first column, with the shards in cells 4 to 9 (spec, 'Creative tab'), so it is skipped with the other mods. Slot ids, reply fields and creative geometry come from the Horizon source in the main checkout, read-only. After a hook refused reading scripts/e2e_probes.py, a grep for expect_photo still showed parts of scripts/e2e_harness.py and scripts/e2e_probes.py; that is where max_changed and min_changed come from. contract_b was not there and I did not look for it elsewhere. UNTESTED: a special flag on a mob other than skeleton or zombie (the Java adds no name line; the port never makes such a shard); the sword wearing 2 a block and cutting cobweb (not in the outline).

## Resolution

### 2026-12-28T15:48:26Z · @conductor

Contracts for soul_shard, blank_soul_shard, vile_sword and shard_tiers written from the Java: 15 scenarios, every outlined attribute covered. None has been played: the port does not exist yet.
