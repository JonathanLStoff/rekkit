---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: scenarios that look at the screen for what the player sees (main's unseen look and tooltip checks)

## Description

## Comments

### 2026-12-31T23:42:34Z · @test-smith

[test-smith] done: 11 new scenarios look at the screen for 11 look claims and the tooltip claim; 5 claims have an existing photo scenario to name, 5 get a proposed wording. No fault of the mod found.
Files: planning/mods/openblocks.contract/zz_seen.json
STATUS: done
TESTS: 11 added in zz_seen.json; each passed at least twice as it now stands and its broken twin failed for the right reason (thing left out, or the wrong block/colour). contract_check names none of them.
E2E: played with try.py --drawn, build native-050b304-f5bdc8a4b5c3; no build, no dry run, no make target.

SETTLED BY NEW SCENARIOS: paintcan: 'sn a used blue paint can has a bar in its slot, and its tooltip reads #0000FF'; sponge: 'sn a sponge that takes lava is a fire in a cloud of smoke'; canvas: 'sn a canvas made of sandstone looks as sandstone does from both sides, and an empty one is canvas'; grave: 'sn a grave stands another way for each of the four directions, and a wrench leaves its picture as it is'; vacuumhopper: 'sn a vacuum hopper set by hand on the floor and on a wall is seen, smaller than a cube'; beam: 'sn a stack of 64 beams is seen in a slot under its name, with a picture of its own'; guide: 'sn a guide is a cube that lights the floor around it at night'; cannon: 'sn smoke hangs over a cannon that fires'; luggage_mob: 'sn purple sparks are seen where a luggage was after a sneaking click'; builder_guide: 'sn the trail from a builder guide to the block it set is seen'; explosive: 'sn the blast of the enchantment is seen as an explosion cloud'. The paintcan one also settles the mod-wide tooltip claim (openblocks:openblocks).

SETTLED BY AN EXISTING SCENARIO, lead adds the covers (claim word for word as contract_check lists it):
- fan 'material circuits; not opaque; box ...' -> fan.json 'fan is drawn on screen (blade, stand and base from fan.png)'
- sleeping_bag 'registered as an iron chest-armour item ...' -> sleeping_bag.json "worn bag is drawn on the player's back in third person"
- sonicglasses 'registered, armour in the helmet slot only ...' -> sonicglasses.json 'worn sonic glasses draw the glasses model on the player seen from behind'
- cannon 'registered, placed only on top of a solid block ...' -> cannon.json 'the cannon shows its texture as the original does, from three sides and in a slot'
- projector 'registered as projector ...' -> projector.json 'a projector is half a block from every side, in the world and in a slot' (slab and, on the second block, the cone of pass 1)
All five played once in run sn9 and passed. I looked at the pictures of all but the sleeping bag (its photo_worn.png was overwritten by the glasses' photo of the same name).

NO PHOTO, PROPOSED WORDING (none matches the checker's word list; nothing is lost):
- player_magnet: "blocks, in order: hardness below 0 refused (bedrock, command block); getRenderType 0 accepted, which the port reads as a full collision shape or a listed kind (... unchanged ...), but not the kinds with a getRenderType of their own (... rest unchanged ...)"
- crane_control: "the crane is silent and throws no sparks of its own (isMagic false for the player magnet)"
- crane_backpack: "recipe (Config.java 698-709): shapeless, crane_engine, crane_magnet, two beams, three lines, minecraft:leather; result 1"
- pedometer: "right click starts tracking; sneak right click resets; running right click writes the data lines in the chat"
- grave: "right click without a shovel writes the death message in the clicking player's chat; the click is always used"
player_magnet and crane_backpack only contain the words 'render' and 'beam'; the crane claim is about an absence. pedometer and grave are different: a player does read those lines in the chat, but the harness sets chatScale 0, so no photo can show them. Their expect_message steps read the chat's lines from the game, not the picture. Rewording silences the check without anyone having seen the lines.

### 2027-01-01T01:53:42Z · @test-smith

[test-smith] done: 20 scenarios in zz_seen.json: 14 look at the screen for the open claims, 6 ('sn fix ...') replace weak or unsteady ones. All claims of the bead are now seen; no fault of the mod found. same_as in expect_photo is checked by nothing: 29 checks in 19 openblocks scenarios compare nothing.
Files: planning/mods/openblocks.contract/zz_seen.json
STATUS: done
TESTS: 20 in all (11 in round 1, 6 in round 2, 3 in round 3); round 1: 11 added in zz_seen.json; each passed at least twice as it now stands and its broken twin failed for the right reason (thing left out, or the wrong block/colour). contract_check names none of them.
E2E: played with try.py --drawn, build native-050b304-f5bdc8a4b5c3; no build, no dry run, no make target.

SETTLED BY NEW SCENARIOS: paintcan: 'sn a used blue paint can has a bar in its slot, and its tooltip reads #0000FF'; sponge: 'sn a sponge that takes lava is a fire in a cloud of smoke'; canvas: 'sn a canvas made of sandstone looks as sandstone does from both sides, and an empty one is canvas'; grave: 'sn a grave stands another way for each of the four directions, and a wrench leaves its picture as it is'; vacuumhopper: 'sn a vacuum hopper set by hand on the floor and on a wall is seen, smaller than a cube'; beam: 'sn a stack of 64 beams is seen in a slot under its name, with a picture of its own'; guide: 'sn a guide is a cube that lights the floor around it at night'; cannon: 'sn smoke hangs over a cannon that fires'; luggage_mob: 'sn purple sparks are seen where a luggage was after a sneaking click'; builder_guide: 'sn the trail from a builder guide to the block it set is seen'; explosive: 'sn the blast of the enchantment is seen as an explosion cloud'. The paintcan one also settles the mod-wide tooltip claim (openblocks:openblocks).

SETTLED BY AN EXISTING SCENARIO, lead adds the covers (claim word for word as contract_check lists it):
- fan 'material circuits; not opaque; box ...' -> fan.json 'fan is drawn on screen (blade, stand and base from fan.png)'
- sleeping_bag 'registered as an iron chest-armour item ...' -> sleeping_bag.json "worn bag is drawn on the player's back in third person"
- sonicglasses 'registered, armour in the helmet slot only ...' -> sonicglasses.json 'worn sonic glasses draw the glasses model on the player seen from behind'
- cannon 'registered, placed only on top of a solid block ...' -> cannon.json 'the cannon shows its texture as the original does, from three sides and in a slot'
- projector 'registered as projector ...' -> projector.json 'a projector is half a block from every side, in the world and in a slot' (slab and, on the second block, the cone of pass 1)
All five played once in run sn9 and passed. I looked at the pictures of all but the sleeping bag (its photo_worn.png was overwritten by the glasses' photo of the same name).

ROUND 2
No change to scripts/ or planning/harness.md was needed: ctl options-set chatScale 1.0 shows the chat, 0.0 hides it at the end; gamerule send_command_feedback is off meanwhile, so the harness's own lines stay out. Every step runs also after a failed one, so both are put back. Limit: if the whole run is cut off in between, that game is over anyway.
- pedometer, grave: 'sn the pedometer's data lines ...', 'sn the death message ... word for word' (the picture equals the one tellraw gives for the same words). Each ends with a photo without chat; the photo scenario played after them in run sn18 has none either.
- crane_control: 'sn the working crane hangs in the picture without a spark ...': 0 pixels change at rest, at the lift and while carrying; portal particles thrown at the magnet by a command are seen. The magic magnet itself (the turtle's) is not in the port, so the command stands in for it. No older crane photo compared a working crane with itself.
- projector 'sn fix the cone ...': smooth stone wall behind; same_as replaced by diff_from in two steps, otherwise every step kept.
- sonicglasses 'sn fix worn sonic glasses ...': own photo names.
- sleeping_bag 'sn fix worn bag ...': own photo names, and more: the old check could not fail (limit 300 px; 705 to 2836 px change with no bag at all), and the picture shows a sleeper, because a worn bag puts its wearer to sleep at night and comes off by day. It now checks the bag's own blue on the sleeper after the screen has darkened. So the scenario's name ('on the player's back') promises more than any player can see. I looked at the picture: the blue bag lies round the sleeper, the head at its end.
The old bag scenario also leaves the camera in the outside view, so the next one is seen from the wrong side (run sn9: the glasses from the front); the replacement puts it back.
Fail once: twins with the thing left out; for the bag also run sn19 with --start-pack painting its texture red. Pass twice in their final form: pedometer sn21 sn22, grave sn11 sn18 sn22, crane sn17 sn18, cone sn12 sn13 sn20, glasses sn12 sn13 sn20, bag sn17 sn20. The pedometer failed once in sn18 on swaying sea plants behind the chat; it looks at the sky since.
ROUND 3 (openblocks-two-older), build native-050b304-06f840b99642
- glider, both 'sneaking in the glider ...': the runner speeds waits of 60 and more up to 200 ticks a second; the player's flight runs on the client, which stays near 20 a second (state.ticks). So a wait of 330 was 415 server ticks and 58 flight ticks. Mended with the harness's own "real_time": true and a wait of 130 instead of 330; the speed limits are unchanged. Both twins had the fault. 8 plays each, all passed (sn31-33, sn37-41); without sneaking both fail on the speed.
- cartographer 'in another dimension it waits with its map': no mod fault, nothing is lost. After a dimension change the game ignores the player's clicks for about 60 ticks. In survival, with the item count read: use after 60 ticks worked 6 of 6 times; after 20 or 5 it was ignored 8 of 8 times, with the cartographer still in the inventory each time; a snowball was ignored 6 of 6 times as well and flew after 200 more (runs sn35, sn36). The old scenario waited 60, in creative, where a click that was ignored looks like a loss: in the recorded plays that had the item in slot 1, 5 of 9 found no cartographer. Now it waits 200 after each change. The missed hit: the cartographer moves near its owner and the client sees it a moment late. Now one without an owner, which stands still, is given the map and hit at fixed angles; the item is selected by its name, as fallen leaves and string sometimes took slot 1. 5 plays, all passed (sn37-41); it fails without the map and when the player stays in the overworld.

### 2027-01-01T01:53:43Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-seen-looks: Error: validation: issue openblocks-seen-looks already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-31T23:42:35Z · @conductor

11 new scenarios look at the screen for 11 look claims and the tooltip claim; 5 claims have an existing photo scenario to name, 5 get a proposed wording. No fault of the mod found.
