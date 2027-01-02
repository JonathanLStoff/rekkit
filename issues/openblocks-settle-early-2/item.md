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

# openblocks: settle contracts: sleeping_bag, fan

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: sleeping_bag, fan
Files: planning/mods/openblocks.contract/sleeping_bag.json, planning/mods/openblocks.contract_b/sleeping_bag.json, planning/mods/openblocks.contract/fan.json, planning/mods/openblocks.contract_b/fan.json

## Comments

### 2026-12-30T01:13:06Z · @test-smith

[test-smith] done: sleeping_bag and fan contracts settled in both writer folders: same facts, one use text, scenarios split with no duplicates; covers match features.json texts; compare clean; checks name only port-missing items and other-file attributes.
Files: planning/mods/openblocks.contract/sleeping_bag.json, planning/mods/openblocks.contract_b/sleeping_bag.json, planning/mods/openblocks.contract/fan.json, planning/mods/openblocks.contract_b/fan.json
SLEEPING BAG (both files: same item facts; one use text; scenarios split, no duplicate between files)
Names settled: id sleeping_bag; sprite openblocks/textures/items/sleepingbag.png; max_stack 1; durability 240; armor 6; toughness 0; armor_slot chest. Saved item tags: Slot (hotbar index 0-8, ItemSleepingBag func_77659_a 'Slot' putInt of inventory.currentItem), Spawn (only with a bed location), Position, Sleeping. Block states: none. Settings: none.
Differences and the Java line that decided them:
- A had an items/features wrapper and keys features and worn (not contract keys); flattened to the top-level shape of B; worn removed. Compare showed them as differences.
- armor 6 and durability 240 agreed (ArmorMaterial.IRON chest; A and B both had them).
- use_item: steps page gives true; B had 1; now true.
- B's {key shift seconds 0.5} to get out of bed: no such step option (steps page 'Sneaking'); removed. Waking is by time set day, which the scenarios already use.
- Refusal order checked in ItemSleepingBag#canPlayerSleep: ground (isNotSuffocating feet cell and isSolidEnough below, width/depth/height >= 0.5) first, then vanillaCanSleep: no sky, day (tile.bed.noSleep), mobs (tile.bed.notSafe). Matches the features text.
- Mob box: vanillaCanSleep uses AABB x-8..x+8, y-5..y+5, z-8..z+8 around the feet cell; the features text '8x5x8' is that box's half-extents. The 10-blocks-away scenario (x 10.5) is outside it.
- Ground: isSolidEnough uses the collision box size; a fence (0.25 wide) is refused, so the fence scenario (B) is kept and A's snow layer scenario removed (snow has no collision box, so the floor would vanish under the player, not test thin ground).
- Feet cell stone scenario kept (A); suffocation path.
- Right click func_77659_a: chestplate returned to the hand, bag stack set to 0 with no chestplate; Slot = currentItem. Kept: A 'right click with no chestplate' now also checks the \b Slot regex (B's form); A 'with a chestplate' now also checks bag == 0 in hand (A's second scenario merged into it).
- tryReturnToSlot: chestplate in the Slot hotbar cell goes back to the chest, bag back to the cell; another item sends the bag to the inventory or drops it. Kept: daytime refusal with chestplate (A) and without (A), and B's waking-with-chestplate scenario, which uses onArmorTick's Sleeping-tag branch (restore, then getOutOfSleepingBag).
- Night skip: A's 300 ticks and t < 1500 kept (proves the night ends); B's 200 ticks and t < 12000 deleted (weaker).
- Bag-gone wake: B's 'worn bag keeps asleep at night; removing the bag wakes them' kept (200 ticks asleep, then removal); A's bag-gone scenario deleted (same proof, weaker).
- Ground gone while asleep: A's kept (no other file has it).
- Tp while asleep: A's exact-spot scenario kept; B's tp scenario deleted (same proof).
- Photos: A's third-person worn kept; B's photo while asleep kept (different state). Both use the object form of expect_photo.
- Crafting: A's positive (mixed colours) and A's negative (cobblestone in a blank cell) kept; B's positive and negative deleted (same proofs).
- Spawn: A's spawnpoint scenario kept; the extra wait removed.
- Untested (no file covers, with reason): 'L3: refuses when asleep or dead, silently' (no step makes a second right click while asleep); 'L2: maps to the engine's can_player_sleep problems' (engine internal, no read-out); the four L2 isInBed-patch lines (no class patch in the port, a horizon gap; sleeping_bag_broken message never shown); 'L3: chest armour model: panel 18x26x7, pillow 8x18x1, texture 128x64' (a photo cannot read the model size; the third-person photo tests presence only); 'L3: other players asleep in a bag: yOffset 1.7' (needs a second player); 'spawn stored only when there is a bed location' (only the bed-less spawnpoint branch is tested by A's spawn scenario).
- Attributes listed by check_b or by the other writer's check are covered by the other file, as the brief allows.

FAN (both files: same block facts; scenarios split)
Names settled: id fan; tile_entity TileEntityFan; shape [3.2,0,3.2,12.8,16,12.8]; faces all openblocks/textures/models/fan.png; gui null; energy null; no block state (no facing key). Tile fields saved: angle (SyncableFloat, from placer.rotationYawHead) and power (SyncableByte). Settings: fan.isRedstoneActivated (settings table in the spec: category fan, default true, Config redstoneActivatedFan), fanForce 0.05, fanRange 10.0.
Differences and the Java line that decided them:
- A's facing 'horizontal' removed: BlockFan has no block state (class has only the ctor, func_149662_c false and canPlaceBlockOnSide); the direction is TileEntityFan.angle from onBlockPlacedBy (placer.field_70759_as). A and B differed on this.
- B's blocks wrapper flattened to A's top-level shape; tile_entity added to both (B had it, A had not).
- A's shape_note moved into the java text (not a contract key).
- Decision 18: B's 'a push at 1.5 blocks east is at most 0.05 a tick' deleted. TileEntityFan#func_145845_h has no cap: force = (1 - d/fanRange) * fanForce * power/15 only.
- Push direction: angle 0 gives a = -90 degrees, so the cone points to -z (A's pig scenario uses the default angle, nothing placed with use); angle 90 gives +x (B's east scenarios). Both kept, they test different directions.
- Power: updateRedstone uses Config.redstoneActivatedFan ? the block power input : 15 (B's setting-off scenario kept, the only one that tests the 15 branch).
- Blade: bladeRotation += power/15 each tick (A's turn/still scenarios kept, both have the same proof as the Java formula).
- A's refusal scenario now also checks the cell above (0,2,0) is air, so a top placement would fail it.
- Deleted A duplicates: 'unpowered fan pushes nothing' (pig, Pos) and 'creative player in the cone' and 'survival player' (A, z direction): kept B's versions (Motion for creative and power 0, x for survival). Deleted B's duplicates: the stand-on-floor placement, the shaped column recipe (A's uses {x}{y}{z} placeholders), the yaw test (A's expect_data version), the power 0/15 pair (A's), the reload test (A's).
- B's survival step {gamemode} replaced by the command form ({command: gamemode survival @s}), restored to creative at the end; the steps page has no gamemode step.
- Summon: both files now use the object form (summon, at, nbt) and the photo form is the object form of expect_photo; A's array summon and B's array summon both replaced.
- Refused side placement: a top-click would also put the fan at (0,2,0); both cells are checked air.
- Untested (no file covers, with reason): 'L4: pushes entities in the cone each server tick, the force linear in distance and power' (linear law: only power 0 and 15 reachable, and no pair of distances is compared); 'L4: only the horizontal velocity changes' (Motion y is left out of every check, gravity moves it). The fan_push server/client lines are covered.
Result fields: TESTS n/a (test-writer mode, no code). E2E: not run (conductor: build nothing, no e2e target). cargo test and make e2e-gen not run (same rule). Checks: make contract-check VERBOSE=1 for openblocks:sleeping_bag and openblocks:fan names only 'missing -> content-author' (port not yet written) plus attributes the other writer covers; check_b.py for both names: the same kind only. make contract-compare names no DIFFERS for either name.

## Resolution

### 2026-12-30T01:13:06Z · @conductor

sleeping_bag and fan contracts settled in both writer folders: same facts, one use text, scenarios split with no duplicates; covers match features.json texts; compare clean; checks name only port-miss
