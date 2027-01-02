---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-small-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: filledbucket / tank_item / xp_orb_no_fly: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. filledbucket: meta xpbucket, one item of 1000 mB xpJuice. tank_item: keeps its NBT fluid, stack size from the Java. xp_orb_no_fly: bounds, pickup, value, tracking 64 blocks, despawn at 6000 ticks, never follows a player.

Size: ~90k tokens.
Covers: filledbucket, tank_item, xp_orb_no_fly
Read first: spec Systems, Complete registry (this part), Tank (block `tank`), XP orb that does not fly (entity `xp_orb_no_fly`)
Java: ItemFilledBucket, MetasBucket, ItemTankBlock, EntityXPOrbNoFly
Files: planning/mods/openblocks.contract/filledbucket.json, planning/mods/openblocks.contract/tank_item.json, planning/mods/openblocks.contract/xp_orb_no_fly.json

## Comments

### 2026-12-30T01:31:49Z · @test-smith

[test-smith] done: Contract files for filledbucket (4 scenarios), tank_item (2 scenarios) and xp_orb_no_fly (5 scenarios) written by writer A. make contract-check: no scenario problem for filledbucket or xp_orb_no_fly; tank_item has 3 attributes no step can read (name, tooltip, stack share), named below.
Files: planning/mods/openblocks.contract/filledbucket.json, planning/mods/openblocks.contract/tank_item.json, planning/mods/openblocks.contract/xp_orb_no_fly.json
E2E: not run (no build, per brief). Writer A did not open openblocks.contract_b. filledbucket: sprite is null. The MetaGeneric('xpbucket') texture name does not name a file in the jar (no xpbucket.png, and no generic sheet found by name), so no sprite can be given from the Java or the archive; max_stack 1 (ItemFilledBucket ctor, func_77625_d(1)); durability null. Its 4 scenarios: two given buckets are two stacks of one (expect_slot 0 and 1); one bucket into a tank gives 1000 mB; survival right-click fills and returns minecraft:bucket, the xp bucket is gone; a photo compare of a held xp bucket against a held vanilla bucket (proxy for the contained-fluid layer: it shows the item differs, not the fluid colour; a person checks the colour). tank_item: sprite openblocks/textures/blocks/tank.png (the block's own sprite), max_stack 64 (ItemTankBlock sets no stack size), durability null. Its 2 scenarios: a plain tank placed by hand takes 1000 mB (no tag, buckets fill it); a filled tank (4000 mB) broken in survival drops the tank item with its tag 'tank' (Amount read from the item's custom data). UNTESTED by any step, with the reason: (1) name '<fluid name> Tank' (Java ItemTankBlock#func_77653_i, lang tile.openblocks.tank.filled.name = '%s Tank', fluid 'Liquid XP'): no step reads an item's display name; (2) tooltip '<amount> mB (<percent>%)' (ItemTankBlock#func_77624_a, format %d mB (%.0f%%), percent max(100/16000 x amount, 1)): no step reads lore; (3) a stack of n tanks shares the fluid (ItemTankBlock#fill/drain divide by n): no step fills or drains a held stack. Also not testable: the placed-with-fluid part of 'a placed filled tank keeps its fluid' (the scenario covers the broken-drop part; the placed part needs a held filled tank, and 'use' takes only the item the test holds, not one picked up); the tank's 16000 capacity is in the tank contract's scenarios. xp_orb_no_fly: 5 scenarios on x = 5, 8, 23, 25 and 12 with area [30, 6] (orbs left by one scenario stay out of radius for the next). The despawn scenario freezes time and uses tick step 5990 then 20 (6000 ticks, Java func_70071_h_: age field_70531_b >= 6000 -> func_70106_y). The lava one checks Pos[1] rises by more than 0.1 in one tick (vy 0.2, the Java sets it before the move). The falling one checks Pos[1] within 0.5 of the floor after 60 ticks (the bounce and the 0.98 drag are not measured: no step reads velocity). The no-fly one puts a value-0 orb 2 blocks from the player and checks it does not come within 1.5 blocks after 60 ticks. The pickup one shows the value: a xpshower cycle at x=12 makes its 50 xp of orbs (37+7+3+3 by orb split, the total is what counts), the shower is removed by setblock air so the player can stand on the orbs, and the player must hold level 4 with 10 points (1.7.10 and modern formula: 7, 9, 11, 13 per level). Not testable: the fizz sound in lava (a person listens), the 64-block tracking range (registration, no step), the bounce and drag numbers (no step reads velocity), the entity's bounds (no step reads a hitbox). Facts used: EntityXPOrbNoFly#func_70071_h_, OpenBlocks#preInit line 342 (XPOrbNoFly, id 709), MetasBucket (enum constant xpbucket = MetaGeneric('xpbucket'), registerAsBucketFor 1000 mB), ItemFilledBucket ctor (stack 1, container Items.bucket), ItemTankBlock#saveTank/readTank (tag 'tank', FluidTank NBT). The fluid's lang is 'fluid.OpenBlocks.xpjuice=Liquid XP'; the xp bucket item id openblocks:xpbucket is the same id tank.json uses. The outline's tank name text was already corrected in planning/mods/openblocks.features.json to '<fluid name> Tank' (the check reads it so), which matches the lang file.

## Resolution

### 2026-12-30T01:31:49Z · @conductor

Contract files for filledbucket (4 scenarios), tank_item (2 scenarios) and xp_orb_no_fly (5 scenarios) written by writer A. make contract-check: no scenario problem for filledbucket or xp_orb_no_fly;
