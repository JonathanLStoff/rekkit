---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-hud-goggles
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-9', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-known', '@thaumcraft-3-textures-16', '@thaumcraft-3-thaumium-6', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: HUD: goggles

Work out positions, words and colours in src, draw them in a GUI layer. Done: tests for the flux words, gauge height and arrow pass; a level 5 picture matches the section. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: hud
Read first: spec Goggles HUD
Java: GUITicker:176-282
Files: mods/thaumrust_3/src/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/goggles_hud.rs

## Comments

### 2026-12-28T15:05:31Z · @hook-engineer

[hook-engineer] done: The goggles read-out (level/base, flux word, gauge, arrow, bubble) is drawn in its own GUI layer and wired up; unit tests pass, not yet played in the game.
Files: mods/thaumrust_3/src/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOOKS: register_gui_layers -> goggles_hud::layers -> adds the layer thaumrust_3:goggles above all; gui_layer_draw -> goggles_hud::draw_layer -> draws the nearest node's read-out when the goggles are worn and host.current_screen() is None. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS at its first clippy step, only on src/flux_goo.rs:131 (another ticket's file), so the gate's later steps did not run. With that one lint allowed, clippy on the mod crate passes; all its 741 unit tests pass (6 new: words, gauge height, arrow, bubble, positions), and the hooks crate's 256. NOT DONE HERE: no level 5 picture was taken, so how it looks is unconfirmed until the scenarios are played in step 8. Distance is measured from the eyes (feet + 1.62). goggles_hud::worn(host) is public for the wand HUD and the node bolts. The bolts of the spec section are not in these files; glue/client/node_sparks.rs has its own module. Engine reference: added host.current_screen() to render.md.

### 2026-12-28T15:08:01Z · @hook-engineer

[hook-engineer] done: The goggles read-out (level/base, flux word, gauge, arrow, bubble) is drawn in its own GUI layer and wired up; tests and gate pass, not yet played in the game.
Files: mods/thaumrust_3/src/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOOKS: register_gui_layers -> goggles_hud::layers -> adds the layer thaumrust_3:goggles above all; gui_layer_draw -> goggles_hud::draw_layer -> draws the nearest node's read-out when the goggles are worn and host.current_screen() is None. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass (a first run stopped on src/flux_goo.rs while another ticket was editing it; the second passed). 6 new unit tests: flux words, gauge height, arrow, bubble, positions, empty node. NOT DONE HERE: no level 5 picture was taken, so how it looks is unconfirmed until the scenarios are played in step 8. Distance is measured from the eyes (feet + 1.62). goggles_hud::worn(host) is public for the wand HUD and the node bolts. The bolts of the spec section are not in these files; glue/client/node_sparks.rs has its own module. Engine reference: added host.current_screen() to render.md.

### 2026-12-28T15:08:02Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-hud-3: Error: validation: issue thaumcraft-3-hud-3 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T15:05:31Z · @conductor

The goggles read-out (level/base, flux word, gauge, arrow, bubble) is drawn in its own GUI layer and wired up; unit tests pass, not yet played in the game.
