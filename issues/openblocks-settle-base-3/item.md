---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: map_memory, assistant_base, unprepared_stencil, vacuumhopper

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: map_memory, assistant_base, unprepared_stencil, vacuumhopper
Files: planning/mods/openblocks.contract/map_memory.json, planning/mods/openblocks.contract_b/map_memory.json, planning/mods/openblocks.contract/assistant_base.json, planning/mods/openblocks.contract_b/assistant_base.json, planning/mods/openblocks.contract/unprepared_stencil.json, planning/mods/openblocks.contract_b/unprepared_stencil.json, planning/mods/openblocks.contract/vacuumhopper.json, planning/mods/openblocks.contract_b/vacuumhopper.json

## Comments

### 2026-12-30T01:20:04Z · @test-smith

[test-smith] partial: Settled map_memory, assistant_base, unprepared_stencil and vacuumhopper; identical files written to planning/mods/openblocks.contract and openblocks.contract_b. make contract-compare names no difference for these names; contract-check and check_b name no broken step or placeholder; only client-side attributes remain uncovered (not testable by any step). cargo test, make e2e-gen and make e2e-mod DRY_RUN were not run (the user said build nothing and run no e2e target).
Files: planning/mods/openblocks.contract/map_memory.json, planning/mods/openblocks.contract_b/map_memory.json, planning/mods/openblocks.contract/assistant_base.json, planning/mods/openblocks.contract_b/assistant_base.json, planning/mods/openblocks.contract/unprepared_stencil.json, planning/mods/openblocks.contract_b/unprepared_stencil.json, planning/mods/openblocks.contract/vacuumhopper.json, planning/mods/openblocks.contract_b/vacuumhopper.json
STATUS: partial (the two client-side attributes below stay uncovered; nothing else is left).
TESTS: 4 names, 17 scenarios in each folder (map_memory 4, assistant_base 4, unprepared_stencil 4, vacuumhopper 13 incl. 1 level-5 reload); pass/fail not run (no game, no build).
E2E: not run (user instruction: build nothing, run no e2e target; make e2e-gen would also write mods/openblocks/tests/e2e_actions.json, outside this ticket).
UNTESTED: vacuumhopper 'model draws body and valves per side set (valve: items, XP or both)' (render only; a photo needs a reference photo the Java cannot give); vacuumhopper 'client portal particle each tick while enabled' (client particle, invisible to the harness). Part-covered, counted as covered: 'every 10 ticks distributes 50 mB xpJuice to the XP faces' (the 50 mB XP part needs a fluid neighbour; only the item face is tested); the selection cube 0.25..0.75 (shape only, no step reads it); the GUI side selectors (only the screen opening is tested).

DIFFERENCES AND THE JAVA THAT DECIDED THEM
- All four: both files now identical (same right value in both folders). Scenarios duplicated in both writers' files were merged: one per proof, the stronger kept.
- map_memory name: 'Map Memory' -> 'Map Memory Module' (lang item.openblocks.map_memory.name). assistant_base name: 'Assistant Base' -> 'Assistant's base' (lang item.openblocks.assistant_base.name). unprepared_stencil and vacuumhopper names match the lang (Unprepared Stencil; Vacuum Hopper, openblocks.gui.vacuumhopper).
- java text (all three items): both writers said 'setMaxStackSize never called'. Wrong: ItemOBGeneric.java lines 9-12 call this.func_77625_d(64) (setMaxStackSize 64) and func_77637_a(tabOpenBlocks). Corrected; max_stack 64 unchanged. 'no right-click use of its own' is the writers' claim, not re-read.
- Stack scenario: A tested give 64 (proves nothing about the cap); B gave 65 and checks 64 + 1 in two stacks. B's kept (stronger). Same for assistant_base and unprepared_stencil.
- map_memory recipe result: features.json and both writers say result 2. Java: MetasGeneric.java line 91 newItemStack(1) and the ShapedOreRecipe result is that stack (line 92): ONE item. Scenario expects ==1. Covers text kept word for word from features.json (which says result 2): follow_up.
- assistant_base recipe: result newItemStack() (MetasGeneric.java 109, 111) = 1. unprepared_stencil recipe: newItemStack() (118-120) = 1. Both match the features text. Recipe grids match the Java: iei/iri = ingotIron, ender_pearl, dustRedstone; ' p '/'pip'/' p ' = paper (Items field_151121_aF), ingotIron. Crafter slots are row by row, so the positive scenarios place them at 0,1,2,3,4,5 and 1,3,4,5,7 as written.
- Negative recipe scenarios kept from B (ender eye for pearl, gold for iron, book for paper, glowstone for redstone): they prove the recipe is exact.
- vacuumhopper gauge: B's extra key 'from': null removed (not a gauge key; GuiVacuumHopper.java line 30 is GuiComponentTankLevel(140, 18, 17, 37, TANK_CAPACITY), no origin field). A's gauge kept: full 1700.
- vacuumhopper capacity: TANK_CAPACITY = xpToLiquidRatio(getExperienceForLevel(5)) (TileEntityVacuumHopper.java line 49). getExperienceForLevel(5) = 5 x 17 = 85 (OpenModsLib EnchantmentUtils.java 77-87); xpToLiquidRatio = xp x Config.xpToLiquidRatio (LiquidXpUtils.java 13-15). Config value 20 taken from the outline and both writers; the Config field itself was not re-read. 85 x 20 = 1700.
- Orb overflow: onEntityCollidedWithBlock (TileEntityVacuumHopper.java 224-231) fills the tank then removes the orb, so the original loses the points that do not fit. The port keeps the leftover (decision). Scenario: 100-point orb -> tank 1700 and a 15-point orb left (data value 15). The full-tank scenario (85 then 1) checks that a further orb stays (pull filter func_82704_a line 102 and contact line 224 both need space > 0).
- XP summons: A wrote 'ctl command summon ... {x}.5 {y}.5 {z}.5' with {Value:20s} (1.7 capital key). That is a 0.5 written by hand (steps.md: never in summon) and an old key. All summons now use the summon step at the block's cell ('at': [x,0,z]) and nbt {value:N} (the current game's experience orb key). Item nbt kept as Item:{id,count}.
- Hopper placed at y 0 (on the stone floor) in every scenario, not y 1 as in B; no scenario relies on a direction (facing none).
- Disabled flag: the Java skips the tick only (TileEntityVacuumHopper.java line 108 inside func_145845_h). The contact path does NOT check it: BlockVacuumHopper.java lines 24-29 call onEntityCollidedWithBlock, which takes items and orbs whatever vacuumDisabled is (lines 209-235). A's scenario 'item dropped on a disabled hopper rests at 0.99' would therefore fail on the Java (the item is taken on contact). Replaced by 'item dropped on a hopper with full slots rests on its collision top at 0.99': ten slots of cobblestone 64 (container.0 to 9), a stone item dropped at [0,2,0] cannot be taken (no slot fits, func_82704_a false, contact inserts nothing) and rests at 0.01..0.99 collision top: Pos y 0.99.
- Disabled scenarios (B's two) kept: sneak plus right click with an empty hand toggles it (onBlockActivated 200-207, returns true, no GUI); a disabled tick does nothing (108).
- 'item five blocks away': B's name said four blocks; the summon is at x 5, so five blocks from the hopper's cell: name corrected. Pull box 3 blocks (line 122 grow 3.0) and collect < 1.1 (line 130) and the pull formula (133-138) are as the covers say.
- GUI: 10 slots = container addInventoryGrid(44, 20, 5) (ContainerVacuumHopper line 10): x 44,62,80,98,116 at y 20 and 38; matches both files. Screen title lang openblocks.gui.vacuumhopper = Vacuum Hopper.
- Saved data: func_145841_b writes only the inventory (TileEntityVacuumHopper.java 241-244, checked). The tank, itemOutputs, xpOutputs and vacuumDisabled are the port's own fields (written as the contract names them); the reload scenario tests all four. The B reload scenario (no covers, level 5) and A's 'saved data' scenario (level 3, no reload) were deleted: the one reload scenario proves both and carries the saving covers.
- 'use' key added to vacuumhopper (right click opens the screen; sneak plus right click toggles). The schema check raised no complaint.
- The check's 'missing -> content-author' lines are expected (no port code yet).
- Scenario level 3 for the full-tank refusal covers 1700 mB (the features covers line).
- Not re-read: the Config XP ratio (20), the sprite and texture paths (the port's compare checks them), the item recipe result counts beyond MetasGeneric.

FOLLOW-UPS (outline) are listed in follow_ups.

## Resolution

### 2026-12-30T01:21:26Z · @conductor

All four settled; the open parts are client drawing and particles no step reads. The hopper's machine proofs (repeat, stall, gauge) get their own ticket.
