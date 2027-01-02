---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-shards-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): soul_shard, blank_soul_shard, vile_sword, shard_tiers

Write planning/mods/oxidized_shards.contract_b/<name>.json for the 4, from the Java: every attribute of the outline gets a scenario at its level. Items: sprite (soulshards-i.png#0 for both shards, #50), max_stack (1, 64, 1), durability (1024, null, 250). Test stacks are in 'Soul shard'. Tooltip: exact lines and order, typed, untyped and special; both sides of each tier's start (63 and 64 souls, and so on). Combining: two damaged shards in a grid, a grindstone and an anvil give nothing. Sword: the attack_damage attribute while held, damage after a hit, and an anvil with a corrupted ingot, then with an iron ingot. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~120k tokens.
Covers: soul_shard, blank_soul_shard, vile_sword, shard_tiers
Read first: spec Soul shard, Blank soul shard, Vile sword, Creative tab, 2.3 Shard tiers
Java: ItemShard#a, ItemCorruptedSword#a
Files: planning/mods/oxidized_shards.contract_b/soul_shard.json, planning/mods/oxidized_shards.contract_b/blank_soul_shard.json, planning/mods/oxidized_shards.contract_b/vile_sword.json, planning/mods/oxidized_shards.contract_b/shard_tiers.json

## Comments

### 2026-12-28T15:55:09Z · @test-smith

[test-smith] done: Contract (B) files written for soul_shard, blank_soul_shard, vile_sword and shard_tiers: 16 scenarios, every attribute covered, none played yet (no port exists).
Files: planning/mods/oxidized_shards.contract_b/soul_shard.json, planning/mods/oxidized_shards.contract_b/blank_soul_shard.json, planning/mods/oxidized_shards.contract_b/vile_sword.json, planning/mods/oxidized_shards.contract_b/shard_tiers.json
STATUS: done
TESTS: 16 scenarios written (soul_shard 6, blank_soul_shard 2, vile_sword 3, shard_tiers 5). None has been played: there is no port to play them on. Checked: the JSON parses, every outline attribute is in a covers, every regex compiles, and the slot regexes tell right from wrong on made-up replies.
E2E: dry-run not possible: "[ERROR] no mod 'oxidized_shards' under mods/". cargo test not run (no mods/oxidized_shards/Cargo.toml). e2e-gen not run: the mod does not exist yet.
UNTESTED:
- Tooltip lines as text for typed, special and below-a-start shards: horizon-ctl has no tooltip text. These are photos that only fail when nothing changes; exact lines and order need someone to look (the scenario names say what to see). The tier-start lines are checked as text through the creative search.
- The creative tab's order and its second full shard: the search shows five distinct stacks, not six.
- The bar: photos differ and durability is read; 'none when full' needs a look.
UNSURE until first played: photo regions (window and GUI scale assumed), typing and backspacing in the creative search by ctl type, slot ids 600/601/650 for anvil and grindstone (read from Horizon's source).
From the spec, not from Java I read: the cage's drop of its tier's first soul, the sword's 250 uses and 6 damage. The 62-point ingot repair is vanilla's quarter of 250.
INDEPENDENCE: the brief printed the names of the 15 scenarios already in the other writer's contract. I did not open that folder, but these scenarios are not fully blind to it.

## Resolution

### 2026-12-28T15:55:10Z · @conductor

Contract (B) files written for soul_shard, blank_soul_shard, vile_sword and shard_tiers: 16 scenarios, every attribute covered, none played yet (no port exists).
