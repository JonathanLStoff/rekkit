---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-hud-wands
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-casting-4', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-textures-16', '@thaumcraft-3-wand-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: HUD: casting wand and Wand of Equal Trade

Draw the vis bar with its texts, and the picked block with its glow. No charge row (deferred). Done: tests for the bar's length and the offsets pass; level 5 pictures match the section. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: hud
Read first: spec Wand HUD
Java: GUITicker:135-173, GUITicker:285-326
Files: mods/thaumrust_3/src/client/wand_hud.rs, mods/thaumrust_3/hooks/src/glue/client/wand_hud.rs

## Comments

### 2026-12-28T16:55:10Z · @hook-engineer

[hook-engineer] done: The casting wand's vis bar with its vis and discount texts is written and wired as a GUI layer. The Wand of Equal Trade's picked block and glow were already drawn by it-wand-trade in world_wands.rs; checked against the Java and left as they are. Unit tests, clippy and both checks pass; no level 5 picture was played.
Files: mods/thaumrust_3/src/client/wand_hud.rs, mods/thaumrust_3/hooks/src/glue/client/wand_hud.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done (compiled and unit tested, not played in the game)
HOOKS: register_gui_layers -> client::wand_hud::layers -> adds the layer thaumrust_3:casting_wand; gui_layer_draw -> client::wand_hud::draw_layer -> vis bar, 'N vis' and '-N%' for the casting wand in the main hand, with no screen open. Unchanged: items::world_wands::{layers, draw_layer} draw the trade wand's block and glow; its placement test is items::swap_queue::tests::the_icon_sits_over_its_slot.
DIFFERENCES: the bar's fill is kept within 0 to 80 pixels, where the original would draw past its end if a wand held more than its maximum. The trade wand's glow is alpha blended, not additive (follow_up). The discount is read as 100 - casting_wand::cost(.., 100), so it stops at the 50% cap; all worn gear together gives 10%, so this never shows.
ENGINE: entity.is_under_water(host) -> Option<bool>, added to render.md section 3.
TESTS: 5 new in client::wand_hud (bar length, pieces, offsets for creative, survival and under water, text places, discount above 0 only). No charge row (deferred).
GAPS: additive blend for GUI sprites.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo clippy of both crates without a finding in these files.

## Resolution

### 2026-12-28T16:55:10Z · @conductor

The casting wand's vis bar with its vis and discount texts is written and wired as a GUI layer. The Wand of Equal Trade's picked block and glow were already drawn by it-wand-trade in world_wands.rs; c
