---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-gear-boots
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-repair', '@thaumcraft-3-thaumium-3', '@thaumcraft-3-thaumium-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Boots of the Traveller

Walking and air speed, whole-block steps, water speed, jump and fall, as attribute modifiers where the engine has them, off while flying and gone when taken off. Leave the Haste enchantment out: o2-enchant-files applies it once. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: boots_of_the_traveller
Read first: spec Goggles, robes and Traveller boots
Java: EventHandler:251-288
Files: mods/thaumrust_3/hooks/src/glue/items/worn.rs

## Comments

### 2026-12-28T16:41:19Z · @hook-engineer

[hook-engineer] done: Boots of the Traveller: walking, air and water speed, whole-block step, jump and shorter falls, only while worn and not flying. Compiled and unit tested; scenarios not played yet.
Files: mods/thaumrust_3/hooks/src/glue/items/worn.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done. HOOKS: player_tick_post (server) -> worn::player_tick -> puts on or takes off transient modifiers (movement_speed +0.055, step_height +0.4, jump_strength +0.275, water_movement_efficiency +0.28, own attribute thaumrust_3:air_speed +0.65) and takes 0.25 off the fall distance each tick while it is above 0.25; living_flying_speed (both sides) -> worn::air_speed -> multiplies a player's air acceleration by the synced attribute. register declares thaumrust_3:air_speed (default 1) and adds it to minecraft:player. Haste is left to its enchantment file. DIFFERENCE: water uses the game's water_movement_efficiency instead of motion x1.133 a tick (a client cannot set its player's velocity, and x1.133 would grow without end with sprint swimming's 0.9 drag). By formula the steady speed on the ground is the original's 0.214, but it is reached sooner, so about 2.2 times the way in the scenario's 2 seconds (allowed 1.5 to 2.4); the game halves the efficiency off the ground, so floating is slower than the original, about 0.165. GAPS: none that block. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; hooks crate tests pass (358 in the full run, then one more boots test added and the worn tests rerun); clippy has no warning in worn.rs or lib.rs; make contract-check still fails with 118 problems for the mod, none of its lines names boots_of_the_traveller. Not played: that players accept the added attribute at resource load is only read from the engine's documentation.

## Resolution

### 2026-12-28T16:41:19Z · @conductor

Boots of the Traveller: walking, air and water speed, whole-block step, jump and shorter falls, only while worn and not flying. Compiled and unit tested; scenarios not played yet.
