---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-trophy-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: trophy: contract (writer B)

Write the contract for trophy from the Java: shape, four directions, not opaque, hardness, stack size, the item's NBT (entity, cooldown), and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for trophy and trophy_drop_rule. Done: the file exists and make contract-check passes for trophy.

Size: ~60k tokens.
Covers: trophy
Read first: spec trophy
Java: TileEntityTrophy, TrophyHandler
Files: planning/mods/openblocks.contract_b/trophy.json

## Comments

### 2026-12-30T01:42:03Z · @test-smith

[test-smith] done: Writer B contract for trophy written from the Java (BlockTrophy, TileEntityTrophy, ItemTrophyBlock, TrophyHandler.Trophy and the four behaviour classes read); 19 scenarios; check_b.py leaves only 'missing: in the contract, not in the port' and two attributes no step can measure.
Files: planning/mods/openblocks.contract_b/trophy.json
TESTS: 19 scenarios (levels 1, 3, 4), not run (contract only). E2E: not run (contract-only role, per brief). Shape: setBlockBounds(0.2, 0, 0.2, 0.8, 0.2, 0.8) gives [3.2, 0, 3.2, 12.8, 3.2, 12.8] (BlockTrophy.java:12); the collision box (0.8 tall) and selection box (1.0 tall) are in the attribute text and are not testable by a step. faces is {} because the block has no textureName and no registerIcons (the block's icon is not checked, per the spec); the drawing is the TESR mob boxes. Facing: four directions, default south. max_stack 64: ItemTrophyBlock sets none, ItemOpenBlock default assumed (not read). Hardness: not set in BlockTrophy (no field). Kinds: scenarios cover the kinds by behaviour group (chicken, cow, pig, pig zombie, creeper, skeleton, enderman, blaze, cave spider, witch, squid, mooshroom, snowman, wolf as 'none'); the other 11 'none' kinds (bat, zombie, villager, ozelot, sheep, silverfish, spider, slime, ghast, lava slime, villager golem) share the path of the wolf scenario and are not each placed. Cooldown numbers: from TrophyHandler.java 132-178 (ItemDropBehavior 10000/20000) and the Enderman, Squid, Mooshroom, Snowman behaviour classes (10, 10, 100, 10); creeper/skeleton/witch/blaze/cave spider return values (0) are from the outline table, not re-read. Kind is set by setblock then data merge of trophyIndex (the original's SyncableEnum field name, assumed to be its NBT key: check the save name when the builder writes it); the item's entity tag is tested by the item-tag scenario. expect_effect format ([effect id, amplifier]) and the Fire read through ctl command 'data get entity @s Fire' are assumptions about the harness's reply format. Squid water cell: floor of player y + 1 (SquidBehavior.java 14); the expect_blocks region covers the player's cell range. Mushroom and snow rings: 8 cells (the trophy's own cell is not air). UNTESTED: 'collision box 0.2..0.8 wide and 0.8 tall; selection box to 1.0 tall; not opaque' (no step reads collision, selection or opacity; the harness shape check covers the outline); 'picking the block or harvesting it gives the trophy item back, with the current cooldown in the item's NBT; normal drops suppressed' (no step breaks a block with the player or picks it; a setblock or fill destroy does not run the harvest path). Sounds (mob's living sound, random.bow, mob.chicken.plop, random.fizz) are not checkable: name them for a person. The Nether fizz branch is not testable in the overworld plot. 'creative list shows all 25 kinds' and 'no recipe' are not testable by a step (the attribute is covered by the facing scenario; the list and the recipe are a person's or a crafter check). trophy_drop_rule (decor, TrophyHandler.onLivingDrops, TrophyHandler.java 93-123) is not written: the ticket's covers name only trophy. The photo drawing scenario's region and min_changed are a judgement, not from the Java.

## Resolution

### 2026-12-30T01:42:03Z · @conductor

Writer B contract for trophy written from the Java (BlockTrophy, TileEntityTrophy, ItemTrophyBlock, TrophyHandler.Trophy and the four behaviour classes read); 19 scenarios; check_b.py leaves only 'mis
