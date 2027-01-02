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

# openblocks: settle contracts: sky, imaginary

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: sky, imaginary
Files: planning/mods/openblocks.contract/sky.json, planning/mods/openblocks.contract_b/sky.json, planning/mods/openblocks.contract/imaginary.json, planning/mods/openblocks.contract_b/imaginary.json

## Comments

### 2026-12-30T01:15:19Z · @test-smith

[test-smith] done: sky and imaginary settled in both writer folders: same facts, one scenario per fact across the two files, both checks name no placeholder or broken step in these names; the remaining missing-port and other-file lines are expected.
Files: planning/mods/openblocks.contract/sky.json, planning/mods/openblocks.contract_b/sky.json, planning/mods/openblocks.contract/imaginary.json, planning/mods/openblocks.contract_b/imaginary.json
CHECKS: make contract-compare names only notes (only A / only B) for sky and imaginary, no DIFFERS line left. make contract-check VERBOSE (writer A): no placeholder, no broken step in A's scenarios; remaining lines are attributes only B covers (imaginary L1 registered, imaginary L3 no drops, sky L1 registered, sky L3 flip recipe, sky L3 material iron) and missing-in-port. py -3 target/fleet/check_b.py sky imaginary: no placeholder left; remaining lines are attributes only A covers (imaginary L3 shapes per player, sky L3 active XOR, sky L3 recipe 6, sky L3 photo) and missing-in-port. NOT RUN per the conductor's instruction (build nothing, no game, no e2e): cargo test, make e2e-gen, make e2e-mod DRY_RUN=1.

SKY DIFFERENCES (Java decides):
- faces.all: A had #0, B none. Now no index: sprite path without #, the check compares frame 0 of the animated sheet (BlockSky.java; sky java text).
- attributes: only A had the list; now both carry the 7 features texts verbatim (features.json sky entry).
- items: A list, B none. Both now have the items list with id sky, name Sky Block (lang tile.openblocks.sky.normal.name), sprite sky_inactive.png (no own icon: ItemSkyBlock.java:16-43 is ItemBlock, getSubItems adds meta 0 and 1 lines 27-30, tooltip Inverted line 39, lang openblocks.misc.inverted=Inverted).
- hardness: A said vanilla default, B none. Decision 13 wins: hardness 1.0 and stone sound; openmods OpenBlock constructor func_149711_c(1.0F) (OpenModsLib openmods\block\OpenBlock.java:76-80), BlockSky sets no hardness. Key hardness 1.0 in both.
- java text: merged; A's 'vanilla default' was wrong (decision 13). Added the collision/selection facts: BlockSky.func_149633_g empty while active (BlockSky.java:57-60); selection box is the cube (openmods OpenBlock.func_149668_a lines 409-412, BlockSky does not override it); damageDropped = meta & 1 (BlockSky.java:26-28).
- scenarios kept from A: inactive cube stands (A normal no signal), inverted falls (A), inverted+redstone stands (A, stronger than B's), reload of powered and inverted bits (A), recipe 6 normal (identical in B, kept A), photo of active sky (A only, see notes).
- scenarios kept from B: items place the variant (B placement, stronger than A's give-only), normal redstone turns active and off (B, also reads active), two flip recipes (B; A's single flip scenario re-used the chest: the second half counted the first half's inverted sky, so it could not pass), Inverted tooltip (B; A's held-metadata check had no tooltip).
- deleted: A give-both scenario (dup of B placement); A combined flip (above); A normal redstone at y 1 (B stronger); B inverted redstone (A stronger); B xor table: only setblock and expect_block, a placeholder by the checker; the four combinations are proved by acting scenarios (A no signal, A inverted no signal, A inverted plus redstone, B normal plus redstone).
- Block states: inverted (bool), powered (bool), active derived = powered XOR inverted. Item variant: custom_data inverted:1 (normal has none).

IMAGINARY DIFFERENCES (Java decides):
- faces.all: A had pencilBlock.png#0, B none: now no index.
- item vs items: B used one item object, A a list: now the items list (the outline keeps item entries as a list, and A's list is the one the schema example uses).
- item name: A Magic Pencil, B Magic Pencil / Magic Crayon: now Magic Pencil / Magic Crayon (lang item.openblocks.pencil.name, item.openblocks.crayon.name).
- item sprite: A two entries (pencil, crayon_1), B three (plus crayon_2): now three, as ItemImaginary.java:161-163 registers crayon_1 (pass 0 background), crayon_2 (pass 1 tinted by Color) and pencil; the mode overlays (overlay_*) are named in use text only.
- hardness 0.3 (BlockImaginary.java:43) in both (B lacked it).
- attributes: only A had the list; both now carry the 6 block texts and the 6 item texts verbatim (features.json 344-356, 1313-1320).
- java text: merged and extended with the visibility rule, decided by TileEntityImaginary.is (TileEntityImaginary.java:102-114): a pencil is always SOLID (checked before the helmet); otherwise no helmet gives isInverted for every property; pencil glasses (ItemImaginationGlasses.java:104-110) give isPencil XOR inverted; crayon glasses (lines 111-116) give (not pencil and same Color) XOR inverted; technicolor (117-122) VISIBLE always, else inverted; admin always. Collision only for players (BlockImaginary.java:63-68 with TileEntityImaginary.is(SOLID, entity) returning false for non-players, lines 120-122): mobs and items pass through. Sound 'cloth' 0.5 and openblocks:crayon.place (BlockImaginary.java:31-39, 44). Default /setblock: DUMMY, a pencil full cube (TileEntityImaginary.java:22-57).
- item sound claim from A (crayon.place at 0.75 and 0.8 pitch) removed: not in the ItemImaginary members read (afterBlockPlaced line 94-107 has no sound). Mark it unverified.
- Visibility scenarios match the Java: A normal crayon falls through (no helmet, not inverted); A inverted crayon stands; B pencil lands at y 1 (always solid); B crayon glasses of the same Color lands at y 1 ((true XOR false)).
- Uses: getUses returns 0 when Uses is absent (ItemImaginary.java:42-51). A bare give or hold therefore has no uses: every placement scenario now writes Uses:10.0f. Survival is needed for uses to fall (afterBlockPlaced lines 100-106): gamemode survival in every uses scenario (A ten placements, A inverted six, A sneak panel, A inverted stairs, B stairs, B stack less, B block/creative).
- give followed by hold gives two (steps page): removed every give that a hold follows.
- summon 0.5 in A's dropped-item scenario: now summon 0 3 0.
- A ten-placement expect_blocks region covered 8 cells, not 10: now [-2,0,0,3,0,1].
- B tooltip check 'Mode\W+0' cannot match: the tooltip shows Placement mode: Block (lang openblocks.misc.mode.block=Block, openblocks.misc.mode=Placement mode: %s); now 'Placement mode: Block'.
- bad data (Uses text): getUses throws IllegalStateException on a text tag (ItemImaginary.java:42-51): the port fix reads 0 and the stack empties (func_77648_a lines 115-117). Kept in A's combined scenario (Uses text, Mode 99, Color text) with expect_item ==0. B's separate bad-Uses scenario deleted as duplicate.
- Mode 9: getMode indexes VALUES[9] (line 58-61) and would throw: the port's 'places as block mode' is a clamp, kept in B.
- crayon colour scenario in B: name check removed (duplicate of A's name scenario); its covers changed to the L5 saved-in-block-entity text (it never tested bad data).
- crafting: CrayonMixingRecipe (feature crayon_mixing_recipe, features.json 1724-1730): uses = count * 0.9 = 1.8, colour = integer average 8323199; pencil glasses recipe (features.json 830-840): pencil + paper, shapeless. Kept B's mix and remainder scenarios.
- stairs facing: the Java stores Orientation (TileEntityImaginary.java:231-307), placed from BlockUtils.get2dOrientation (OpenModsLib BlockUtils.java:20-34: yaw 0 gives SOUTH). Both the block state facing south (B) and the stored Orientation 3 (A) are kept.
- deleted: A registration (setblock) (B's placement covers it); A pencil stands (B's pencil stops player, exact y 1.0); A sneak names only (A's sneak panel tests the chat and the placed block); A breaking (B's, stronger); A inverted block IsInverted (B's, with Type 0); B sneak-names-only (A's panel scenario); B pencil-1-use placement stack empty (A's ten placements cover it); B blue crayon falls (A's normal crayon falls; its covers now the shapes L3 text).
- scenarios added: inverted stairs costs 1.25 (survival 10 to 8.75, Mode 7); the L3 covers text is the eight-modes text.

NAMES SETTLED (for the code; both files use them):
- sky block states: inverted (bool), powered (bool), active (derived, powered XOR inverted). Item variant: custom_data inverted:1; normal has none.
- imaginary block states: shape (block, panel, half_panel, stairs), facing (north, south, east, west; stairs only), view (normal, solid_only, ghost). These three are not in steps.md Block states: the code must add them there or the list needs a decision.
- imaginary tile entity data (the original NBT names): Color (int, absent for a pencil), IsInverted (bool), Type (0 block, 1 panel, 2 stairs), PanelHeight (float), LowerPanelHeight and UpperPanelHeight (float), Orientation (byte, ForgeDirection ordinal: NORTH 2, SOUTH 3, WEST 4, EAST 5).
- imaginary item data: Uses (float; absent reads 0), Mode (byte 0 to 7 in PlacementMode order: block, panel, half_panel, stairs, inverted_block, inverted_panel, inverted_half_panel, inverted_stairs), Color (int). A crayon is the item with Color; no damage value is used by the scenarios (Java damage 1 is the crayon: the port keys on Color, which is what the name line ItemImaginary.java:126 uses).

UNTESTED (no step can test it, reason given):
- sky: material iron (Material field_151573_f): not measurable; its tooltip part is tested.
- sky: creative list shows both (ItemSkyBlock.getSubItems): the harness has no creative list step; give and hold only.
- sky: the selection box and the no-model claim: no step reads outlines or models; collision (the empty box while active) is tested by the falls.
- sky: map colour (fog colour): the Java says not checked in the engine.
- sky: drops (damageDropped meta & 1): not in the outline, so no covers entry: a scenario 'breaking an inverted sky drops the inverted item' would need a new attribute.
- sky: the active sky shows the world's sky (photo, A only): no Java line says it. BlockSky does not override any render or transparency method; the photo test is the outline's claim and may fail for reasons outside the block. Kept, flagged here.
- imaginary: middle-click pick (ICustomPickItem getPickBlock): no step presses middle click.
- imaginary: selects (SELECTABLE and the outline): no step sees outlines.
- imaginary: view solid_only and ghost: no Java line for the port's view state (TileEntityImaginary has only VISIBLE, SELECTABLE, SOLID); scenarios use view=normal only.
- imaginary: hardness 0.3, cloth sound, not opaque, TESR only: no step measures break time, sound or render mode.
- imaginary: creative list (1 pencil, 16 crayons): no creative list step. Stack size 1: not counted.
- imaginary: cost of half-height panel (0.5), inverted panel (1.0), inverted half (1.0): not tested by a scenario of their own (block, panel, stairs, inverted block and inverted stairs are).
- imaginary: item base name item.openblocks.imaginary: not tested.

OUTLINE MISTAKES: see follow_ups.

## Resolution

### 2026-12-30T01:15:19Z · @conductor

sky and imaginary settled in both writer folders: same facts, one scenario per fact across the two files, both checks name no placeholder or broken step in these names; the remaining missing-port and
