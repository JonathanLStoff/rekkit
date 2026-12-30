---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o1-screen-aspects
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect-2', '@thaumcraft-3-aspects-2', '@thaumcraft-3-aspects-9', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-textures-17', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aspects of the item under the cursor

Show the icons with amounts beside the cursor in every container screen, by Shift and the display_aspects setting. Icons are drawn as UtilsFX#drawTag does (another part). Done: the Shift rule has a test; a level 5 picture shows them in a vanilla chest. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: hud, aspects
Read first: spec Aspects shown in screens, Aspects of items
Java: GUITicker#guiTicker
Files: mods/thaumrust_3/src/client/screen_aspects.rs, mods/thaumrust_3/hooks/src/glue/client/screen_aspects.rs

## Comments

### 2026-12-28T15:50:57Z · @hook-engineer

[hook-engineer] done: Shift (or display_aspects without Shift) shows the aspects of the item under the cursor in every container screen. Compiled and unit-tested; not yet played, so the level 5 picture is still to be taken in step 8.
Files: mods/thaumrust_3/src/client/screen_aspects.rs, mods/thaumrust_3/hooks/src/glue/client/screen_aspects.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
HOOKS: mod-wide screen_render_post -> glue::client::screen_aspects::draw -> icons right of the cursor, 18 apart, sorted by name, with gear and enchantment bonus (derived_aspects::on_client, Bonus::With), dark backing. It acts on items of every namespace on purpose, as the original does; it only draws. With the GUI Scale option at 1 the icons are twice as large, as in GUITicker:393-398 and UtilsFX#drawTag:427. GAPS: none in horizon. CHECK: make check-mods MOD=thaumrust_3 pass. Tests: 5 for the rule (Shift with the option off and on, places, order, scale 1), 2 for the drawing; the whole hooks crate's 300 pass; clippy has no warning in the two files. make agent-gate MOD=thaumrust_3 FAILS: it stops at formatting in files of other tickets (src/arcane_bore_dig.rs in the first run, src/crucible.rs in the last), so its steps after formatting were not seen to run. The two files of this ticket pass rustfmt --check. The hooks crate failed to build once in between, on GameFacts being changed by another ticket, and built again a minute later. No covered contract asks for unit tests in its notes: hud has none, and the test_needs of aspects is about a command. Scenarios of hud.json for this were not run: 'Shift over a diamond sword in a chest ...' and 'Shift shows aspects in a chest [b]'. By calculation the first one's regions match the icons' places (158, 37 at a 427x240 GUI).

## Resolution

### 2026-12-28T15:50:57Z · @conductor

Shift (or display_aspects without Shift) shows the aspects of the item under the cursor in every container screen. Compiled and unit-tested; not yet played, so the level 5 picture is still to be taken
