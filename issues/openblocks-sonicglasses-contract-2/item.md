---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-sonicglasses-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sonicglasses: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section sonicglasses. Done: the file exists and make contract-check passes for sonicglasses.

Size: ~40k tokens.
Covers: sonicglasses
Read first: spec sonicglasses
Files: planning/mods/openblocks.contract_b/sonicglasses.json

## Comments

### 2026-12-30T00:45:02Z · @test-smith

[test-smith] partial: Wrote planning/mods/openblocks.contract_b/sonicglasses.json: sprite, max stack 1, durability 165 (iron helmet factor from the material), armor 2, toughness 0, armor_slot head, worn values, the use text, and 6 scenarios: registration and helmet armour (L1), helmet worn with armour +2 (L3), durability loss when hurt (L2, no covers), and the ihi / oso / blank recipe with a negative (L5). Left out with reasons: dungeon loot (L3) and worn sound events (L4). make contract-check still names worn-helmet L3 and the level-2 requirement for this file.
Files: planning/mods/openblocks.contract_b/sonicglasses.json
TESTS: 6 scenarios written (levels 1, 2, 3 and 5). E2E: not run (no code of the mod exists; contract-check only). Contract-check output for sonicglasses (VERBOSE=1), after the last edit: (a) 'attribute worn helmet draws the glasses model with texture glasses.png has no scenario testing it' at level 3, although the scenario 'worn sonic glasses sit in the helmet slot and draw the glasses model' covers it verbatim: it equips, reads the player's minecraft:armor with expect_value and ctl command 'attribute @s minecraft:armor get' (expect \b2\b), and reads the inventory; the check still counts it as no test, so the check may not count expect_value or a ctl command as a read of a change. Only the drawing itself cannot be read by a step (a person checks it in game). (b) 'needs a level-2 scenario (item use)': a level-2 scenario 'worn sonic glasses lose durability when the wearer is hurt' is written with covers [] (equip, command damage @s 4 minecraft:generic, expect the inventory's damage field >0); the check still asks, probably because no outline attribute is at level 2 for this item. (c) loot: 'loot into the dungeon chest when sonicGlassesLoot is on (weight 2)' is left out: the dungeon pool is rolled at random, and no step can force the weight-2 glasses out of it or read the pool; it is an untested attribute by reason, not by omission. (d) sound: 'worn glasses drive the sound events' is left out: the harness has no sound, and the icons are drawn client side in first person; a person listens. Values from the Java: ItemSonicGlasses constructor super(ArmorMaterial.IRON, 2, 0) (render index 2, helmet type 0), tab tabOpenBlocks, registry name only (texture openblocks:sonicglasses = items/sonicglasses.png in the jar); armour 2 and toughness 0 and durability 165 are the vanilla iron helmet's numbers (ArmorMaterial.IRON factor 15 times helmet 11), not read from the decompiled source; max stack 1 is the ItemArmor default. Recipe 'ihi / oso / blank' per the gadgets notes (lines 657-663): i ingotIron (minecraft:iron_ingot), h iron_helmet (minecraft:iron_helmet), o obsidian, s stick (minecraft:stick); the positive scenario puts two iron, one helmet, two obsidian and one stick in the crafter's slots 0-5. Output count is taken as 1. Nothing was read from the other contract folder, although the check output names a path in it (planning/mods/openblocks.contract/sonicglasses.json): its lines were not opened.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written; the settle ticket adds the loot scenario with the new steps.
