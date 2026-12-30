---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: run the crafting scenarios of both guns

The ticket requires them to pass and they have not been run against the new item and recipe files.

## Comments

### 2026-12-28T21:48:44Z · @subagent

[subagent] partial: Corrected the scenarios that failed by their own mistakes and the same mistakes elsewhere; the held chest and pig not reaching the Nether look like the mod's fault. Not replayed.
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/christmas_spiders.json, planning/mods/gravrust_gun.contract/dimension_and_logout.json, planning/mods/gravrust_gun.contract/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract/gravity_gun.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/pull.json, planning/mods/gravrust_gun.contract/settings.json, planning/mods/gravrust_gun.contract/sounds.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/zombie_gun.json, planning/mods/gravrust_gun.contract_b/block.json, planning/mods/gravrust_gun.contract_b/christmas_spiders.json, planning/mods/gravrust_gun.contract_b/dimension_and_logout.json, planning/mods/gravrust_gun.contract_b/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract_b/gravity_gun.json, planning/mods/gravrust_gun.contract_b/held_gun.json, planning/mods/gravrust_gun.contract_b/launch.json, planning/mods/gravrust_gun.contract_b/pick_up.json, planning/mods/gravrust_gun.contract_b/pull.json, planning/mods/gravrust_gun.contract_b/settings.json, planning/mods/gravrust_gun.contract_b/sounds.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/targeting.json, planning/mods/gravrust_gun.contract_b/thrown_creepers.json, planning/mods/gravrust_gun.contract_b/zombie_gun.json
STATUS: partial (no game was run; nothing below is replayed yet)
TESTS: 0 added; make contract-check MOD=gravrust_gun passes
E2E: not run
PER SCENARIO (each also in contract_b where it has a copy there):
- 'dimension B' pig and chest, 'logout B' pig: 'count: 1' without (?i). Also: the pig scenario now checks the pig was lifted before travelling; the chest scenario's item check counts only chest, diamond and gold ingot items (it saw 5 unrelated or unidentified items across all levels).
- 'block B: a loot chest...', 'block B: a pig spawner...', 'supercharged (b): crafted DEI EGE IEO...': setblock step with block data -> ctl setblock, expecting 'Changed the block'. Crafter area 4 -> 5 wide.
- 'settings B: grabBlockMode 2...', 'stone coming down on a torch...', 'sounds B: supercharged gun is taken out...': regions over uncleared terrain. A plot reaches only from -2 to width-3; no area helps on the low side, so -3/-4 became -2, and [9,9] areas counted to 8 became 11 wide/deep. Same change wherever it occurred (block, dimension, tag, gravity_gun, launch, pick_up, pull, settings, sounds, supercharged, targeting; held_gun areas).
- 'supercharged (b): a mob 13 blocks off...': tp facing without 'anchored eyes' aims from the feet, so the look was level at 1.62, over the 1.4 high cow. Now aims eyes to eyes; the '18 off' half could not fail before. Same in five other (b) scenarios.
- 'held_gun B: ... stops the off hand' (both guns) and 'gravrust_gun B: the off hand places nothing': right down, wait 2, right up.
- 'thrown creeper B' (all four): not the command's length. The game answered 'Monsters cannot be summoned in Peaceful difficulty' (try.py's trace of gga4); longer commands do go through ctl. Now 'difficulty easy' first. Same in both christmas scenarios, 'settings B: a creeper thrown...' and both 'zombie gun B'. 'zombies with a gun leave dirt' also clears the terrain its west lane stood in.
- 'block B: a player stands on a stone stopped...': 0.925 is right (EntityBlock constructor a(0.925F, 0.925F); port SIZE 0.925). Not the mod's fault: by the numbers the block was held at about 114.189, fell two ticks (0.117) to 114.072 before the freeze, and the client stood the player on its older copy: 114.189 + 0.925 = 115.114, measured 115.113. Now frozen while held at rest, then let go.
HELD TO BE THE MOD'S (or not a scenario's):
- 'a held chest goes to the Nether once...' (gga1) and 'dimension B: a held chest...' (gga4): the chest is found in no level after 80 to 120 ticks in the Nether and turns up in the overworld on return.
- 'dimension B: a held pig...' (gga3): the pig stayed on the overworld floor and did not follow. Probably the same fault; the new check tells whether it was lifted at all.
- 'tagged stone is not picked up' (gga4): the harness's block_tag step gave up 30 s after /reload; not looked into.
UNTESTED: none dropped; no expectation was loosened, except that narrowed regions no longer look at x -3 and -4.

### 2026-12-29T04:01:02Z · @test-smith

[test-smith] partial: Photo scenarios of gravrust_gun corrected (chat, time, aim); files check, not replayed
Files: planning/mods/gravrust_gun.contract/block_look.json, planning/mods/gravrust_gun.contract/christmas_spiders.json, planning/mods/gravrust_gun.contract/gravity_gun.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/launch_kick.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/block_look.json, planning/mods/gravrust_gun.contract_b/christmas_spiders.json, planning/mods/gravrust_gun.contract_b/gravity_gun.json, planning/mods/gravrust_gun.contract_b/gun_model_fancy.json, planning/mods/gravrust_gun.contract_b/gun_model_simple.json, planning/mods/gravrust_gun.contract_b/held_gun.json, planning/mods/gravrust_gun.contract_b/launch_kick.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: partial (nothing replayed: no games, no builds here)
TESTS: 0 added; photo scenarios corrected in place: 51 in contract, 27 in contract_b
E2E: make contract-check MOD=gravrust_gun passes (files only); no photo scenario has been played since the edit

ROUND 3, photo scenarios
- All: time set noon (dark rooms keep midnight), gamerule advance_time false, weather clear at the start; advance_time true at the end. Regions lie at x >= 0.70, or y <= 0.51, or over an open inventory panel, which hides the chat.
- launch_kick, held_gun 'comes up' and 'gun changing', gun_model_*, 'drawn in the hand': region from x 0.70. Compared on the ggp1/ggp2/ggp5 photos: 0 pixels differ in still, settled, use, still_up, again, attack and in fancy default against forceCustomModel 2; up/empty still differ by 62000 to 110000. The 582 and 482 pixels were a fading chat line, not daylight. held_gun B regions moved the same way.
- launch_kick B (both), block_look [b] (four): 'ctl screenshot target/e2e-report/...' is relative to the run's folder and failed with 'path not found' (seen for launch_kick B, ggp1); now photo steps, texts name photo_*.png.
- Armor stand: region on the gun, left of the toast. Tooltips and inventory icons: region on the tooltip or the slot instead of the whole picture. Items on the ground: look lower, region above y 0.5.
- Arms in third person (4): camera pose 4 blocks behind, 25 degrees down; region on the hanging left arm, computed, at y 0.25 to 0.33.
- Tooltip B: survival, slot 0.
- Cracks (2): iron block at eye height, wooden pickaxe, 160 ticks of its 250; region on the front face above the crosshair.
- block_look stone, chest, spawner, kinds: look 30 degrees up, larger plot, only sky behind; look level again before letting go. Minimum raised from 300 to 1000 in kinds, since drifting clouds alone can change some hundred pixels.
- block_look top slab: DIFFERS FROM THE REQUEST: a white concrete wall is behind it, not sky. The empty half below the slab must be seen level, where the view is terrain, and above the chat, so the camera stands to the east, 15 degrees down.
FAILS RIGHTLY (the mod's): block_look, until the block in flight is drawn.
UNPROVEN: camera pose with f5 (that the player is drawn, and the computed arm and slab regions); look at photo_*_arms_* and photo_block_look_slab first.

ROUND 2 (this file was not written then, although the hand-back said so)
- look-at uses the block's coordinates; off-hand half in survival; attacking a block at tick rate 20 for 60 ticks; first block_tag step dropped in both cannot_grab B; chest reload under tick freeze; orb frozen until the click; fuel B in a closed obsidian box with position checks. Not replayed as far as known here.
- The mod's: a held chest never arrives in the Nether (hooks/src/travel.rs).
UNTESTED: the kick's direction (up, not sideways) and colours of the glow are for a person to see.

### 2026-12-29T05:04:21Z · @test-smith

[test-smith] partial: Menu scenarios of gravrust_gun corrected (buttons with a screen open, lever, pull); files check, not replayed
Files: planning/mods/gravrust_gun.contract/gravity_gun.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract/keys_and_packets.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/keys_and_packets.json, planning/mods/gravrust_gun.contract/held_gun.json
STATUS: partial (nothing replayed: no games, no builds here)
TESTS: 0 added; 10 scenarios corrected in contract, 3 of them also in contract_b
E2E: make contract-check MOD=gravrust_gun passes (files only)

Menu scenarios (round 4)
- Villager/chest opened by the empty hand or stick (gravity gun and supercharged: villager, and chest+table+lever; held gun: both trades): the opening press is now one click, so nothing is let go while a screen is open. The same shape was in the chest+table+lever pair and in 'held gun: gravity gun opens no trades', found by reading (ggh5's trace shows the gravity gun chest one failing the same way).
- keys B, inventory open: click_at on the open screen, at an empty spot beside the panel (the harness's own step, a real mouse click on the screen, so the name still holds). Checked before and after that the screen is open.
- with the chat open: same correction, at the top middle of the window. NOT SEEN: that horizon-ctl screen reports the chat as something else than playing.
- keys B, inventory during a pull: up comes after the screen is closed. Added: the screen is checked open, and a new press then pulls the same cow on by more than 1 block in 40 ticks. The cow stopping while the button was still down, and only starting again on a new press, shows that the screen ended the pull.
- supercharged (b) lever: most likely switched twice. Its 'mouse right click' took 0.33 s at 60 ticks a second, and a held use repeats every 4 ticks; the sibling scenario's down, wait 2, up (3 ticks) powers its lever in ggh5. Both lever presses use that now: the gun's too, since a double switch would have hidden the gun switching it. Not proven by a replay.
Rounds 2 and 3 were reported in the earlier version of this file and in the hand-back.

SEEN, NOT CHANGED
- 'the gun changing in the same slot' (ggh1): held_swap_as_first, 2811 pixels of at most 100. All larger differences lie in the corner x 0.97-1.0, y 0.81-0.85, at most 14 of 255 a channel; the gun itself is the same. Cause not known.
- 'simple model: drawn in hand with forceCustomModel 1' (ggh3): its baseline photos fs_flat_* and fs_fancy_* were not in part_ggh3; the three simple model scenarios must play in one part.
- 'supercharged gravity gun: name, stack size...' (ggh3): forceload got 'no reply', so the game or its socket was gone.
UNTESTED: none new

### 2026-12-29T05:13:55Z · @test-smith

[test-smith] partial: Cows pinned by movement_speed 0 instead of slowness; survival before the supercharged (b) tooltip; not replayed
Files: planning/mods/gravrust_gun.contract/hold_and_drop.json, planning/mods/gravrust_gun.contract/keys_and_packets.json, planning/mods/gravrust_gun.contract/pull.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/hold_and_drop.json, planning/mods/gravrust_gun.contract_b/keys_and_packets.json, planning/mods/gravrust_gun.contract_b/pull.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: partial (nothing replayed: no games, no builds here)
TESTS: 0 added; 16 scenarios corrected in contract and their 16 twins in contract_b
E2E: make contract-check MOD=gravrust_gun passes (files only)
- Every cow that relied on slowness 9 (15 scenarios: hold_and_drop 6, keys_and_packets 5, pull 4) now has attribute minecraft:movement_speed base 0 instead. The slowness effect is gone, resistance and health are kept. No other scenario of the contract used slowness.
- supercharged gravity gun (b): name, Supercharged line: gamemode survival right before open-inventory; it had set no mode of its own.
- Other scenarios that open the inventory: the tooltip and custom-model ones set survival before. gravity gun B 'drawn in the hand, in the inventory' and the two keys B ones set creative on purpose and measure on the creative screen, or need only that a screen is open. Not changed.
Of the other ggh5 failures, the villager/chest and chat ones were corrected in the round before; that run had started earlier.
UNTESTED: none new

### 2026-12-29T05:29:55Z · @test-smith

[test-smith] partial: 13 lasting scenarios for portals, teleports, relog, walls and pictures added to gravrust_gun; not played yet
Files: planning/mods/gravrust_gun.contract/dimension_and_logout.json, planning/mods/gravrust_gun.contract/hold_and_drop.json
STATUS: partial (written, not played: no games, no builds here)
TESTS: 13 scenarios added, all headless, no photos, keys or clicks on screens
E2E: make contract-check MOD=gravrust_gun passes (files only)
RUN: py -3 scripts/qa/try.py gravrust_gun lasting "lasting: "   (selects exactly these 13)

dimension_and_logout.json (9)
- 1: a held chest / a held pig goes through a Nether portal with its holder and back (2)
- 2: a chest held into a portal stays held, and let go there comes down beside it
- 3: a held pig sent to the Nether alone stays there and is no longer held
- 4: a held chest sent to the Nether alone comes down there with its diamonds
- 5: a held chest is there once when the world is left at once / 2 / 4 ticks after its holder went to the Nether (3)
- 7: no picture of a held stone is left after leaving and joining again
hold_and_drop.json (4)
- 6: a held stone walled off from its holder is brought to them, still held; quick turns leave one held stone with one picture
- 7: no picture of a stone is left once it has landed; no picture of a stone is left after a launch

SET-UP: absolute places. Overworld rooms at x 1600 to 20800 in steps of 1600, z -4000; Nether rooms at x 200 to 1600, z -500; both y 100 to 109, closed obsidian. Plots stand at z 1022 and up, and the older Nether rooms at the plots' own coordinates, so none meet. Each scenario force-loads its chunks, waits 300 ticks for them, and at its end returns the player, empties both rooms (portals too) and removes the forceloads.
MEASURED: counts are over both levels ('execute if entity' without a place). Any gravrust_gun:block or picture left by an earlier scenario is killed at the start, so each one answers only for itself.
LIMITS
- 5: a chest still in flight after 100 ticks counts as the one, but its contents are then not checked. It also searches the diamonds only in the cells in line with the holder; a chest that comes down elsewhere fails the scenario.
- 5: the ticks are waits before the relog begins; leaving through the pause menu adds some, so 0 means as soon as the harness can.
- 6: the wait is 15 ticks plus what the harness's commands take.
- 2: beside the portal means the floor cells right before or behind it, 2 to each side.
UNTESTED: none of the seven points is left out

## Resolution

### 2026-12-29T06:45:22Z · @conductor

The crafting scenarios of both guns pass, by mouse in a crafting table (ggh4, ggh5) and headless.
