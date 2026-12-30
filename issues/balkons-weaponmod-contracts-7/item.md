---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-spears-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): spears

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Throw: the hand is empty, one balkons_weaponmod:spear entity near. The flying spear itself is in the entities part's spear.json: do not test its hit again. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_spear, stone_spear, iron_spear, diamond_spear, golden_spear, spears
Read first: spec Melee: hits, wear and blocking, Throwing spears, knives and javelins, Weapon knockback
Files: planning/mods/balkons_weaponmod.contract/wooden_spear.json, planning/mods/balkons_weaponmod.contract/stone_spear.json, planning/mods/balkons_weaponmod.contract/iron_spear.json, planning/mods/balkons_weaponmod.contract/diamond_spear.json, planning/mods/balkons_weaponmod.contract/golden_spear.json, planning/mods/balkons_weaponmod.contract/spears.json

## Comments

### 2026-12-30T02:31:00Z · @test-smith

[test-smith] done: Writer A contracts for the five spears (9 scenarios each) and the spears feature (2). Every outline attribute of the six ids is covered. contract-check adds no file-shape problem. Not played: the port does not exist yet.
Files: planning/mods/balkons_weaponmod.contract/wooden_spear.json, planning/mods/balkons_weaponmod.contract/stone_spear.json, planning/mods/balkons_weaponmod.contract/iron_spear.json, planning/mods/balkons_weaponmod.contract/diamond_spear.json, planning/mods/balkons_weaponmod.contract/golden_spear.json, planning/mods/balkons_weaponmod.contract/spears.json
From the mod's Java: SPEAR row = uses x1.0, damage 3 + 2m, dig speed 1.0, push 0.2 (gold 0.4), wear 1 a hit and 0 a block. NOT from Java: the material uses (59/131/250/1561/32), m (0/1/2/3/0) and enchantability (15/5/14/10/22) are vanilla 1.2.5's own table, which is not in the decompiled tree; they equal the spec's. No spec error found for spears. Scenarios that take a side: '<material> spear is crafted...' depends on the open vanilla spear question (same grid); '<material> spear with its durability used up breaks on the hit' starts at the maximum because the original breaks only past it and 26.4.1 at it; '<material> spear changes neither reach nor swing speed' follows Q-O4; '<material> spear is offered nothing by the enchanting table' follows the spec and memory of 1.2.5's rules, not mod Java; 'with can-throw-spear off...' use the settings table name general, as the cannon and dynamite contracts do. Not tested: the sprint extra of the push, crafting-grid repair, reach through a component other than the attribute.

## Resolution

### 2026-12-30T02:31:00Z · @conductor

Writer A contracts for the five spears (9 scenarios each) and the spears feature (2). Every outline attribute of the six ids is covered. contract-check adds no file-shape problem. Not played: the port
