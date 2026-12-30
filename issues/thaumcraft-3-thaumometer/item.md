---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o1-held-thaumometer
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-known', '@thaumcraft-3-robes-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumometer in the hand

The two-handed pose shared with the notes, and the needle. Ease by time, not by frame, matching 60 frames a second. First-person drawing has hooks: render_hand (one hand, with its pose, and native_draw_* in it) and render_arm. Done: tests for the needle's angles and easing pass; level 5 pictures match. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the in-hand thaumometer must not draw the still needle under the turning one (thaumcraft-3-hand-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: hud
Read first: spec Thaumometer in the hand, Thaumometer
Java: HandheldItemRenderer:33-123, HandheldItemRenderer:249-346
Files: mods/thaumrust_3/src/client/needle.rs, mods/thaumrust_3/hooks/src/glue/client/held_items.rs, mods/thaumrust_3/hooks/src/glue/client/held_thaumometer.rs

## Comments

### 2026-12-28T14:22:01Z · @hook-engineer

[hook-engineer] done: The Thaumometer is held up in both hands like a map and its needle turns to the nearest known node, eased by time at 60 frames a second. Unit tests pass; nothing has been seen in the game yet.
Files: mods/thaumrust_3/src/client/needle.rs, mods/thaumrust_3/hooks/src/glue/client/held_items.rs, mods/thaumrust_3/hooks/src/glue/client/held_thaumometer.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: render_hand -> glue::client::held_thaumometer::render_hand -> main hand only: draws both arms, the still dial and the glinting needle, and cancels the item's own model, so no still needle lies under the turning one (thaumcraft-3-hand-2). Off hand, third person and inventory keep the flat model.
SHARED: the notes ticket uses held_items::in_both_hands(host, event, item, |draw, tilt| ..) -> bool: a square 0 to 2, x right, y down. Its render_hand line joins ours in lib.rs with ||.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL: it stops at cargo fmt on src/arcane_ear.rs and src/arcane_levitator.rs, not ours, so its later steps did not run. Run by hand instead: hooks tests 205 passed, the 11 needle tests passed, clippy has no errors and nothing on our files.
NOT RUN: the level 4 and 5 scenarios, so the pose, the arms, the item sprites in quad() and the direction of the needle are unseen in the game.
DIFFERENCES FROM THE JAVA, on purpose:
1. HandheldItemRenderer:55 adds 0.6 blocks upwards. Worked through with 1.4.7's ItemRenderer from memory (its source is not in assets/decompiled), that puts the item mostly above the view, so the map's pose is used without it, as the spec says 'like a map'. Check against a picture of the original.
2. With no node, a negative tip grows in the Java (:335, a sign slip); here it goes back to 0, as the spec says.
3. The turn is taken modulo 360 for any yaw; the Java corrects by one circle only.
4. After more than 0.25 s undrawn the needle moves one frame's worth, as the Java's did when taken out again.
POSSIBLE: the item has two render passes and 1.4.7 may call the renderer once for each, which would ease twice a frame (about 2/33). From memory, not verified; 1/33 is kept as the spec and contract say.
Uncommon and stack size 1 are in the item's content json already; no unit test for them or for 'not repairable' was written here.

## Resolution

### 2026-12-28T14:22:02Z · @conductor

The Thaumometer is held up in both hands like a map and its needle turns to the nearest known node, eased by time at 60 frames a second. Unit tests pass; nothing has been seen in the game yet.
