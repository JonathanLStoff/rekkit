---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: repairs after the fifth review (mirrored textures, sonic glasses, chest loot, small ones)

## Description

## Comments

### 2026-12-31T10:14:55Z · @domain-builder-pro

[domain-builder-pro] done: All twelve points of the fifth review are in, and the snow layers of /dev/null; only other fluids in a held tank stay a difference, for the engine cannot draw them. Last build native-050b304-5782c5907a2f, final runs without failure.
Files: mods/openblocks/content/assets/openblocks/models/item/cannon.json, mods/openblocks/content/assets/openblocks/models/item/donation_station.json, mods/openblocks/content/assets/openblocks/models/item/grave.json, mods/openblocks/content/assets/openblocks/models/item/paintmixer.json, mods/openblocks/content/assets/openblocks/models/item/sonicglasses_worn.json, mods/openblocks/content/assets/openblocks/models/item/trophy/ocelot.obj, mods/openblocks/content/assets/openblocks/models/item/trophy/silverfish.obj, mods/openblocks/content/assets/openblocks/models/item/trophy/snow_golem.obj, mods/openblocks/content/data/openblocks/recipe/autoanvil.json, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/base/panel.rs, mods/openblocks/hooks/src/death/draw.rs, mods/openblocks/hooks/src/decor/donation_station.rs, mods/openblocks/hooks/src/decor/flag.rs, mods/openblocks/hooks/src/decor/mod.rs, mods/openblocks/hooks/src/gadgets/devnull.rs, mods/openblocks/hooks/src/gadgets/mod.rs, mods/openblocks/hooks/src/gadgets/sonicglasses.rs, mods/openblocks/hooks/src/gadgets/sound_events.rs, mods/openblocks/hooks/src/imaginary/loot.rs, mods/openblocks/hooks/src/imaginary/mod.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/hooks/src/luggage/screen.rs, mods/openblocks/hooks/src/paint/mixer.rs, mods/openblocks/hooks/src/paint/mixer_screen.rs, mods/openblocks/hooks/src/paint/paint_brush.rs, mods/openblocks/hooks/src/paint/stencil.rs, mods/openblocks/hooks/src/world/cannon_render.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/src/decor/donation_station.rs, mods/openblocks/src/decor/trophy_draw.rs, mods/openblocks/src/gadgets/devnull.rs, mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/src/gadgets/mod.rs, mods/openblocks/src/gadgets/sonicglasses.rs, mods/openblocks/src/imaginary/glasses.rs, mods/openblocks/src/imaginary/mod.rs, mods/openblocks/src/machines/tabs.rs, mods/openblocks/src/paint/mixer_screen.rs, mods/openblocks/src/paint/paint_brush.rs, mods/openblocks/src/paint/stencil.rs, mods/openblocks/src/world/cannon_render.rs, mods/openblocks/src/xp/tank_render.rs, mods/openblocks/hooks/src/base/loot.rs, mods/openblocks/src/base/loot.rs, planning/mods/openblocks.contract/zz_fix5.json
STATUS: done. Point 7 in part: other fluids in the hand are a difference.
FILES: see files. src/gadgets/sonicglasses.rs, src/imaginary/glasses.rs, hooks/src/gadgets/sonicglasses.rs and hooks/src/imaginary/loot.rs are gone: all chest loot is in src/base/loot.rs and hooks/src/base/loot.rs.
TEST: cargo test --lib (domain) 898 pass, 1 ignored; make hooks-cargo test 44 pass; make agent-gate MOD=openblocks passed; make contract-check matches.
BUILDS: 2 of 4. Last: native-050b304-5782c5907a2f. All final runs on it, 0 failed: fz5e drawn 15/15, fz5f undrawn 12/12, fz5g drawn 13/13 (older ones), fz5h 2/2 (older loot). Photos of the old state: fz5before and fz5old (build e0ec7fdf6061). fz5old, fz5a, fz5b had failures that were my trials' own mistakes (the player fell off the plot, unknown key names, stencils that stack), corrected since.
1 MIRROR: grave, piggy, mixer, cannon (and the flag's pole, which looks the same) drawn unmirrored, item models too. Seen before and after from three sides and in a slot. Readable face: the mixer's colour bar now begins with red on the left, as on the original's sheet; before with violet. Piggy and cannon: only the grain changes.
2 GLASSES: scale 1.92, 1.28 up. Seen on the player (level, up, down) and on a zombie from the side, front and back and with its head up and down: stands off the head on every side; the flicker in the old picture is gone.
3 LOOT: a pool per thing and table, one roll, random_chance; the game's pools are untouched (128 bonus chests still gave 128 axes). From memory: total weights dungeon 120, mineshaft 80, blacksmith 94, bonus 64, to which our own entries that are on are added. Mineshaft draws are 8 to 11, not 8 to 12 as in the brief: Forge's getCount is min + nextInt(max - min), the same rule that makes the blacksmith's (3, 9) into 3 to 8. Technicolor glasses: 12 percent of dungeon chests, 21 of mineshaft chests; played with 256 chests each, within the expected range. One roll gives at most one of a kind per chest, where the original could give several: matters only for stencils (off by default).
4 WEIGHT 2, one item: done. 5 RECIPE: three anvils, both damaged ones played in a crafter.
6 TROPHIES: all three. The poses are certain in so far as today's setupAnim, as the engine has it, says the same as my memory of 1.7.10. Item models written again with the test; only these three files changed.
7 TANK: average clamped first (unit test only). Other fluids in the hand: SpecialModelPart takes only model files or stacks, so a sprite known only at run time cannot be drawn.
8 TITLES: whole-number halves, also a named luggage's. 9 HEX FIELD: cursor by the click, focus kept, E closes; every key that does not edit is now the game's too, as in the original (a digit over a slot swaps the hotbar). The text scrolls with the cursor, the end cursor stands 1 px further right (from memory). 10 SELECTOR: the ball's middle is 20 px right of and below the cube's. A quarter turn played. 11 HEADING: x 45, y 65.
12 /dev/null: pitch ((a - b) * 0.7 + 1) * 2, by unit formula only, not heard. Eight layers of snow end the click with nothing placed, from the top and the side; one and four layers give way: played.
NOT PROVEN: the tank's corners in a picture, the pitch by ear, a title of odd width against an old photo (seen only after), 1.7.10 numbers said to be from memory.
CORE-NEEDS: none

## Resolution

### 2026-12-31T10:14:56Z · @conductor

All twelve points of the fifth review are in, and the snow layers of /dev/null; only other fluids in a held tank stay a difference, for the engine cannot draw them. Last build native-050b304-5782c5907
