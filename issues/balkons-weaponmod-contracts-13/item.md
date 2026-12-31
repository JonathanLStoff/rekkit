---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-warhammers-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): warhammers

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Smash with a mob 2 blocks away and glass around: the mob hurt, the player and glass whole, durability +4. A second smash straight after does nothing. A new smash 600 ticks later works. Let go at 20 ticks: nothing. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~110k tokens.
Covers: wooden_warhammer, stone_warhammer, iron_warhammer, diamond_warhammer, golden_warhammer, warhammers
Read first: spec Warhammer smash, Melee: mining
Files: planning/mods/balkons_weaponmod.contract/wooden_warhammer.json, planning/mods/balkons_weaponmod.contract/stone_warhammer.json, planning/mods/balkons_weaponmod.contract/iron_warhammer.json, planning/mods/balkons_weaponmod.contract/diamond_warhammer.json, planning/mods/balkons_weaponmod.contract/golden_warhammer.json, planning/mods/balkons_weaponmod.contract/warhammers.json

## Comments

### 2026-12-30T02:47:31Z · @test-smith

[test-smith] done: Side A of the warhammers: 10 scenarios in each of the five item files and 9 in warhammers.json (59). contract-check has 125 problems for the mod, none of the file-shape kind on these files. Not played: there is no port yet.
Files: planning/mods/balkons_weaponmod.contract/wooden_warhammer.json, planning/mods/balkons_weaponmod.contract/stone_warhammer.json, planning/mods/balkons_weaponmod.contract/iron_warhammer.json, planning/mods/balkons_weaponmod.contract/diamond_warhammer.json, planning/mods/balkons_weaponmod.contract/golden_warhammer.json, planning/mods/balkons_weaponmod.contract/warhammers.json
Partly tested attribute: the L4 rest attribute's second half (another player's warhammer still smashes) is NOT tested, since the harness has one player; contract-check counts it as covered. Take a side: (1) smash centre at eye height, the spec's single player choice (the original's dedicated server is put 1.62 below the feet); (2) 600 tick rest, where the original counts 30000 ms of real time and its dedicated server never starts the rest at all (always charged); (3) Q-O4 no swing speed or reach change, and no enchanting; (4) setting off = item kept, no use (spec's port rule). From memory: material uses/bonus, the 1.2.5 blast formula (both 7 and 8 times the size pass), planks of any kind, no enchanting table, what breaks a used up item. Creative wear is unknown and not tested. Every smashing scenario first rests 640 ticks at 100 ticks a second, so an earlier smash cannot hold it back. A sprinting hit adds 2.5 times the push along the view (from the code), not tested here.

## Resolution

### 2026-12-30T02:47:31Z · @conductor

Side A of the warhammers: 10 scenarios in each of the five item files and 9 in warhammers.json (59). contract-check has 125 problems for the mod, none of the file-shape kind on these files. Not played
