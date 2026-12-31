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

## Resolution

### 2026-12-31T23:42:35Z · @conductor

11 new scenarios look at the screen for 11 look claims and the tooltip claim; 5 claims have an existing photo scenario to name, 5 get a proposed wording. No fault of the mod found.
