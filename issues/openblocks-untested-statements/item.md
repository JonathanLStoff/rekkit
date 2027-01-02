---
created: 2026-12-29
updated: 2026-12-31
type: task
status: done
priority: normal
closed: 2026-12-31
closed_by: conductor
---

# openblocks: scenarios for the statements nothing tests yet

Statements of planning/mods/openblocks.features.json that no scenario names yet. An untested statement blocks the end of the port. With the running mod in hand: write a scenario for each that a step can show (light level, damage value, nesting depth, a recipe that must not exist, a photo that must change), and list the others (sounds, tooltips, creative list, particles) for the person's play test.

- openblocks:autoanvil | sound random.anvil_use on repair
- openblocks:autoenchantmenttable | client bookshelf particles (enchantmenttable) and the floating book renderer that turns to a player within 3 blocks
- openblocks:bear_trap | the jaws open over 15 ticks (1.4 radians shut, max(0, 1.4 - ticks/15) open) and draw open in the inventory
- openblocks:builder_guide | display particles: smoke at y + 0.8, cyan flame at y + 0.7
- openblocks:cannon | state: pitch starts 45.0, yaw 0.0, speed 1.4; pitch eases 1/20 of the gap per tick, speed eases 1/20, yaw turns 3 degrees a tick and snaps when within 3
- openblocks:cannon | the port's own guard on input, not in the Java: the speed is clamped to 0..6.0 blocks a tick (the largest the aim asks for: floor scale 20, target 128 blocks straight below); pitch to -90..90, yaw to -360..360; NaN resets as the tick does
- openblocks:canvasglass | hidden from the creative tab and from NEI (no creative entry)
- openblocks:devnull | insert only at nesting depth below 7; depth above 5 gives the stack achievement
- openblocks:devnull | renderer draws the held stack; recursion stops at depth 5 with the overload icon
- openblocks:donation_station | no web address is opened and no donation URL table is ported (DonationUrlManager and the donateUrl IMC are not ported)
- openblocks:donation_station | the optional loot entry (loot/donationStation, default off) is decor's own: the setting and its chest entry
- openblocks:elevator | plays openblocks:elevator.activate at the player's position (range 16) on teleport
- openblocks:empty_map | creative list holds four stacks, scales 0, 1, 2 and 3
- openblocks:empty_map | tooltip Scale 1:N, N = 2 to the power of Scale
- openblocks:flag | no collision; selection box a 2/16 x 2/16 post when standing, 2/16 wide and 10/16 deep on a north or south wall, 10/16 wide and 2/16 deep on an east or west wall (half sizes in the Java)
- openblocks:golden_eye | tooltip: the line Locked (no name) when Structure is set; no line without it
- openblocks:grave | tile entity holds one GenericInventory of as many slots as the loot entries it was given; username, death message and onSoil are saved and synced
- openblocks:heal | no recipe (creative only)
- openblocks:height_map | tooltip when the record is valid: Center X and Center Z (the record's chunk-aligned centre, in blocks) and Scale 1:N with N = 2 to the power of the record's scale
- openblocks:height_map | tooltip when the record is empty on this client: asks the server for the record once (the stub stops repeats)
- openblocks:info_book | the book's pages: intro, credits, contents, sections blocks/items/misc; changelog left out
- openblocks:paint_brush | tooltip shows the colour as #RRGGBB when coloured
- openblocks:paintcan | creative lists 16 stacks, one per colour, each at amount 30
- openblocks:paintcan | made only by the paint mixer (no recipe of its own)
- openblocks:paintmixer | the model draws seven boxes and the can; while mixing the can jitters and its top fades from the old to the new colour over progress / 300
- openblocks:path | not opaque
- openblocks:pedometer | the server plays openblocks:pedometer.use at the player; the lines are chat on the client only
- openblocks:projector | light 10 (projectorLightLevelValue) when active and litWhenDisplayingMap is on; 0 otherwise (the setting off means no light even when active)
- openblocks:scaffolding | a face is not drawn against another scaffolding
- openblocks:slimalyzer | damage goes 0 to 1 plays openblocks:slimalyzer.signal at the holder, not on the way back
- openblocks:slimalyzer | no holder sets damage 0
- openblocks:sonicglasses | loot into the dungeon chest when sonicGlassesLoot is on (weight 2)
- openblocks:sprinkler | client spray particles FXLiquidSpray, spacing and fill by particle setting 0 to 2
- openblocks:tank | joined tanks draw no frame between them (edges drawn only where neighbours do not connect)
- openblocks:tank | emits light 10 while it holds xp juice (tanksEmitLight)
- openblocks:tank_item | a stack of n tanks shares the fluid: each holds 1/n, the total is amount x n, rounded down per tank
- openblocks:trophy | collision box 0.2..0.8 wide and 0.8 tall; selection box to 1.0 tall; not opaque
- openblocks:vacuumhopper | model draws body and valves per side set (valve: items, XP or both)
- openblocks:vacuumhopper | client portal particle each tick while enabled
- openblocks:village_highlighter | every 10 server ticks marks the chunk sections around it (at most 9 by 5 by 9) that level_is_village calls villages, synced to clients (the port's one difference: no village records)
- openblocks:village_highlighter | the client draws the outer edges of each marked section as thin boxes while powered, one colour
- openblocks:village_highlighter | the marked sections sync to clients every 10 ticks; the view distance is 256 blocks
- openblocks:xpshower | a liquid spray of xp juice shows while it spawns orbs

## Comments

### 2026-12-31T04:16:07Z · @subagent

[subagent] partial: All 335 statements classified in target/fleet/untested.json; the new scenarios are written and being played.
Files: target/fleet/untested.json, planning/mods/openblocks.contract/zz_unt.json, mods/openblocks/tests/creative_tab.rs, mods/openblocks/src/creative_tab.rs, mods/openblocks/src/lib.rs, mods/openblocks/src/enchant/choice.rs, mods/openblocks/hooks/src/crane/draw_line.rs
STATUS: partial
TEST: cargo test (domain) pass, make hooks-cargo pass; scenarios: see tmp/qa/run_unA*.log

### 2026-12-31T05:45:05Z · @subagent

[subagent] done: 335 statements classified; 43 new scenarios, all passed; one fault found and mended: a luggage that cannot walk to its owner never jumped to him.
Files: mods/openblocks/src/luggage/ai/follow.rs, mods/openblocks/hooks/src/luggage/mob.rs, mods/openblocks/src/enchant/choice.rs, mods/openblocks/src/lib.rs, mods/openblocks/src/creative_tab.rs (removed, dead code), mods/openblocks/tests/creative_tab.rs, mods/openblocks/hooks/src/crane/draw_line.rs, planning/mods/openblocks.contract/zz_unt.json, target/fleet/untested.json
STATUS: done
FILES: see files
TEST: cargo test (domain) pass, 872 + 6 + 1; clippy without warnings; make hooks-cargo pass, no warnings; zz_unt.json: 43 of 43 passed, each in the run named in untested.json (unD1 to unD5, unD10 on the builds before the last; unF1, unF2, unF4, unF5, unF6 on native-050b304-26b5b74b8e38, the final code); the four older luggage scenarios about following and collecting again: unF3 4/4
DEFERRED: none (73, the order of the creative tab, was mended by commit 93d8299d9 meanwhile)
CORE-NEEDS: none
Only a person can judge: 293 (a sleeper seen by another player), 319 (the variometer's tone and its volume keys).

## Resolution

### 2026-12-31T05:45:05Z · @conductor

335 statements classified; 43 new scenarios, all passed; one fault found and mended: a luggage that cannot walk to its owner never jumped to him.
