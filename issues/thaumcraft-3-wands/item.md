---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-streams
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack', '@thaumcraft-3-attack-2', '@thaumcraft-3-aura-8', '@thaumcraft-3-charged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wands of fire and lightning

Held right-click: targets, damage, fire, sounds every 10 and 2 ticks, wear for the ticks used, both after a full pull and on an early release (for the Wand of Fire this is a deliberate change from the Java, see its section), the melee effects. Particles and bolts are it-wand-render's. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the native code must make the fire and lightning wands held-use items (thaumcraft-3-native-5). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: wand_of_fire, wand_of_lightning
Read first: spec Wand of Fire, Wand of Lightning
Java: ItemWandFire:47-116, ItemWandLightning:127-164, Utils:533-565
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs

## Comments

### 2026-12-28T16:46:37Z · @hook-engineer

[hook-engineer] done: Wands of Fire and Lightning are held streams with targets, damage, fire, sounds, wear for the ticks used and melee effects. Compiled and unit tested; no scenario has been played yet.
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, planning/mods/thaumrust_3.engine/items.md
HOOKS: item part Stream on both wands: use_duration (50) and use_animation_v2 (bow) make them held items; on_use_tick (server) counts the pull, plays the sound every 10 / 2 ticks, strikes, and lets go once the ticks pass the uses left; on_stop_using charges the wear for every end of a pull; hurt_enemy and, for players, on_left_click_entity do the melee effects. Registered from the existing register(); no line in lib.rs was needed. GAPS: one, see follow_ups. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; 365 hooks tests pass. NOT PLAYED: the 46 scenarios wait for step 8. CHOICES: (1) as in the Java, the fire's line starts at the player's feet, not the eyes, with target boxes grown by 1 / 1.25; looking steeply down it can miss what the crosshair is on. (2) Choosing another slot in mid pull also wears the wand (the spec names only a full pull and an early release); moving the wand out of its slot in mid pull, for example swapping hands, does not. (3) Lightning takes the really nearest thing; the Java, after something the player stands inside, could be overridden by a later one. (4) Players are only hit when can_harm allows it, for both wands: the Java leaves that to the game's own check for lightning. (5) Particles and bolts are left to it-wand-render. The contracts of these two wands hold no notes asking for unit tests; tests cover damage, sound ticks, range, grown boxes, the search box and what can be hit. A second player and PvP have no test.

## Resolution

### 2026-12-28T16:46:37Z · @conductor

Wands of Fire and Lightning are held streams with targets, damage, fire, sounds, wear for the ticks used and melee effects. Compiled and unit tested; no scenario has been played yet.
