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

# openblocks: settle contracts: cannon, entity_item_projectile

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: cannon, entity_item_projectile
Files: planning/mods/openblocks.contract/cannon.json, planning/mods/openblocks.contract_b/cannon.json, planning/mods/openblocks.contract/entity_item_projectile.json, planning/mods/openblocks.contract_b/entity_item_projectile.json

## Comments

### 2026-12-30T01:23:59Z · @test-smith

[test-smith] partial: cannon and entity_item_projectile settled in both writer folders: same top-level values, scenarios split so no proof appears twice; e2e-gen and e2e-mod DRY_RUN were denied by the auto-mode classifier and not run.
Files: planning/mods/openblocks.contract/cannon.json, planning/mods/openblocks.contract_b/cannon.json, planning/mods/openblocks.contract/entity_item_projectile.json, planning/mods/openblocks.contract_b/entity_item_projectile.json
TESTS: 20 scenarios in the four files (cannon A 8, cannon B 5, entity A 3, entity B 4); cargo test -q on mods/openblocks ran with 0 tests; E2E: dry-run NOT run (the make e2e-gen + make e2e-mod DRY_RUN=1 command was denied by the auto-mode classifier; not retried; needs a human or a re-run). Checks: make contract-compare names no DIFFERS line for cannon or entity_item_projectile; writer A check and py -3 target/fleet/check_b.py name no placeholder or broken step for the entity; the cannon lines left are attributes covered by the other folder's file (allowed) plus the two notes below.

DIFFERENCES SETTLED (Java line decides):
- cannon energy: null in both. TileEntityCannon implements only IPointable, ISurfaceAttachment, ITriggerable (TileEntityCannon class header line 25). B lacked the key.
- cannon faces: {all: openblocks/textures/models/cannon.png} in both. The TESR draws the whole model from this one texture (cannon.png named by A and the outline; TileEntityCannonRenderer itself was NOT opened). Kept because the schema wants faces for TESR-drawn blocks.
- cannon facing: none in both. No metadata or onBlockPlacedBy; the surface direction is DOWN (getSurfaceDirection, lines 236-237).
- cannon gui: null in both. BlockCannon has no onBlockActivated (BlockCannon lines 9-27).
- cannon shape: [4.8, 0, 4.8, 9.6, 11.2, 11.2] in both. BlockCannon ctor line 12 setBlockBounds(0.3,0,0.3,0.6,0.7,0.7) times 16. getCollisionBoundingBox (func_149668_a) returns null (line 20-22). shape_note removed (not a schema key); its facts moved into java.
- cannon id, name, java: id cannon in both; name is now 'Item Cannon' in both (the lang tile.openblocks.cannon.name is 'Item Cannon'; the outline says 'Cannon'; the value on disk after my write is 'Item Cannon' in both files, kept). java text: setTarget (lines 183-204) has no distance check, so the 128 limit is a port guard; no speed clamp exists in the Java either.
- cannon 128 limit: the 'refused' scenario now walks the player to (0,1,126) and points at a stone at (0,0,130) (3.5 blocks away, inside the 10-block ray of MetaPointer lines 27-31), then walks back and fires; a port without the guard lands near z 130 and fails.
- cannon pointer: MetaPointer requires player.isSneaking() (line 28), so every pointer scenario holds shift around the clicks. B's no-sneak pointer scenario was removed (A's pointer scenario, with sneak, kept as the stronger one).
- cannon pointed message: the message uses the pointed block's own x, y, z (MetaPointer line 53, pointed_cannon %s, %s, %s), e.g. 'Pointed cannon at 0, 0, 130'. Lang line openblocks.misc.pointed_cannon confirms the text.
- cannon fire: fireStack lines 110-122 (pickup delay 20 at line 114; sound at 120-121 with volume 0.2 and pitch 1.0); findStack lines 96-108 (first non-empty neighbour, whole stack); func_145845_h lines 84-89 (every 20 ticks while powered). trigger lines 125-143 (20 smoke, first 4 large; ticksSinceLastFire = 0 at line 126).
- cannon default state: fields lines 38-40 (pitch 45, yaw 0, speed 1.4) and the eases at func_145845_h lines 72-80. The default-aim landing: motion (0, 0.99, 0.99) from calcMotionFromAngles (lines 155-163), gravity 0.04 a tick (entity line 37), so the shot lands at z about 49.5; expectations use radius 60 and 40 around the player.
- cannon stone shot: setTarget gives target (0.5,1,8.5) from the pointed stone at (0,0,8), distHorizontal 8, distVertical 4, lobScale clamped to 20; flight 20 ticks; enters the stone's top at z about 8.9, so the item lies about 10.4 blocks from the player: inside radius 12, outside 9.
- cannon full stack: merged A's first-stack rule (cobblestone 16 in slot 0, dirt 8 in slot 1 must stay) with B's whole-stack count check; 'Count' became 'count' (current item NBT; 1.7 Count does not exist here). The chest is at (-1,0,0) and the redstone at (1,0,0) so the flight south does not hit the redstone block.
- cannon empty neighbour: B's version kept (stronger: it also checks the stack fires within 20 ticks once it appears); it now checks the stack is present before the wait (a replace that failed used to pass trivially).
- entity water bounce: EntityItemProjectile func_70071_h_ line 50 tests Material.field_151587_i, which names.md gives as LAVA (field_151586_h is water). The Java bounces in lava, not water. The scenario was rewritten: a 10x10 lava pool at y 0, netherite ingot as the stack (fire-proof, so vanilla fire does not remove it; this fire point was not checked in the Java), projectile must still exist at 60 ticks and no item may land within 6. The covers keep the features text word for word (both lines), so the covers still say 'water': see follow_ups.
- entity on ground friction (lines 62-80): NOT testable. The server converts the projectile in the same tick it lands (line 103-110) and the new item gets only the NBT (func_70109_d), not the motion, so the 0.588 friction never shows. The old sliding scenario tested only the landing distance, so it was dropped (no covers claimed). Left out: no step can see it.
- entity merge: B's scenario kept (stronger: a projectile above an equal stone merges at the first tick, line 58 with flag ticks%25==0; lines 114-118). A's water-column merge dropped (it also used water). Count to count.
- entity size 0: B's scenario kept; 'Item.Count' became 'Item.count'. A stack at size 0 is removed by line 99-101 (item.count <= 0).
- entity landing: A's scenario kept (line 103-110; the same tag, custom_data mark, one item).
- entity pickup delay: B's scenario with wait 21 and the check 'delay + age >= 20' (the sum is exactly 20 while age is at most 20; the fire tick is unknown within the first 20 ticks, so >= is used). Reading PickupDelay and Age through 'command' saves relies on the harness reading the number from the reply: not checked.
- entity lifespan: covered only for the size 0 part; the ItemExpireEvent part (lines 84-97) is not tested (needs a long wait and an event hook).

NOT COVERED (and why):
- cannon speed clamp 0..6.0 with NaN reset: the Java has no clamp. The largest speed the aim can ask for (target 127 blocks straight below, scale 20) is about 5.95 (lines 186-199: velocity (127 - 8.04) times 0.05), so the guard never binds on any aim a step can make. Port guard, not a step's fact. Left out.
- cannon render range 32 beyond its box: a photo can only show the aim line near the cannon; the 32-block range part is not tested (the 'only while holding the pointer' part is tested in B).
- cannon fire sound (0.2, 1.0), smoke (20, 4 large) and recoil timer: no sound step and smoke is client-only; left out (the attribute counts as covered by its tested part: whole stack fired).
- cannon model and aim line details (recoil keyframes, wheel turns, 200 points): one photo diff only (A, level 5); the keyframes cannot be checked by a step.
- entity onEntityItemUpdate hook (line 27-28: a stack whose onEntityItemUpdate returns true ends the tick): no step can hold an item of this mod that answers true, so left out.
- entity rendered as an item (L5): the Java group does not check the renderer; a photo of a flying item is not reliable. Left out.
- entity fizz sound (random.fizz 0.4, 2.0 to 2.4 pitch, line 54): a person listens; left out.
- entity lifespan and ItemExpireEvent: part only (see above).

NOT FROM THE OTHER FOLDER: I read the two writers' files only (both folders, my four names). I did not open any other name.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

All four files settled and committed. Partial only because the e2e dry run was not run, which its prompt had ruled out until step 8.
