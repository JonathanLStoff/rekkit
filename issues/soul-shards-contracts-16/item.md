---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:other-tests-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): soul_stealer, settings

Write planning/mods/oxidized_shards.contract_b/soul_stealer.json and settings.json (scenarios only), from the Java: every attribute of the two in the outline gets a scenario at its level. Kills: a player holding a vile_sword with oxidized_shards:soul_stealer at levels 1 and 5, and one without, a typed shard in the hotbar, a summoned NoAI mob; compare the shard's damage before and after (2, 6 and 1 souls). Where it goes: /enchant on a vile_sword (levels 1 and 5 work, 6 does not) and on an iron_sword (refused). The table: the /item modify command of 'Soul Stealer in detail', repeated on about 40 vile swords, then on iron swords. Setting: the file cannot be changed in a scenario, so test the default: a pig shard of 100 souls on a pig spawner in survival mode has 300. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: both files are valid JSON and every attribute is in a scenario's covers.

Size: ~70k tokens.
Covers: soul_stealer, settings
Read first: spec Soul Stealer in detail, Setting between_Tiers, Soul collection in detail, Shard on a spawner, Soul shard
Java: EnchantmentSoulStealer:3-28, CommonProxy#processShard, SoulShards:99-101
Files: planning/mods/oxidized_shards.contract_b/soul_stealer.json, planning/mods/oxidized_shards.contract_b/settings.json

## Comments

### 2026-12-28T15:58:24Z · @test-smith

[test-smith] done: Contract B for soul_stealer (6 scenarios) and settings (1) written from the Java; valid JSON, all 4 attributes covered at their level. Never played: the mod does not exist yet.
Files: planning/mods/oxidized_shards.contract_b/soul_stealer.json, planning/mods/oxidized_shards.contract_b/settings.json
STATUS: done
TESTS: 7 scenarios added, none played in the game (no port yet), so none has been seen to fail or pass.
E2E: dry-run could not run: 'no mod oxidized_shards under mods/'. cargo test could not run either: mods/oxidized_shards/Cargo.toml does not exist. Both are expected before the mod's first code. make e2e-gen ran and added nothing.
CHOICES: the plain-sword kill also has Soul Stealer 5 swords in the hotbar and off hand, since processShard reads only the held item (player.bD()). The table test puts the swords on 64 armor stands instead of about 40 in the inventory, so one command enchants them all; at 1 in 5 each, missing on all 64 is about 1 in a million. It first checks that all 64 swords of each kind got some enchantment, so 'never on iron' cannot pass because the command did nothing. The refusals match vanilla's /enchant messages and also check the sword is unchanged; Sharpness then goes on the same sword, to show the command works there.
UNTESTED: kills at Soul Stealer 2 to 4 (the ticket asked for 1 and 5); the anvil and the enchanted book (spec detail, not an outline attribute); a changed between_Tiers (a scenario cannot change the file).
The other writer's folder (oxidized_shards.contract) was not opened, listed or searched.

## Resolution

### 2026-12-28T15:58:24Z · @conductor

Contract B for soul_stealer (6 scenarios) and settings (1) written from the Java; valid JSON, all 4 attributes covered at their level. Never played: the mod does not exist yet.
