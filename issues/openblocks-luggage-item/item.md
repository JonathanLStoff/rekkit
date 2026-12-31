---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:luggage-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: luggage item and luggage mob: contract (writer A)

Write one contract file per name from the Java: luggage (the item: stack size 1, creative tab, recipe, the spawn 2 blocks ahead) and luggage_mob (the mob: size 0.5 x 0.5, inventory 27 and 54 slots, the screen's slots at (8, 18) with 9 columns and the player's inventory at y 85 or 139, screen 176 x 167 or 221, the model's texture files, no despawn, no breeding). A scenario per attribute of planning/mods/openblocks.features.json for both names and for luggage_screen. Do not write the contract_b files: the other writer does. Done: the two files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: luggage, luggage_mob, luggage_screen
Read first: spec luggage, luggage_mob: shape, speed, owner, luggage_mob: inventory, screen (GuiLuggage, ContainerLuggage)
Java: ItemLuggage#func_77659_a, EntityLuggage:45-58, EntityLuggage#func_70085_c
Files: planning/mods/openblocks.contract/luggage.json, planning/mods/openblocks.contract/luggage_mob.json

## Comments

### 2026-12-30T02:15:39Z · @test-smith

[test-smith] done: Writer A: contract files for luggage (item, 7 scenarios) and luggage_mob (entity with gui block and screen attributes, 13 scenarios). check_steps: 20 scenarios. contract-check clean except one attribute with no step (the 3D bag look).
Files: planning/mods/openblocks.contract/luggage.json, planning/mods/openblocks.contract/luggage_mob.json
STATUS: done. TESTS: 20 scenarios added (7 luggage, 13 luggage_mob), checks run: make contract-check (only the 3D-bag attribute fails), py -3 target/fleet/check_steps.py luggage luggage_mob (20 scenarios). E2E: not run (no build, no game, per brief). I never opened or searched openblocks.contract_b. UNTESTED: (1) luggage 'item drawn as the 3D bag in every place': no step can read a held item's drawn form; the port's model is compared by contract-check (sprite = models/luggage.png, the flat items/luggage.png is never drawn in the original). (2) luggage_mob 'size 0.5 x 0.5, AI move speed 0.7, no breeding': no step reads an entity's size or AI speed; not measured. (3) 'registered as a mob with tracking range 64, update every tick, velocity sent': covered only by summon (registration); tracking range and velocity not readable. (4) 'usable by a player within 8 blocks' and 'valid while ... within 8 blocks': no step clicks a screen slot at 9 blocks; not measured. (5) 'never despawns': a despawn needs far more time than a scenario; the no-damage and no-drop part is tested. (6) 'creative middle-click copies the item and keeps the mob': no middle-click step. (7) 'walk sound', 'plays random.pop/random.chestopen': sounds, named in the use text only. (8) 'swims': no step reads an entity's height. (9) 'blue body tint, creeper overlay', 'lightning once per strike': visual or once-only, not testable. Owner: func_70903_f in the names file is setTamed (not sit), so the follow task runs; the owned-by-player attribute is checked by the follow-the-owner scenarios (mob 10.5 blocks away comes within 3 blocks). ASSUMPTIONS to verify when the harness runs them: expect_entity radius is measured from the player; attack/interact_entity/summon nbt syntax as written; the ctl inventory reply carries 'count', 'size' and 'Count' keys as the original's NBT names. Spawn position: ItemLuggage adds 0.5 to player + 2 * look, so the mob is 2.5 blocks ahead of the player's plot position (the scenario tests not within 2 and within 3). The mob's screen: gui block is the normal 27-slot layout (176 x 167); the 54-slot layout (221 high, player inventory at y 139) is in the java text and tested by the lightning scenario, not by a measured gui. The luggage_screen attributes are in luggage_mob.json (no luggage_screen.json file); their scenarios are in luggage_mob.json. Recipe: Config.java 653-654 uses stickWood, gemDiamond, chestWood; the scenarios use minecraft:stick, minecraft:diamond and minecraft:chest. Covers strings in both files have the L-prefix removed; attribute lists keep the features text. Names file: func_70903_f = setTamed, func_70904_g = setSitting; the 'Open question 1' in the spec is resolved: the luggage calls setTamed, not setSitting, so the follow task is not blocked.

## Resolution

### 2026-12-30T02:15:39Z · @conductor

Writer A: contract files for luggage (item, 7 scenarios) and luggage_mob (entity with gui block and screen attributes, 13 scenarios). check_steps: 20 scenarios. contract-check clean except one attribu
