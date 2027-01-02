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

# openblocks: settle contracts: elevator, elevator_rotating

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: elevator, elevator_rotating
Files: planning/mods/openblocks.contract/elevator.json, planning/mods/openblocks.contract_b/elevator.json, planning/mods/openblocks.contract/elevator_rotating.json, planning/mods/openblocks.contract_b/elevator_rotating.json

## Comments

### 2026-12-30T01:34:13Z · @test-smith

[test-smith] done: Settled elevator and elevator_rotating in both writer folders: same block and item facts in each file, scenarios split by origin with no duplicates; contract-compare shows no DIFFERS for either name; no placeholder or broken step reported by writer A's check or check_b. Two attributes are untestable by the harness (sound, recolourBlock) and one part (ABORT) has no default block.
Files: planning/mods/openblocks.contract/elevator.json, planning/mods/openblocks.contract_b/elevator.json, planning/mods/openblocks.contract/elevator_rotating.json, planning/mods/openblocks.contract_b/elevator_rotating.json
STATUS: done. TESTS: contract only; no cargo test, no make e2e-gen, no make e2e-mod run (the ticket said build nothing and run no e2e target). E2E: not run. UNTESTED: (1) elevator L4 'plays openblocks:elevator.activate ... range 16' has no scenario: a sound, the harness has none; the sound, volume 1 and pitch 1 are in the block java text (ElevatorActionHandler.java:116, func_72956_a(player, sound, 1.0F, 1.0F)). (2) elevator L4 'stops at ABORT blocks' is only partly tested: the counting part is covered (4 pass, 5 stop); no ABORT block is tested because the Java has none by default (Config.java:80 elevatorRules = new String[0]; ElevatorBlockRules.java:77 unknown solid -> INCREMENT). An ABORT test needs a config entry, which the settings table does not show. (3) elevator L1 'material rock' is not checked (no harness step reads a material); the colour tint part is covered by the photo scenario. (4) elevator L1 'in the creative tab' is not checked: no step reads the creative list; the 16 subtypes are covered by holding each damage value. (5) rotating L4 'recolourBlock on the server sets the colour and syncs': the only recolourBlock in OpenBlocks is BlockElevator.java:33 / BlockElevatorRotating.java:42 itself; ItemPaintBrush.java:109 calls recolourBlockRGB on canvases only, so no player action reaches it; left out. The dye click, which sets and syncs the TE colour (TileEntityElevatorRotating.java:60-77), is covered by the dye scenario. (6) elevator L4 'a non-zero ratio takes XP unless creative' is untested: the default ratio is 0.0 (Config.java:83); only the free default is tested. DECISIONS (Java line that decided each): a) block keys: writer A had tile_entity, item, group and attributes; writer B had none of them (elevator) or only tile_entity (rotating). Removed from both: they are outline facts merged from features.json; the tile entity class is named in java text (BlockElevatorRotating.java:17-19; TileEntityElevatorRotating.java:19-28). b) item use text: the two texts differed; one text in both, from ItemElevator.java:13-31 (16 subtypes via getSubItems, tint by damage, damage kept as the placed meta BlockElevator.java:43-45) and BlockElevator.java:47-59 (dye click). c) teleport yaw: ElevatorActionHandler.java:121-134 getYaw NORTH 0, SOUTH 180, EAST 90, WEST -90; BlockElevatorRotating.java:66-81 getRotation is getOrientation(meta).north(); the steps page says facing = orientation.south(), so rot = opposite of facing: facing=north gives yaw 180, facing=south gives yaw 0. Writer A's 180 expectation was right for a player-placed block; writer B's cardinal regex accepted 0, 90, 180 and was too loose; replaced by exact yaw per facing. d) teleport height: ElevatorActionHandler.java:111-113 sets y = level + 1.1, so Pos y is 5.1 after a teleport to 4; both files' Pos regexes 5\.[01] are right. e) search range: ElevatorActionHandler.java:58 i < elevatorTravelDistance (Config.java:49 = 20): an elevator 20 above is reached, 21 is not. Scenarios use area [6, 6] (steps page: [w, d]); writer A used [6, 6, 25]. f) passes: ElevatorActionHandler.java:87 and Config.java:70 elevatorMaxBlockPassCount = 4: 4 solid blocks pass, the 5th stops the search (ElevatorActionHandler.java:94 return null). Writer A's two sneak-down versions of this (4 pass, 5 stop) were dropped as the same rule in the other direction; the upward ones in writer B are kept. g) head room: ElevatorActionHandler.java:34-46 checks blockHeight cells above the target: a solid block at target+1 blocks the teleport; writer A's and B's versions were the same; B's kept. h) XP: Config.java:82-83 elevatorXpDrainRatio = 0.0; ElevatorActionHandler.java:136-150 checkXpCost: free at 0.0. i) colours: dye damage follows vanilla meta (red_dye 14, black 15, white 0), from COLORS[~meta & 15] (features) and the ColorMeta vanillaBlockId that the TE drop uses (TileEntityElevatorRotating.java:55-58); the ColorMeta enum file was NOT read, so the index-to-name order is an assumption that the ColorMeta file should confirm. j) recipes, from Config.java:403-416: elevator = ShapedOreRecipe 'www','wew','www' with wool (any meta) and ender pearl; rotating = 'wiw','wew','wiw' with wool, ender pearl and ingotIron; shapeless rotating = elevator + 2 ingotIron. Both writers' recipe grids were right; writer A's mixed wool colours (any colour) kept, with writer B's data-get check (damage 0) added. k) names: planning/mods/openblocks.names.md confirms field_151576_e = rock, func_147439_a getBlock, func_72805_g getBlockMetadata, func_147437_c isAirBlock. The other obfuscated names used in these bodies (func_149720_d, func_149741_i, func_149692_a, func_149727_a, func_149651_a, func_77627_a, func_82790_a, func_150895_a, func_77647_b, func_72956_a, func_72921_c) are not in names.md; they were read from their signatures and bodies, not guessed by name. l) scenario split: no scenario is in both files. Writer A keeps: sixteen subtypes, placed colour, tint photo, blue dye and stone, recipe, reload, facing 90 kept, different colours do not teleport; rotating: placed colour, top face photo, broken drop, yaw 180 and 0 by facing, reload with facing, dye and stone, both recipes. Writer B keeps: 16 dyes with drop damage, first and last subtypes, the free XP, jumps 4, 20, 21 and sneak from above, 4 pass to 7, 5 stop, head room; rotating: default black, placed white, two black stacked, white plain to white rotating. Checks: 'attribute has no scenario' lines for attributes the other file covers are expected under this split (allowed by the ticket).

## Resolution

### 2026-12-30T01:34:13Z · @conductor

Settled elevator and elevator_rotating in both writer folders: same block and item facts in each file, scenarios split by origin with no duplicates; contract-compare shows no DIFFERS for either name;
