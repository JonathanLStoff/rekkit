---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-small-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: filledbucket / tank_item / xp_orb_no_fly: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. filledbucket: meta xpbucket, one item of 1000 mB xpJuice. tank_item: keeps its NBT fluid, stack size from the Java. xp_orb_no_fly: bounds, pickup, value, tracking 64 blocks, despawn at 6000 ticks, never follows a player.

Size: ~90k tokens.
Covers: filledbucket, tank_item, xp_orb_no_fly
Read first: spec Systems, Complete registry (this part), Tank (block `tank`), XP orb that does not fly (entity `xp_orb_no_fly`)
Java: ItemFilledBucket, MetasBucket, ItemTankBlock, EntityXPOrbNoFly
Files: planning/mods/openblocks.contract_b/filledbucket.json, planning/mods/openblocks.contract_b/tank_item.json, planning/mods/openblocks.contract_b/xp_orb_no_fly.json

## Comments

### 2026-12-30T01:29:32Z · @test-smith

[test-smith] done: Writer B contract files for filledbucket, tank_item and xp_orb_no_fly written; py -3 target/fleet/check_b.py passes for all three except 'in the contract, not in the port' and one untestable tank_item attribute (named below).
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/filledbucket.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/tank_item.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/xp_orb_no_fly.json
TESTS/E2E: no code, nothing built or run. filledbucket: sprite openblocks/textures/items/xpbucket.png (MetasBucket.xpbucket -> MetaGeneric('xpbucket')), max_stack 1 (ItemFilledBucket ctor), durability null; 4 scenarios: survival fill (1000 mB, empty minecraft:bucket back), creative keeps the bucket (ItemTankBlock/ItemUtils.consumeItem rule), two buckets to 2000 mB, and a photo diff of the held filled bucket against the vanilla bucket for the contained-fluid attribute (a photo diff only proves the model differs; the fluid tint itself is a person's check). tank_item: sprite openblocks/textures/blocks/tank.png (the block's own icon), max_stack 64 (Java default, ItemOpenBlock does not set it), durability null; name 'Liquid XP Tank' and tooltip '1000 mB (6%)' from ItemTankBlock#func_77653_i and #func_77624_a and lang tile.openblocks.tank.filled.name=%s Tank, fluid.OpenBlocks.xpjuice=Liquid XP. The stack-sharing attribute ('a stack of n tanks shares the fluid...') is left uncovered: no step fills or drains an item (IFluidContainerItem), so it cannot be measured; check_b reports it as a blocker, which is expected. Capacity 16000 is checked only as a stored 16000 (an over-capacity fill is not reachable by steps). ASSUMED: ctl inventory shows the held item's name and lore (harness wish if it does not). xp_orb_no_fly: the check prints nothing for it (no outline entry it can see), so its covers use the ticket's words: pickup, value (50 points by a survival pickup of a shower's 1000 mB cycle, orbs 37,7,3,3 with the vanilla split), never follows a player (4 orbs stay put with no orb within 2 blocks of a player 3 away), despawn at 6000 ticks (5980 still there, +30 gone). Not testable by a step, left out: tracking 64 blocks and update rate (registration constants, EntityRegistry line 342), bounds (no step measures an entity's box). Long wait: the despawn scenario waits about 6000 ticks; the harness may cap waits. Orb merging: the scenarios assume the port does not merge orbs in one cell (vanilla 1.7.10 does not, the Java is not in this decompile). ASSUMED names a builder must confirm: openblocks:filledbucket (one meta, so no data), openblocks:tank, the Forge root NBT of a fluid tank (FluidName, Amount, Empty), fluid name xpjuice, the custom_data syntax on the tank item, expect_photo without a gauge. Writer A's folder was not opened or searched (the check's message mentioned a file in it; ignored).

## Resolution

### 2026-12-30T01:29:33Z · @conductor

Writer B contract files for filledbucket, tank_item and xp_orb_no_fly written; py -3 target/fleet/check_b.py passes for all three except 'in the contract, not in the port' and one untestable tank_item
