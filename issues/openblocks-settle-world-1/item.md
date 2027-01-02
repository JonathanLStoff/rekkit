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

# openblocks: settle contracts: blockbreaker, block_placer, item_dropper

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: blockbreaker, block_placer, item_dropper
Files: planning/mods/openblocks.contract/blockbreaker.json, planning/mods/openblocks.contract_b/blockbreaker.json, planning/mods/openblocks.contract/block_placer.json, planning/mods/openblocks.contract_b/block_placer.json, planning/mods/openblocks.contract/item_dropper.json, planning/mods/openblocks.contract_b/item_dropper.json

## Comments

### 2026-12-30T01:20:06Z · @test-smith

[test-smith] done: Settled blockbreaker, block_placer and item_dropper: one identical contract per name in planning/mods/openblocks.contract/ and openblocks.contract_b/. Compare names no difference for the three; writer A's check and check_b.py name no placeholder or broken step; the only uncovered attribute is the dropper's pipe claim, which the Java contradicts (see follow_ups).
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/blockbreaker.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/blockbreaker.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/block_placer.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/block_placer.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/item_dropper.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/item_dropper.json
FORMAT: writer B's files had a top-level id and no block facts; the schema (contract-check SCHEMA=1) wants a blocks list with shape, facing, faces, gui, energy. Both folders now use writer A's shape. The active-texture and sound facts sit in the block java text (blocks have no use key). COVERS: all covers now carry the features.json text word for word; the old texts (tool effects, connectionless player, field_150357_h wording, 'OpenBlock rotation' duplicates) were replaced. TESTS: 36 scenarios in all: blockbreaker 16, block_placer 12, item_dropper 8. Every scenario has its facing or side written out; expect_block regexes all hold a bracket; no sneak, no give+hold, no 0.5 in summon or tp.

JAVA DECISIONS (Java line that decided each):
1. blockbreaker facing: BlockBlockBreaker line 19 SIX_DIRECTIONS, ENTITY_ANGLE line 20 -> facing all, default down. Writer A and B agree; scenarios use facing=down (target below) and facing=north (target north, new scenario).
2. blockbreaker textures: BlockBlockBreaker func_149651_a lines 26-35 (top blockBreaker, bottom blockBreaker_bottom, sides blockBreaker_side); getUnrotatedTexture lines 38-47 gives top_active while activated -> blockBreaker_active.png (file exists in the jar). Active face placed in java text, photos test it.
3. blockbreaker gui null, energy null: no IHasGui or energy in TileEntityBlockBreaker (line 24 implements SyncedTileEntity, INeighbourAwareTile only); right-click test kept (A's regex).
4. blockbreaker one-slot inventory: GenericInventory line 27-31 overrides func_94041_b (isItemValidForSlot) to return false -> refuses every stack from a pipe (hopper test) and by command (command test, expect_container 0). The third constructor argument of GenericInventory/TileEntityInventory is isInvNameLocalized (TileEntityInventory line 9), not a pipe flag.
5. blockbreaker hardness: canBreakBlock line 72 calls getBlockHardness(world, z, y, z): it reads the cell (targetZ, targetY, targetZ), not the target. Scenario 'hardness is read at (z, y, z) as the original reads it' asserts the Java result (stone at (2,0,0) stays because the barrier at (0,0,0) refuses). Kept as the original does; see the decision below.
6. blockbreaker bedrock and air: field_150357_h is bedrock (names.md line 9), canBreakBlock refuses air (line 72), bedrock and hardness -1. Air-target scenario keeps the drops check.
7. blockbreaker repeat: setRedstoneSignal line 60-69 breaks whenever the signal is true; the repeat scenario refills the target between edges (B's version expected a 3rd break on an air target: wrong, fixed).
8. blockbreaker active texture: activated is a SyncableBoolean (line 33, 40) that writeToNBT does not write (lines 143-146 write the inventory only), so expect_data cannot read it. Timing is a photo: active at +1 tick after the edge, late photo at +13 differs from active. The timer is 5 (line 63).
9. blockbreaker drops: tryInjectItems line 124-135 with direction getOpposite (line 118) -> chest on the side opposite the target; a remainder stays as item entities (drop not killed, line 130-132); with no inventory the drop stays in the world. Overflow scenario adds the cobblestone name check.
10. blockbreaker sound: piston sound tile.piston.in 0.5, pitch 0.6 + nextFloat*0.15 (lines 87-95) -> not testable (no sound step); named in java text.
11. block_placer gui: GuiBlockPlacer line 8 (176, 167, openblocks.gui.blockplacer); ContainerBlockPlacer lines 10-11 addInventoryGrid(62,18,3) and addPlayerInventorySlots(85) -> slots as written; no gauges (none drawn). Lang title Block Placer (en_US.lang).
12. block_placer edge: setRedstoneSignal lines 30-37 places only on a change to true with a non-empty inventory; placeBlock lines 39-49 scans slot 0 upward. Falling edge check added (expect air after falling).
13. block_placer target and replace: placeBlock lines 64-73 refuse when the loaded target is not air and not replaceable (short grass replaced); UseItemAction lines 75-89 with the returned stack written back to the slot (bucket empties, stack shrinks). Facing-north scenario added.
14. block_placer tick: no canUpdate override and no update method; the outline's 'no tick' holds in effect (it acts only on redstone). Kept.
15. item_dropper facing none: BlockItemDropper line 15 setRotationMode NONE. Textures: DOWN itemDropper_down (line 21); the other faces use the OpenBlock default. The OpenModsLib default icon registration is not in the decompile (setDefaultTexture at OpenBlock 587-589 only); 'all' = itemDropper.png is kept from A on the assumption that the default is the block's own sprite (the jar has only that sprite for this block). Not verified.
16. item_dropper gui: GuiItemDropper line 8 (176, 167, openblocks.gui.itemdropper); ContainerItemDropper lines 10-11 same grid as the placer. Lang Item Dropper.
17. item_dropper edge: setRedstoneSignal lines 29-36 drops only on a change to true with a non-empty inventory; dropItem lines 38-67 takes one from the first non-empty slot, dropped DOWN through FakePlayerPool (OpenModsFakePlayer#dropItemAt is in OpenModsLib, not in this decompile: the zero-motion and position checks follow the outline and are not verified against Java). canUpdate false line 102-104 (the empty-inventory and no-tick scenario).
18. item_dropper pipes: getInventory is @IncludeInterface IInventory (lines 87-90) and the GenericInventory keeps the default validity, so a hopper CAN fill the dropper. The outline's 'does not expose its inventory to pipes' is wrong. The hopper scenario now asserts the Java (covers empty, see follow_ups). block_placer has the same exposure (TileEntityBlockPlacer lines 112-115); no scenario is needed for it.
19. Recipes: the three recipe scenarios use the outline's patterns (icc/src/icc with the listed ingredients). The recipe registration is not in these classes and was not checked against the Java recipe code: the same pattern is in both writers' files, so it stays as the outline states it.

NOT TESTABLE / NOT COVERED (kept as parts; attributes count as covered by their testable parts):
- Creative tab membership (the mod's creative tab): no step lists a tab; part of the registered attribute, not checked.
- Breaker event cancel (break event cancelled breaks nothing) and placer event cancel or DENY (OpenModsFakePlayer#tryPlaceItem): no listener in the harness; not checked.
- Sounds (breaker piston sound, placer and dropper none): no sound step; named in java text.
- Breaker target in an unloaded chunk (nothing happens when that cell is not loaded): not reachable by a scenario; the north-facing scenario covers the facing part only.
- Dropper zero motion and drop position: follow the outline, OpenModsFakePlayer#dropItemAt is not in the decompile.
- Dropper pipe claim: no scenario covers the attribute text, because the Java contradicts it (follow_up). The scenario that asserts the Java has covers empty so it cannot claim the text.

DECISION FOR THE CONDUCTOR (not a follow_up: the outline is silent): the hardness read at (z, y, z) (line 72) is a classic quirk. The brief's policy keeps authentic quirks unless they are crashes, corruption, dupes or freezes, so the scenario keeps the Java result. If the port fixes it, change the scenario to expect air at (2,0,0) and the barrier unchanged.

CHECKS: make contract-compare MOD=openblocks: no DIFFERS line for the three names. make contract-check MOD=openblocks VERBOSE=1 (writer A) and py -3 target/fleet/check_b.py blockbreaker block_placer item_dropper: only 'missing -> content-author in the contract, not in the port' (normal) and the dropper pipe attribute (uncovered, see follow_ups). Not run, as the ticket says: cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 (the ticket says build nothing and run no e2e target). E2E: not run.

UNTESTED (spec items with no test): creative tab; breaker event cancel and sound; placer event cancel or DENY; breaker unloaded cell; dropper zero motion and eye offset (unverified, OpenModsLib); dropper pipe-exposure text (contradicted by the Java; the Java is tested instead, uncovered by its text).

## Resolution

### 2026-12-30T01:20:07Z · @conductor

Settled blockbreaker, block_placer and item_dropper: one identical contract per name in planning/mods/openblocks.contract/ and openblocks.contract_b/. Compare names no difference for the three; writer
