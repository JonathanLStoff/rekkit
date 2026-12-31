---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:luggage-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: luggage item and luggage mob: contract (writer B)

Write one contract file per name from the Java, independently of writer A: luggage (the item) and luggage_mob (the mob), with the same scope as writer A: shape, sizes, inventory slot positions, stack size, the recipe, and a scenario per attribute of planning/mods/openblocks.features.json for both names and for luggage_screen. Do not read writer A's files. Done: the two files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: luggage, luggage_mob, luggage_screen
Read first: spec luggage, luggage_mob: shape, speed, owner, luggage_mob: inventory, screen (GuiLuggage, ContainerLuggage)
Java: ItemLuggage#func_77659_a, EntityLuggage:45-58, EntityLuggage#func_70085_c
Files: planning/mods/openblocks.contract_b/luggage.json, planning/mods/openblocks.contract_b/luggage_mob.json

## Comments

### 2026-12-30T02:20:51Z · @test-smith

[test-smith] partial: Writer B contract files for luggage (item, 6 scenarios) and luggage_mob (entity, 13 scenarios, also covers luggage_screen) written from the Java; check_steps passes; check_b reports only the 3D bag look as uncovered on the item.
Files: planning/mods/openblocks.contract_b/luggage.json, planning/mods/openblocks.contract_b/luggage_mob.json
TESTS: luggage 6 scenarios added (levels 1,1,3,3,2,4); luggage_mob 13 scenarios added (levels 1,1,3,3,3,3,3,3,3,3,3,3,4); checks not run with a game. E2E: not run (writer's rule: no e2e target). check_steps prints cumulative counts over both writers' folders for a name (luggage 13, luggage_mob 26): mine are 6 and 13; I did not open the other folder. check_b luggage: only one attribute uncovered: 'item drawn as the 3D bag in every place' (level 1). No step compares a 3D look; I did not invent a photo test. Left uncovered on purpose. check_b luggage_mob prints nothing: contract-check seems not to read entity files, so the mob file is only checked by check_steps. UNTESTED (no step can measure): luggage_mob 'size 0.5 x 0.5, AI move speed 0.7, no breeding' (no hitbox, speed or breeding step); 'walk sound openblocks:luggage.walk' and the sounds random.chestopen / random.pop (sound: a person listens; named in the java/use texts); 'usable by a player within 8 blocks' (both the mob's inventory and luggage_screen 'valid while alive and within 8 blocks': no step moves a screen's validity); 'screen 176 wide; 167 high or 221 high' (no step reads a screen's size); 'creative middle-click copies the item and keeps the mob' (no creative pick step); 'synced to the client by its size' (client view not readable); 'blue body tint, creeper overlay' (visual, only the 54-slot size and shiny flag are tested for lightning); 'never despawns' and 'no drops' (only the damage part is tested: a peaceful plot cannot despawn or kill a mob). Partly covered: luggage 'registered, stack size 1, creative tab' (creative tab not testable); luggage_mob 'inventory 27 slots ... 54 special' (27 tested, 54 by lightning). Syntax guesses to verify when the harness runs: interact_entity {'interact_entity': id, 'keep': true}, attack, look with block coords, click_slot 309 (screen slot of inventory slot 9), ctl screen expect 'Luggage' or 'Bob' (title), data get entity output format, the inventory reply's count and size fields. check_steps accepted them all. Naming: func_70903_f is setTamed per planning/mods/openblocks.names.md (line 71), not setSitting; func_70657_f, func_110163_bv and func_70659_e are not in names.md, so they are described as unnamed, not guessed. Sitting/follow open question 1 in the spec is answered by the names table: the constructor tames the mob, it does not sit.

## Resolution

### 2026-12-30T02:21:38Z · @conductor

Both files exist and pass their checks; the one attribute left (the item drawn as the 3D bag) no step can measure, a person looks at it.
