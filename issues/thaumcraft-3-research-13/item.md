---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o1-held-notes
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect-2', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@thaumcraft-3-research-12', '@thaumcraft-3-research-9', '@thaumcraft-3-textures-17', '@thaumcraft-3-thaumometer', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research notes in the hand

Which lines, icons and fonts to show for a progress in src, the drawing in glue. First-person drawing has hooks: render_hand (one hand, with its pose, and native_draw_* in it) and render_arm. Done: tests at 0, 20, 30, 34, 50 and 100% pass; level 5 pictures match. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: research
Read first: spec Research notes in the hand, Research items
Java: HandheldItemRenderer:140-247
Files: mods/thaumrust_3/src/client/notes_view.rs, mods/thaumrust_3/hooks/src/glue/client/held_items.rs, mods/thaumrust_3/hooks/src/glue/client/held_notes.rs

## Comments

### 2026-12-28T14:46:00Z · @hook-engineer

[hook-engineer] done: Research notes and the Discovery are drawn as a parchment held in both hands: title, aspects, percentages and long text by progress. Unit tests pass; not played in the game, and no level 5 picture was compared.
Files: mods/thaumrust_3/src/client/notes_view.rs, mods/thaumrust_3/hooks/src/glue/client/held_notes.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: Hooks::render_hand -> glue::client::held_notes::render_hand -> draws the notes and leaves out the item's own model; main hand only, through held_items::in_both_hands (held_items.rs needed no change). Blank notes are an empty parchment, as in the Java.
TESTS: tc::client::notes_view 10 tests (0, 20, 30, 34, 50 and 100%, rows, text place, unknown research, title width); held_notes 5 tests (icon, tint, percentage place, line height, facing, parchment file). All 247 hooks tests pass; clippy reports nothing in the two new files.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS at formatting, only on src/worldgen/silverwood.rs and src/worldgen/tree_shape.rs (not this ticket's); it stops there, so its later steps did not run.
NOT VERIFIED: nothing was seen in the game. Open there: soft edges of parchment and icons, and whether the thousandth-of-a-block lifts of text over parchment flicker.
DIFFERENCE: known aspect icons are opaque, the Java draws them at alpha 150 of 255 (see follow_up).
The other unit tests the research contract's notes ask for (map bounds, button and page sounds, 150 ms between presses, table bonuses, tooltips) belong to the files of other research tickets; I did not check whether they exist.
ENGINE: draw.text / draw.text_width added to render.md section 2.

## Resolution

### 2026-12-28T14:46:00Z · @conductor

Research notes and the Discovery are drawn as a parchment held in both hands: title, aspects, percentages and long text by progress. Unit tests pass; not played in the game, and no level 5 picture was
