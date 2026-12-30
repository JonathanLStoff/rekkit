---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-battleaxes-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): battleaxes

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Block: the same mob or damage hit with and without the raised axe, half as much. Logs against planks for the speed. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_battleaxe, stone_battleaxe, iron_battleaxe, diamond_battleaxe, golden_battleaxe, battleaxes
Read first: spec Melee: hits, wear and blocking, Melee: mining
Files: planning/mods/balkons_weaponmod.contract/wooden_battleaxe.json, planning/mods/balkons_weaponmod.contract/stone_battleaxe.json, planning/mods/balkons_weaponmod.contract/iron_battleaxe.json, planning/mods/balkons_weaponmod.contract/diamond_battleaxe.json, planning/mods/balkons_weaponmod.contract/golden_battleaxe.json, planning/mods/balkons_weaponmod.contract/battleaxes.json

## Comments

### 2026-12-30T02:41:20Z · @test-smith

[test-smith] done: Writer A contracts for the battleaxes: 5 item files with 9 scenarios each and battleaxes.json with 3. Every outline attribute is covered. contract-check lists no file-shape problem for them. Not played in a game.
Files: planning/mods/balkons_weaponmod.contract/wooden_battleaxe.json, planning/mods/balkons_weaponmod.contract/stone_battleaxe.json, planning/mods/balkons_weaponmod.contract/iron_battleaxe.json, planning/mods/balkons_weaponmod.contract/diamond_battleaxe.json, planning/mods/balkons_weaponmod.contract/golden_battleaxe.json, planning/mods/balkons_weaponmod.contract/battleaxes.json
From the Java: durability uses x 0.7 cut (41/91/175/1092/22), damage 6 + 2 x bonus (6/8/10/12/6), wear 1 a hit and 2 a mined block (also blocks that break at once), speed 3.0 on the log block id only and 1.5 on all else for every material, no armour-ignoring damage, push 0.8 (gold 1.0) and 0.4 up, block on right-click, no dispenser case. Material uses, bonuses and which vanilla block the log field is are from memory. No contradiction found with the spec sections read (2.1, 2.5, Melee). Scenarios that take a side: 'changes neither reach nor swing speed' (Q-O4), 'is offered nothing by the enchanting table' (spec's proposal, 1.2.5 rules from memory). Not tested: maximum wear minus one; a sprinting attacker's extra push (2.5 x strength, in the Java); that the block starts with no delay; other wood species' logs. The two mining-speed scenarios time the break step by game time with tolerances of 7 to 10 ticks, never played: widen from a run's numbers only if the overhead of the break step varies.

## Resolution

### 2026-12-30T02:41:20Z · @conductor

Writer A contracts for the battleaxes: 5 item files with 9 scenarios each and battleaxes.json with 3. Every outline attribute is covered. contract-check lists no file-shape problem for them. Not playe
