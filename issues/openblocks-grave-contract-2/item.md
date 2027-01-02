---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:death-grave-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: grave: contract (writer B)

Write planning/mods/openblocks.contract_b/grave.json from the Java: shape (1 x 0.2 x 1 bounds, not opaque, TESR-only render), facing (four directions, not rotatable with the tool), sprite, stack size, durability, hardness 1.0, blast resistance 2000, and a scenario per attribute of grave in planning/mods/openblocks.parts/death.features.json. The death scenarios count every stack before and after the death: a grave found (each loot stack once in the grave; the grave item consumed only under requiresGraveInInv); none found (each stack once in the world, the grave file a record); void (a death below the bottom limit searches from it upward, no cell below is chosen); keepInventory on (no grave, the player keeps the stacks); the rule openblocks:spawn_graves off (vanilla drop, no grave); a grave carried with requiresGraveInInv on (one grave item consumed) and none carried (the stacks drop as vanilla, none lost); breaking the grave by its owner and by another player (each stack once, the same result). Done: the file exists and make contract-check passes for grave.

Size: ~80k tokens.
Covers: grave
Read first: spec grave, Every stack: where it ends up (each path), What stops a grave (every early exit, in order), grave: breaking (`OpenBlock` base; names fact), Grave placement: the search for a place
Java: TileEntityGrave#robGrave, PlayerDeathHandler#onPlayerDrops
Files: planning/mods/openblocks.contract_b/grave.json

## Comments

### 2026-12-30T01:52:13Z · @test-smith

[test-smith] done: planning/mods/openblocks.contract_b/grave.json written: 13 block attributes each covered by a scenario at the attribute's own level, 25 scenarios including the death, grave-search, void, keepInventory, spawn_graves, requiresGraveInInv, base, rob, skeleton/bat and set_placed_by cases. py -3 target/fleet/check_b.py grave passes (only 'in the contract, not in the port' remains).
Files: planning/mods/openblocks.contract_b/grave.json
STATUS: done. TESTS: 25 scenarios (contract, not Rust). E2E: not run (no build, no game, per brief). Folder openblocks.contract (writer A) was never opened or searched; contract-check was not run; only py -3 target/fleet/check_b.py grave.

SCENARIO LEVELS: each block attribute's L number is the scenario level that covers it (L1: placed facing north, four directions; L3: bounds, owner break, canEntityDestroy, inventory and message after reload, onSoil, drawing photo; L4: the rest). Covers strings have no 'Lx: ' prefix.

DEATH SCENARIOS (features from death.features.json, covered by text in covers): found (each stack once in the grave, none in world or player), keepInventory, openblocks:spawn_graves off, void (y -70 starts at -58; none below), no place (11^3 cube filled with stone; each stack once in the world), nearest free cell (stone at the death cell), requiresGraveInInv with and without a grave item, base (air below: dirt placed, onSoil true).

NOT TESTABLE OR LEFT OUT (in the contract as text, or no step):
- Breaking by another player: the harness has one player; only the owner's break (attack key) is played. The port does not check the breaker, so the result should be the same.
- Rain and thunder for 700 ticks and the sound openblocks:grave.rob: no step reads weather or sounds. The special-action scenario (graveSpecialAction set to 1) tests only that the grave stays.
- hardness 1.0 (in the 'hardness' field), resistance 2000, step sound stone and ground material: no step reads hardness, resistance or sound. The bounds scenario checks the placed block; the shape is the harness's level-1 outline check.
- Creative tab membership: no step.
- Not opaque, not rotatable with the tool: no light or wrench step, so only the four-direction part is tested.
- Drawing geometry (lean, offsets, name text scale, floor on soil): the photo scenario proves only that the grave is drawn; exact pixels are a person's or the harness's pixel check.
- Default chance rolls (graveSpecialAction 0.03, skeletonSpawnRate 0.002): tested at 1.0 through settings; the defaults are not measured.
- destructiveGraves (grave_search, default off) is not covered here: it is a setting of the search, not a grave block attribute.
- Death dump and store files (player_death L1, player_inventory_store): no step reads files; not in this block's contract.
- Skeleton and bat spawn: the check is radius 8 around the scenario origin, not the exact block centre.
- The nearest-first scenario checks only that the grave lands in the distance-1 cells, not the tie order.

ASSUMPTIONS THE BUILDER AND HARNESS MUST CONFIRM (not verified in the harness):
- Death step: {"command": "kill @a"} (no kill step exists in the list).
- Keys and steps: 'attack' for breaking, 'look' as [yaw, pitch] (flag precedent), 'tp' adds 0.5 to x and z (so tp [0,0,0] puts the death cell at (0,0,0)).
- expect_entity radius is taken around the scenario origin.
- Settings keys are death.<port key> from the base.md table (death group).
- Gamerules: keep_inventory and openblocks:spawn_graves.
- NBT names: 'Message' comes from the Java (TAG_MESSAGE). perishedUsername and onSoil are the Java field names; the Java's writeToNBT writes only the inventory and Message, so the username and onSoil are saved by the synced base class, and their tag names were not read. The builder should confirm them against the save.
- The grave's inventory from setblock has one slot (GenericInventory("grave", false, 1)): the shovel and rob scenarios use one stack via item replace container.0. The multi-stack cases use a death, which sizes the inventory to the loot.
- The void scenario assumes (0,-58,0) is air in the test world; if it is not, the grave moves within y -58..-53 and the container checks at that cell fail.
- The 'no place' scenario fills the 11^3 cube with stone through execute positioned {x} {y} {z} with at [0,0,0]; the fill covers the player's own cell.

JAVA FACTS CHECKED: BlockGrave (func_149662_c false, func_149745_a 0, canRotateWithTool false, canEntityDestroy false, size 1 x 0.2 x 1, resistance 2000, TESR_ONLY, FOUR_DIRECTIONS); TileEntityGrave (onSoil starts true, updateBlockBelow on add and neighbour change with dirt or grass; mob roll with IMob count within 7 and 5 cap; bats are not IMob in the Java, so the bat cap is the port rule; onBlockActivated; robGrave with 2001 event, graveSpecialAction, shovel damage 2 only when dropped; ohNoes sets rain and thunder 700). PlayerDeathHandler.onPlayerDrops and findLocation from the spec and the Java.

DECISIONS: 1 to 18 read. Only 13 (OpenBlock hardness 1.0, stone sound) and 16 (block-state names) touch the grave; both applied. The policy fixes (requiresGraveInInv drops the stacks instead of losing them; the grave item drops when no place is found) are the expected results, as the brief says.

STEPS NOT FOLLOWED: none of the forbidden ones. Scratch and checks were run from the worktree.

## Resolution

### 2026-12-30T01:52:14Z · @conductor

planning/mods/openblocks.contract_b/grave.json written: 13 block attributes each covered by a scenario at the attribute's own level, 25 scenarios including the death, grave-search, void, keepInventory
